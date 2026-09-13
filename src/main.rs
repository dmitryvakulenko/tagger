use eframe::egui;
use eframe::egui::{Id, Modal, Ui, Widget};
use egui_file_dialog::FileDialog;
use crate::images_list_widget::{TableData, TableWidget};
use crate::model::TaggedImages;

mod images_list_widget;
mod model;

fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_maximized(true),
        ..Default::default()
    };
    eframe::run_native(
        "My egui App",
        options,
        Box::new(|cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);

            Ok(Box::<MyApp>::default())
        }),
    )
}

struct MyApp {
    show_modal: bool,
    name: String,
    age: u32,
    file_dialog: FileDialog,
    images: Option<TaggedImages>,
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            show_modal: false,
            name: "Arthur".to_owned(),
            age: 42,
            file_dialog: FileDialog::new(),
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
            if let Some(ref images) = self.images {
                let table = TableWidget::new(images);
                ui.add(table);
            }

            self.file_dialog.update(ui);
            if let Some(d) = self.file_dialog.take_picked() {
                let images = TaggedImages::new(d.as_path()).unwrap();
                self.images = Some(images)
            }
        });
    }
}