use eframe::egui;
use eframe::egui::{pos2, vec2, Color32, Grid, Response, Sense, StrokeKind, Ui, Widget};
use egui::RichText;
use egui_extras::{Column, TableBuilder};
use crate::model::TaggedImages;

pub trait TableData {
    fn rows_number(&self) -> usize;
    fn draw_cell(&self, ui: &mut Ui, row: usize, col: usize);
}

pub struct TableWidget<'a, T: TableData> {
    data: &'a T,
}

impl<'a, T: TableData> TableWidget<'a, T> {
    pub fn new(data: &'a T) -> Self {
        Self { data }
    }
}

impl<'a, T: TableData> Widget for TableWidget<'a, T> {
    fn ui(self, ui: &mut Ui) -> Response {
        let table_response: Option<Response> = None;
        let table = TableBuilder::new(ui)
            .column(Column::auto())
            .column(Column::remainder())
            .header(20.0, |mut h| {
                h.col(|mut ui| { ui.heading(RichText::new("Image").size(12.0)); });
                h.col(|mut ui| { ui.heading(RichText::new("Name").size(12.0)); });
            })
            .body(|mut body| {
                for idx in 0..self.data.rows_number() {
                    body.row(128.0, |mut row| {
                        row.col(|mut ui| { self.data.draw_cell(&mut ui, idx, 0); });
                        row.col(|mut ui| { self.data.draw_cell(&mut ui, idx, 1); });
                    });
                }
            });

        ui.interact(table.inner_rect, table.id.with("response"), egui::Sense::empty())
    }
}

impl TableData for TaggedImages {
    fn rows_number(&self) -> usize {
        self.len()
    }

    fn draw_cell(&self, ui: &mut Ui, row: usize, col: usize) {
        if col == 0 {
            ui.image(self.files[row].path.to_str().unwrap());
        } else if col == 1 {
            ui.horizontal_centered(|ui| {
                ui.label(self.files[row].path.file_name().unwrap().to_str().unwrap())
            });
        }
    }
}