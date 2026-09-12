use eframe::egui;
use eframe::egui::{Id, Modal};
use egui_file_dialog::FileDialog;
use crate::table_widget::TableWidget;

mod table_widget;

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
            // This gives us image support:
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
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            show_modal: false,
            name: "Arthur".to_owned(),
            age: 42,
            file_dialog: FileDialog::new(),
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
            let table = TableWidget::new();
            ui.add(table);

            self.file_dialog.update(ui);
        });
    }
}