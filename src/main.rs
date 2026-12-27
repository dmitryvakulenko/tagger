use std::path::PathBuf;
use crate::images_list_widget::{TableWidget, ModelAdapter};
use crate::model::{ImageWithTag, Tag, TaggedImages, TagsList};
use eframe::egui;
use egui_file_dialog::FileDialog;
use std::sync::Arc;

mod image_loader;
mod images_list_widget;
mod model;
mod tags_editor;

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
    tags: TagsList,
    file_dialog: FileDialog,
    buffers: Option<Vec<String>>,
    images: Option<TaggedImages>,
    tags_editor: tags_editor::Editor,
}

impl MyApp {
    fn open_project(&mut self, path: PathBuf) {
        let images = TaggedImages::new(path.as_path()).unwrap();

        // let str_tags: Vec<String> = images.files.iter()
        //     .map(|f| Self::build_tags_str(f, &images.tags))
        //     .collect();

        self.images = Some(images);
        // self.buffers = Some(str_tags);
    }

    // fn build_tags_str(img: &ImageWithTag, tags: &TagsList) -> String {
    //     let mut res = Vec::with_capacity(img.tags.len());
    //     for tag_idx in &img.tags {
    //         let tag_str = tags.get_by_id(*tag_idx);
    //         res.push(tag_str);
    //     }
    //
    //     res.join(",")
    // }
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            tags: TagsList::new(),
            file_dialog: FileDialog::new(),
            tags_editor: tags_editor::Editor::new(),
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
                if ui.button("Tags editor").clicked() {
                    self.tags_editor.show()
                }
            });

            self.file_dialog.update(ui);
            if let Some(d) = self.file_dialog.take_picked() {
                self.open_project(d);
            }

            self.tags_editor.update(ui, &mut self.tags);

            if let Some(ref mut images) = self.images {
                let mut adapter = ModelAdapter::new(images, self.buffers.as_mut().unwrap());
                let table = TableWidget::new(&mut adapter);
                ui.add(table);
            }
        });
    }
}
