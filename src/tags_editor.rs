use crate::model::{Tag, TaggedImages};
use egui::{Id, Modal, ScrollArea, Ui};

pub struct Editor {
    showed: bool,
    add_buf: String,
    edit_buf: String,
    edit_id: Option<usize>,
    start_editing: bool,
}

impl Editor {
    pub fn new() -> Self {
        Editor {
            showed: false,
            add_buf: String::new(),
            edit_buf: String::new(),
            edit_id: None,
            start_editing: false,
        }
    }

    pub fn show(&mut self) {
        self.showed = true
    }

    pub fn update(&mut self, ui: &mut Ui, images: &mut TaggedImages) {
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
                            for t in images.tags.iter_mut() {
                                to_delete = self.single_tag_edit(ui, t).or(to_delete);
                            }

                            if let Some(id) = to_delete {
                                images.remove_tag(id);
                            }
                        },
                    )
                });

                ui.horizontal(|ui| {
                    let resp = ui.text_edit_singleline(&mut self.add_buf);
                    if (ui.button("Add").clicked() || resp.lost_focus())
                        && !self.add_buf.trim().is_empty()
                    {
                        images.tags.add(&self.add_buf);
                        self.add_buf.clear();
                    };
                });

                egui::Sides::new().show(
                    ui,
                    |_ui| {},
                    |ui| {
                        if ui.button("Close").clicked() {
                            self.showed = false;
                        }
                    },
                );
            });
        });
    }

    fn single_tag_edit(&mut self, ui: &mut Ui, tag: &mut Tag) -> Option<usize> {
        let mut to_delete = None;
        egui::Sides::new().show(
            ui,
            |ui| {
                if let Some(id) = self.edit_id
                    && tag.id == id
                {
                    let edit_resp = ui.text_edit_singleline(&mut self.edit_buf);
                    if self.start_editing {
                        edit_resp.request_focus();
                        self.start_editing = false
                    }

                    if edit_resp.lost_focus() {
                        tag.name = self.edit_buf.clone();
                        self.edit_id = None;
                        self.edit_buf.clear();
                    }
                } else {
                    if ui.label(&tag.name).clicked() {
                        self.edit_id = Some(tag.id);
                        self.start_editing = true;
                        self.edit_buf = tag.name.clone()
                    };
                }
            },
            |ui| {
                if ui.small_button("✖").clicked() {
                    to_delete = Some(tag.id);
                }
            },
        );

        to_delete
    }
}
