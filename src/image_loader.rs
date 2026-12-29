use egui::{ColorImage, Context, TextureHandle};
use std::collections::HashMap;
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};

use crate::model::ImageWithTag;

pub const THUMBNAIL_SIZE: u32 = 150;

fn thumbnail(path: &Path) -> image::ImageResult<ColorImage> {
    let img = image::open(path)?
        .thumbnail(THUMBNAIL_SIZE, THUMBNAIL_SIZE)
        .into_rgba8();
    Ok(ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_raw(),
    ))
}

pub struct DirLoader {
    requests: Sender<(PathBuf, Context)>,
    results: Receiver<image::ImageResult<ColorImage>>,
    pending: Option<usize>,
    visible: HashMap<usize, Result<TextureHandle, String>>,
}

impl DirLoader {
    pub fn new() -> Self {
        let (requests, jobs) = mpsc::channel::<(PathBuf, Context)>();
        let (finished, results) = mpsc::channel();
        std::thread::spawn(move || {
            while let Ok((path, ctx)) = jobs.recv() {
                if finished.send(thumbnail(&path)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Self {
            requests,
            results,
            pending: None,
            visible: HashMap::new(),
        }
    }

    pub fn update(&mut self, ctx: &Context, files: &[ImageWithTag], range: Range<usize>) {
        self.visible.retain(|idx, _| range.contains(idx));
        if let Some(idx) = self.pending {
            let result = match self.results.try_recv() {
                Ok(result) => result.map_err(|err| err.to_string()),
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => Err("Image loader stopped".into()),
            };
            self.pending = None;
            if range.contains(&idx) {
                self.visible.insert(
                    idx,
                    result.map(|img| {
                        ctx.load_texture(format!("thumbnail-{idx}"), img, Default::default())
                    }),
                );
            }
        }

        // Pick the next file from the current viewport, never queue old rows.
        for idx in range {
            if self.visible.contains_key(&idx) {
                continue;
            }
            if self
                .requests
                .send((files[idx].path.clone(), ctx.clone()))
                .is_ok()
            {
                self.pending = Some(idx);
                break;
            }
            self.visible.insert(idx, Err("Image loader stopped".into()));
        }
    }

    pub fn get(&self, idx: usize) -> Option<&Result<TextureHandle, String>> {
        self.visible.get(&idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrolling_discards_old_work_and_releases_textures() {
        let ctx = Context::default();
        let files = ["a.jpg", "b.jpg", "c.jpg"].map(|path| ImageWithTag::new(path, vec![]));
        let (requests, jobs) = mpsc::channel();
        let (finished, results) = mpsc::channel();
        let mut loader = DirLoader {
            requests,
            results,
            pending: None,
            visible: HashMap::new(),
        };
        loader.update(&ctx, &files, 0..2);
        assert_eq!(jobs.try_recv().unwrap().0, files[0].path);
        assert!(jobs.try_recv().is_err());
        let img = ColorImage::filled([2, 2], egui::Color32::WHITE);
        finished.send(Ok(img.clone())).unwrap();
        loader.update(&ctx, &files, 2..3);
        assert!(loader.get(0).is_none());
        assert_eq!(jobs.try_recv().unwrap().0, files[2].path);
        finished.send(Ok(img)).unwrap();
        loader.update(&ctx, &files, 2..3);
        assert!(matches!(loader.get(2), Some(Ok(_))));
        loader.update(&ctx, &files, 0..0);
        assert!(loader.visible.is_empty());
    }

    #[test]
    fn worker_decodes_jpeg_and_preserves_aspect_ratio() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.jpg");
        image::RgbImage::new(600, 300).save(&path).unwrap();
        let loader = DirLoader::new();
        loader.requests.send((path, Context::default())).unwrap();
        let img = loader
            .results
            .recv_timeout(std::time::Duration::from_secs(5))
            .unwrap()
            .unwrap();
        assert_eq!(img.size(), [150, 75]);
    }
}
