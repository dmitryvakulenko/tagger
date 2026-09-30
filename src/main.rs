use std::path::PathBuf;
use crate::images_list_widget::{TableWidget, ModelAdapter};
use crate::model::{ImageWithTag, TaggedImages, TagsList};
use eframe::egui;
use egui_file_dialog::FileDialog;
use std::sync::Arc;

mod image_loader;
mod images_list_widget;
mod model;

fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_maximized(true),
        ..Default::default()
    };

    let dir_loader = Arc::new(image_loader::DirLoader::new());

    eframe::run_native(
        "My egui App",
        options,
        Box::new(|cc| {
            cc.egui_ctx.add_image_loader(dir_loader.clone());
            Ok(Box::<MyApp>::default())
        }),
    )
}

struct MyApp {
    file_dialog: FileDialog,
    buffers: Option<Vec<String>>,
    images: Option<TaggedImages>,
}

impl MyApp {
    fn open_project(&mut self, path: PathBuf) {
        let images = TaggedImages::new(path.as_path()).unwrap();

        let str_tags: Vec<String> = images.files.iter()
            .map(|f| Self::build_tags_str(f, &images.tags))
            .collect();

        self.images = Some(images);
        self.buffers = Some(str_tags);
    }

    fn build_tags_str(img: &ImageWithTag, tags: &TagsList) -> String {
        let mut res = Vec::with_capacity(img.tags.len());
        for tag_idx in &img.tags {
            let tag_str = tags.get_by_idx(*tag_idx);
            res.push(tag_str);
        }

        res.join(",")
    }
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            file_dialog: FileDialog::new(),
            buffers: None,
            images: None,
        }
    }
}

impl eframe::App for MyApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Open directory").clicked() {
                    self.file_dialog.pick_directory();
                }
            });

            self.file_dialog.update(ui);
            if let Some(d) = self.file_dialog.take_picked() {
                self.open_project(d);
            }

            if let Some(ref mut images) = self.images {
                let mut adapter = ModelAdapter::new(self.images.as_mut().unwrap(), self.buffers.as_mut().unwrap());
                let table = TableWidget::new(&mut adapter);
                ui.add(table);
            }
        });
    }
}
