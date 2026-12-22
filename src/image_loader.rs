use egui::load::{ImageLoadResult, ImageLoader, ImagePoll, LoadError};
use egui::{ColorImage, Context, SizeHint};
use image::{DynamicImage, EncodableLayout, ImageReader};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use eframe::emath::Vec2;

pub(crate) struct DirLoader {
    loaded: Mutex<HashMap<String, Arc<ColorImage>>>,
}

impl DirLoader {
    pub(crate) fn new() -> Self {
        Self {
            loaded: Mutex::new(HashMap::new()),
        }
    }
}

impl ImageLoader for DirLoader {
    fn id(&self) -> &str {
        "directory_loader"
    }

    fn load(&self, ctx: &Context, uri: &str, size_hint: SizeHint) -> ImageLoadResult {
        let img = ImageReader::open(uri)
            .map_err(|e| LoadError::Loading(e.to_string()))?
            .decode()
            .map_err(|e| LoadError::Loading(e.to_string()))?;

        let res_img = Arc::new(scale_image(img, size_hint));
        self.loaded
            .lock()
            .unwrap()
            .insert(uri.to_string(), res_img.clone());

        Ok(ImagePoll::Ready {
            image: res_img.clone(),
        })
    }

    fn forget(&self, uri: &str) {
        todo!()
    }

    fn forget_all(&self) {
        todo!()
    }

    fn byte_size(&self) -> usize {
        self.loaded
            .lock()
            .unwrap()
            .values()
            .map(|img| img.as_raw().len())
            .sum()
    }
}

const CELL_SIZE: Vec2 = egui::vec2(150.0, 150.0);

fn scale_image(in_img: DynamicImage, size_hint: SizeHint) -> ColorImage {
    let in_img = match size_hint {
        SizeHint::Scale(_) => in_img,
        SizeHint::Width(w) => in_img.thumbnail(w, in_img.height()),
        SizeHint::Height(h) => in_img.thumbnail(in_img.width(), h),
        SizeHint::Size {
            width,
            height,
            maintain_aspect_ratio,
        } => {
            if maintain_aspect_ratio {
                in_img.thumbnail(width, height)
            } else {
                in_img.thumbnail_exact(width, height)
            }
        }
    };

    let img = in_img.to_rgba8();
    ColorImage::from_rgba_unmultiplied(
        [img.width() as usize, img.height() as usize],
        img.as_bytes(),
    )
}
