use crate::image_loader::DirLoader;
use crate::model::TaggedImages;
use eframe::egui;
use egui_file_dialog::FileDialog;
use std::path::PathBuf;

mod image_loader;
mod images_list_widget;
mod model;
mod selection;
mod tag_badges;
mod tags_editor;

fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_maximized(true),
        ..Default::default()
    };

    eframe::run_native(
        "My egui App",
        options,
        Box::new(|_| Ok(Box::<MyApp>::default())),
    )
}

struct MyApp {
    selection: selection::Selection,
    error: Option<String>,
    file_dialog: FileDialog,
    project: Option<(TaggedImages, DirLoader)>,
    tags_editor: tags_editor::Editor,
}

impl MyApp {
    fn save_project(&mut self) -> bool {
        if let Some((project, _)) = &self.project
            && let Err(err) = project.save()
        {
            self.error = Some(format!("Cannot save project: {err:#}"));
            return false;
        }
        true
    }

    fn open_project(&mut self, path: PathBuf) {
        if !self.save_project() {
            return;
        }
        match TaggedImages::new(path) {
            Ok(images) => {
                self.selection = Default::default();
                self.project = Some((images, DirLoader::new()));
                self.tags_editor = tags_editor::Editor::new();
                self.error = None;
            }
            Err(err) => self.error = Some(format!("{err:#}")),
        }
    }

    fn close_project(&mut self) -> bool {
        if !self.save_project() {
            return false;
        }
        self.selection = Default::default();
        self.project = None;
        self.tags_editor = tags_editor::Editor::new();
        self.error = None;
        true
    }
}

impl Default for MyApp {
    fn default() -> Self {
        Self {
            selection: Default::default(),
            error: None,
            file_dialog: FileDialog::new(),
            tags_editor: tags_editor::Editor::new(),
            project: None,
        }
    }
}

impl eframe::App for MyApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.close_project() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

impl MyApp {
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("Open directory").clicked() {
                    self.file_dialog.pick_directory();
                }
                ui.add_enabled_ui(self.project.is_some(), |ui| {
                    if ui.button("Tags editor").clicked() {
                        self.tags_editor.show();
                    }
                    if ui.button("Close project").clicked() {
                        self.close_project();
                    }
                });
            });

            self.file_dialog.update(ui);
            if let Some(d) = self.file_dialog.take_picked() {
                self.open_project(d);
            }

            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }

            if let Some((images, loader)) = &mut self.project {
                self.tags_editor.update(ui, images);
                let max_panel_width = ui.available_width() * 0.45;
                egui::Panel::right("image_tags")
                    .size_range(140_f32.min(max_panel_width)..=max_panel_width)
                    .default_size(220_f32.min(max_panel_width))
                    .show(ui, |ui| {
                        self.selection.panel(ui, images);
                    });
                ui.scope_builder(
                    egui::UiBuilder::new().max_rect(ui.available_rect_before_wrap()),
                    |ui| {
                        if images.files.is_empty() {
                            ui.label("No JPEG or PNG images found in this directory.");
                        } else {
                            images_list_widget::show(
                                ui,
                                &images.files,
                                &images.tags,
                                loader,
                                &mut self.selection,
                            );
                        }
                    },
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_and_closing_preserve_project_tags() {
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let mut app = MyApp::default();
        app.open_project(first.path().into());
        let tags = &mut app.project.as_mut().unwrap().0.tags;
        tags.add("Зима");
        tags.add("Удалить");
        tags.remove(2);

        app.open_project(second.path().into());
        assert_eq!(app.project.as_ref().unwrap().0.tags.iter().count(), 0);
        assert!(app.close_project());
        assert!(app.project.is_none());
        assert!(second.path().join(".tags.json").is_file());

        app.open_project(first.path().into());
        let tags = &mut app.project.as_mut().unwrap().0.tags;
        tags.add("Лето");
        assert!(app.close_project());
        let project = TaggedImages::new(first.path()).unwrap();
        let saved: Vec<_> = project
            .tags
            .iter()
            .map(|t| (t.id, t.name.as_str()))
            .collect();
        assert_eq!(saved, [(1, "Зима"), (3, "Лето")]);
    }

    #[test]
    fn failed_save_keeps_project_open() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = MyApp::default();
        app.open_project(dir.path().into());
        std::fs::create_dir(dir.path().join(".tags.json")).unwrap();
        assert!(!app.close_project());
        assert!(app.project.is_some());
        assert!(app.error.is_some());
    }

    #[test]
    fn invalid_json_is_preserved() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".tags.json");
        std::fs::write(&path, "{").unwrap();
        let mut app = MyApp::default();
        app.open_project(dir.path().into());
        assert!(app.error.is_some());
        assert!(app.project.is_none());
        assert!(app.close_project());
        assert_eq!(std::fs::read_to_string(path).unwrap(), "{");
    }
}

#[test]
fn thumbnail_is_visible_with_tags_panel() {
    check_thumbnail("photo.jpg", 900., 149.);
    check_thumbnail("photo.PNG", 320., 149.);
}

#[cfg(test)]
fn check_thumbnail(name: &str, width: f32, minimum: f32) {
    let dir = tempfile::tempdir().unwrap();
    image::RgbImage::new(300, 300)
        .save(dir.path().join(name))
        .unwrap();
    let mut app = MyApp::default();
    app.open_project(dir.path().into());
    app.project.as_mut().unwrap().0.tags.add("test");
    let ctx = egui::Context::default();
    for _ in 0..100 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(width, 600.),
            )),
            ..Default::default()
        };
        let mut frame = ctx.run_ui(input, |ui| app.show(ui));
        frame.textures_delta.clear();
        if let Some(Ok(texture)) = app.project.as_ref().unwrap().1.get(0) {
            for shape in frame.shapes {
                if shape.shape.texture_id() == texture.id() {
                    let rect = shape
                        .shape
                        .visual_bounding_rect()
                        .intersect(shape.clip_rect);
                    assert!(
                        rect.width() >= minimum && rect.height() >= minimum,
                        "{rect:?}"
                    );
                    return;
                }
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    panic!("No thumbnail drawn");
}
