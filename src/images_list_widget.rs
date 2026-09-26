use eframe::egui;
use eframe::egui::{Response, Ui, Widget};
use egui::{RichText, Sense};
use egui_extras::{Column, TableBuilder, TableRow};
use log::debug;
use crate::model::{ImageWithTag, TaggedImages, TagsList};

pub struct TableWidget<'a> {
    data: WidgetModel<'a>,
}

impl<'a> TableWidget<'a> {
    pub fn new(data: &'a mut TaggedImages) -> Self {
        Self { data: WidgetModel::new(data) }
    }

    fn draw_row(mut row: TableRow, editable_row: EditableRow) {
        row.col(|ui| { Self::draw_image_cell(ui, editable_row.image); });
        row.col(|ui| { Self::draw_filename_cell(ui, editable_row.image); });

        row.col(|ui| { Self::draw_tags_cell(ui, editable_row); });
    }

    fn draw_image_cell(ui: &mut Ui, img: &ImageWithTag) {
        ui.image(img.path.to_str().unwrap());
    }

    fn draw_filename_cell(ui: &mut Ui, img: &ImageWithTag) {
        ui.horizontal_centered(|ui| {
            ui.label(img.path.file_name().unwrap().to_str().unwrap())
        });
    }

    fn draw_tags_cell(ui: &mut Ui, editable_row: EditableRow) {
        ui.horizontal_centered(|ui| {
            let resp = ui.text_edit_singleline(editable_row.edit_buffer);
            // if resp.changed() {
                debug!("Tags changed {}", editable_row.edit_buffer);
            // }
        });
    }
}

impl<'a> Widget for TableWidget<'a> {
    fn ui(mut self, ui: &mut Ui) -> Response {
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
                    let edit_row = self.data.get_image_and_tags_mut(idx);

                    body.row(128.0, |row| { Self::draw_row(row, edit_row)});
                }
            });

        ui.interact(table.inner_rect, table.id.with("response"), egui::Sense::empty())
    }
}

struct WidgetModel<'a> {
    images: &'a mut TaggedImages,
    tags_buffers: Vec<String>
}

struct EditableRow<'a> {
    image: &'a mut ImageWithTag,
    tags: &'a mut TagsList,
    edit_buffer: &'a mut String,
}

impl<'a> WidgetModel<'a> {
    fn new(images: &'a mut TaggedImages) -> Self {
        let str_tags: Vec<String> = images.files.iter()
            .map(|f| Self::build_tags_str(f, &images.tags))
            .collect();

        Self {
            images,
            tags_buffers: str_tags,
        }
    }

    fn rows_number(&self) -> usize {
        self.images.len()
    }

    fn get_image_and_tags_mut(&mut self, idx: usize) -> EditableRow<'_> {
        let (img, tags) = self.images.get_image_and_tags_mut(idx);

        EditableRow{
            image: img,
            tags,
            edit_buffer: self.tags_buffers.get_mut(idx).unwrap()
        }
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