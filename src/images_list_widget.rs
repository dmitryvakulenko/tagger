use eframe::egui;
use eframe::egui::{Response, Ui, Widget};
use egui::{RichText, Sense};
use egui_extras::{Column, TableBuilder, TableRow};
use log::{debug, info};
use crate::model::{ImageWithTag, TaggedImages, TagsList};

pub struct TableWidget<'a, 'b> {
    data: &'a mut ModelAdapter<'a, 'b>,
}

impl<'a, 'b> TableWidget<'a, 'b> {
    pub fn new(data: &'a mut ModelAdapter<'a, 'b>) -> Self {
        Self { data }
    }

    fn draw_row(row: &mut TableRow, row_data: &mut EditableRow) {
        row.col(|ui| { Self::draw_image_cell(ui, row_data.image); });
        row.col(|ui| { Self::draw_filename_cell(ui, row_data.name); });
        row.col(|ui| { Self::draw_tags_cell(ui, row_data); });
    }

    fn draw_image_cell(ui: &mut Ui, img: &str) {
        ui.image(img);
    }

    fn draw_filename_cell(ui: &mut Ui, name: &str) {
        ui.horizontal_centered(|ui| {
            ui.label(name)
        });
    }

    fn draw_tags_cell(ui: &mut Ui, row_data: &mut EditableRow) {
        ui.horizontal_centered(|ui| {
            let resp = ui.text_edit_singleline(row_data.edit_buffer);
            if resp.lost_focus() {
                row_data.tags_changed = true;
            }
            resp
        });
    }
}

impl<'a, 'b> Widget for TableWidget<'a, 'b> {
    fn ui(self, ui: &mut Ui) -> Response {
        let table = TableBuilder::new(ui)
            .sense(Sense::click())
            .column(Column::auto())
            .column(Column::auto())
            .column(Column::remainder())
            .header(20.0, |mut h| {
                h.col(|ui| { ui.heading(RichText::new("Image").size(12.0)); });
                h.col(|ui| { ui.heading(RichText::new("Name").size(12.0)); });
                h.col(|ui| { ui.heading(RichText::new("Tags").size(12.0)); });
            })
            .body(|mut body| {
                for idx in 0..self.data.rows_number() {
                    let mut row_data = self.data.get_editable_row(idx);

                    body.row(128.0, |mut row| {
                        Self::draw_row(&mut row, &mut row_data);
                    });
                    if row_data.tags_changed {
                        self.data.update_tags(idx);
                    }
                }
            });

        ui.interact(table.inner_rect, table.id.with("response"), egui::Sense::empty())
    }
}

pub struct ModelAdapter<'a, 'b> {
    images: &'a mut TaggedImages,
    tags_buffers: &'b mut Vec<String>
}

struct EditableRow<'a> {
    image: &'a str,
    name: &'a str,
    tags_changed: bool,
    edit_buffer: &'a mut String,
}

impl<'a, 'b> ModelAdapter<'a, 'b> {
    pub fn new(images: &'a mut TaggedImages, buffers: &'b mut Vec<String>) -> Self {
        Self {
            images,
            tags_buffers: buffers,
        }
    }

    fn rows_number(&self) -> usize {
        self.images.len()
    }

    fn get_editable_row(&mut self, idx: usize) -> EditableRow<'_> {
        let img = self.images.get_image(idx).unwrap();

        EditableRow{
            image: img.path.to_str().unwrap(),
            name: img.path.file_name().unwrap().to_str().unwrap(),
            tags_changed: false,
            edit_buffer: &mut self.tags_buffers[idx]
        }
    }

    fn update_tags(&mut self, idx: usize) {
        self.images.update_tags(idx, &self.tags_buffers[idx]);
    }
}