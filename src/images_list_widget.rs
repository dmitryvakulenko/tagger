use crate::image_loader::{DirLoader, THUMBNAIL_SIZE};
use crate::model::{ImageWithTag, TagsList};
use crate::selection::Selection;
use egui::{Align2, Color32, Rect, ScrollArea, TextStyle, Ui, pos2, vec2};
use std::ops::Range;

const SIDE: f32 = THUMBNAIL_SIZE as f32;

fn visible_files(viewport: Rect, pitch: f32, columns: usize, count: usize) -> Range<usize> {
    let mut first = (viewport.top() / pitch).floor() as usize;
    if first as f32 * pitch + SIDE <= viewport.top() {
        first += 1;
    }
    let end = (viewport.bottom() / pitch).ceil() as usize;
    (first * columns).min(count)..(end * columns).min(count)
}

pub fn show(
    ui: &mut Ui,
    files: &[ImageWithTag],
    tags: &TagsList,
    loader: &mut DirLoader,
    selection: &mut Selection,
) -> egui::scroll_area::ScrollAreaOutput<()> {
    ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();
    let scroll = ScrollArea::vertical().auto_shrink([false, false]);
    scroll.show_viewport(ui, |ui, viewport| {
        let spacing = ui.spacing().item_spacing;
        let width = ui.available_width();
        let columns = (((width + spacing.x) / (SIDE + spacing.x)).floor() as usize).max(1);
        let font = TextStyle::Body.resolve(ui.style());
        let caption_font = TextStyle::Small.resolve(ui.style());
        let caption_height = ui.text_style_height(&TextStyle::Small);
        let badge_height = caption_height + 5.;
        let pitch = SIDE + badge_height + caption_height + 3. * spacing.y;
        ui.set_height(files.len().div_ceil(columns) as f32 * pitch);
        let origin = ui.max_rect().min;
        let range = visible_files(viewport, pitch, columns, files.len());
        loader.update(ui.ctx(), files, range.clone());

        // The caption of the previous row can still be visible on its own.
        let start = (viewport.top() / pitch).floor() as usize * columns;
        for idx in start..range.end {
            let offset = vec2(
                (idx % columns) as f32 * (SIDE + spacing.x),
                (idx / columns) as f32 * pitch,
            );
            let rect = Rect::from_min_size(origin + offset, vec2(SIDE.min(width), SIDE));
            let cell = Rect::from_min_size(rect.min, vec2(rect.width(), pitch - spacing.y));
            let response = ui.interact(cell, ui.scope_id().with(idx), egui::Sense::click());
            if response.clicked() {
                selection.click(idx, ui.input(|i| i.modifiers));
                ui.ctx().request_repaint();
            }
            let selected = selection.contains(idx);
            let color = if selected {
                ui.painter()
                    .rect_filled(cell, 3., Color32::from_rgb(28, 93, 177));
                Color32::WHITE
            } else {
                ui.visuals().text_color()
            };
            if range.contains(&idx) {
                match loader.get(idx) {
                    Some(Ok(texture)) => {
                        let size = texture.resolution_vec2();
                        let scale = (rect.width() / size.x).min(1.0);
                        ui.painter().image(
                            texture.id(),
                            Rect::from_center_size(rect.center(), size * scale),
                            Rect::from_min_max(pos2(0., 0.), pos2(1., 1.)),
                            Color32::WHITE,
                        );
                    }
                    Some(Err(err)) => {
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            "Load failed",
                            font.clone(),
                            ui.visuals().error_fg_color,
                        );
                        response.clone().on_hover_text(err);
                    }
                    None => {
                        ui.painter().text(
                            rect.center(),
                            Align2::CENTER_CENTER,
                            "…",
                            font.clone(),
                            color,
                        );
                    }
                }
            }
            if selected {
                ui.painter().rect_stroke(
                    rect,
                    2.,
                    (3., Color32::from_rgb(62, 164, 255)),
                    egui::StrokeKind::Inside,
                );
            }
            let badges = Rect::from_min_size(
                rect.left_bottom() + vec2(0., spacing.y),
                vec2(rect.width(), badge_height),
            );
            let ids = &files[idx].tags;
            if !ids.is_empty() && ui.is_rect_visible(badges) {
                let assigned: Vec<_> = tags.iter().filter(|tag| ids.contains(&tag.id)).collect();
                let hidden = crate::tag_badges::paint(ui, badges, &assigned);
                if hidden > 0 && ui.rect_contains_pointer(badges) {
                    response.on_hover_ui(|ui| {
                        for tag in assigned {
                            ui.label(&tag.name);
                        }
                    });
                }
            }
            let caption = Rect::from_min_size(
                badges.left_bottom() + vec2(0., spacing.y),
                vec2(rect.width(), caption_height),
            );
            let name = files[idx]
                .path
                .file_name()
                .unwrap_or_default()
                .to_string_lossy();
            ui.painter().with_clip_rect(caption).text(
                caption.center_top(),
                Align2::CENTER_TOP,
                name,
                caption_font.clone(),
                if selected {
                    color
                } else {
                    ui.visuals().weak_text_color()
                },
            );
        }
    })
}

#[test]
fn only_rows_with_visible_thumbnails_are_requested() {
    let rows = |top, bottom| {
        visible_files(
            Rect::from_min_max(pos2(0., top), pos2(500., bottom)),
            180.,
            3,
            8,
        )
    };
    assert_eq!(rows(0., 180.), 0..3);
    assert_eq!(rows(149., 181.), 0..6);
    assert_eq!(rows(150., 180.), 3..3);
    assert_eq!(rows(180., 540.), 3..8);
    assert_eq!(rows(540., 720.), 8..8);
}

#[test]
fn wheel_scrolls_over_the_image_grid() {
    use egui::{Context, Event, RawInput};
    let ctx = Context::default();
    let files: Vec<_> = (0..60)
        .map(|i| ImageWithTag::new(format!("{i}.jpg"), vec![]))
        .collect();
    let mut loader = DirLoader::new();
    let mut offset = 0.;
    let mut width = 0.;
    for frame in 0..4 {
        let mut input = RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(640., 400.))),
            ..Default::default()
        };
        input.events.push(Event::PointerMoved(pos2(320., 200.)));
        if frame == 2 {
            input.events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0., -200.),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Unknown,
                modifiers: Default::default(),
            });
        }
        let mut frame_output = ctx.run_ui(input, |ui| {
            let output = show(
                ui,
                &files,
                &TagsList::new(),
                &mut loader,
                &mut Selection::default(),
            );
            width = output.inner_rect.width();
            offset = output.state.clamped_offset().y;
        });
        frame_output.textures_delta.clear();
    }
    assert!(width > 500., "grid width: {width}");
    assert!(offset > 0., "scroll offset: {offset}");
}
