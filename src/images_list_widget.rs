use crate::model::{ImageWithTag, TaggedImages, TagsList};
use eframe::egui::{Response, Ui, Widget};
use egui::{Grid, RichText, Sense, Vec2};
use egui_extras::{Column, TableBuilder, TableRow};
use log::{debug, info};
use std::slice::IterMut;

pub struct TableWidget<'a, 'b> {
    data: &'a mut ModelAdapter<'a, 'b>,
}

impl<'a, 'b> TableWidget<'a, 'b> {
    pub fn new(data: &'a mut ModelAdapter<'a, 'b>) -> Self {
        Self { data }
    }

    fn draw_image_cell(ui: &mut Ui, path: &str, name: &str) {
        ui.vertical_centered(|ui| {
            ui.image(path);
            ui.label(name);
        });
    }
}

const CELL_SIZE: Vec2 = egui::vec2(150.0, 150.0);

impl<'a, 'b> Widget for TableWidget<'a, 'b> {
    fn ui(self, ui: &mut Ui) -> Response {
        let width = ui.available_width();
        let columns = (width / CELL_SIZE.x).floor() as usize;
        Grid::new("images")
            .num_columns(columns)
            .min_col_width(CELL_SIZE.x)
            .min_row_height(CELL_SIZE.y)
            .show(ui, |ui| {
                let mut idx = 0;
                while let Some(img) = self.data.get_image(idx) {
                    idx += 1;
                    if idx % columns == 0 {
                        ui.end_row();
                    }

                    Self::draw_image_cell(ui, img.path, img.name);
                }
            })
            .response
    }
}

pub struct ModelAdapter<'a, 'b> {
    images: &'a mut TaggedImages,
    tags_buffers: &'b mut Vec<String>,
}

struct Image<'a> {
    path: &'a str,
    name: &'a str,
    tags_changed: bool,
    // edit_buffer: &'a mut String,
}

const COLS_AMOUNT: usize = 8;

impl<'a, 'b> ModelAdapter<'a, 'b> {
    pub fn new(images: &'a mut TaggedImages, buffers: &'b mut Vec<String>) -> Self {
        Self {
            images,
            tags_buffers: buffers,
        }
    }

    fn cols_number(&self) -> usize {
        COLS_AMOUNT
    }

    fn rows_number(&self) -> usize {
        (self.images.len() as f64 / COLS_AMOUNT as f64).ceil() as usize
    }

    fn get_image(&mut self, idx: usize) -> Option<Image<'_>> {
        let img = if let Some(img) = self.images.get_image(idx) {
            img
        } else {
            return None;
        };

        Some(Image {
            path: img.path.to_str().unwrap(),
            name: img.path.file_name().unwrap().to_str().unwrap(),
            tags_changed: false,
            // edit_buffer: &mut self.tags_buffers[row_idx],
        })
    }

    fn update_tags(&mut self, idx: usize) {
        self.images.update_tags(idx, &self.tags_buffers[idx]);
    }
}
