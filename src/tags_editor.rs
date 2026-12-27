use egui::{Id, Modal, ScrollArea, Ui};
use crate::model::TagsList;

pub struct Editor {
    showed: bool,
    buf: String,
}

impl Editor {
    pub fn new() -> Self {
        Editor {
            showed: false,
            buf: String::new(),
        }
    }

    pub fn show(&mut self) {
        self.showed = true
    }

    pub fn update(&mut self, ui: &mut Ui, tags: &mut TagsList) {
        if !self.showed {
            return;
        }

        Modal::new(Id::unique("tags editor")).show(ui, |ui| {
            ui.vertical(|ui| {
                ui.label("Tags editor");
                ScrollArea::vertical().show(ui, |ui| {
                    ui.with_layout(
                        egui::Layout::top_down(egui::Align::LEFT).with_cross_justify(true),
                        |ui| {
                            let mut to_delete = None;
                            for t in tags.iter() {
                                egui::Sides::new().show(
                                    ui,
                                    |ui| {
                                        ui.label(&t.name);
                                    },
                                    |ui| {
                                        if ui.small_button("✖").clicked() {
                                            to_delete = Some(t.id);
                                        }
                                    }
                                );
                            }

                            if let Some(id) = to_delete {
                                tags.remove(id);
                            }
                        },
                    )
                });

                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.buf);
                    if ui.button("Add").clicked() {
                        tags.add(&self.buf);
                        self.buf.clear();
                    };
                });

                egui::Sides::new().show(
                    ui,
                    |_ui| {},
                    |ui| {
                        if ui.button("Close").clicked() {
                            self.showed = false;
                        }
                    }
                );
            });
        });
    }
}
