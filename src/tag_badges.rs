use crate::model::Tag;
use egui::{Color32, Rect, TextStyle, Ui, vec2};

pub fn color(id: usize) -> Color32 {
    const COLORS: [Color32; 8] = [
        Color32::from_rgb(255, 202, 190),
        Color32::from_rgb(159, 225, 203),
        Color32::from_rgb(198, 185, 251),
        Color32::from_rgb(255, 217, 153),
        Color32::from_rgb(164, 213, 252),
        Color32::from_rgb(249, 183, 213),
        Color32::from_rgb(201, 230, 156),
        Color32::from_rgb(151, 223, 231),
    ];
    COLORS[id % COLORS.len()]
}

pub fn paint(ui: &Ui, row: Rect, tags: &[&Tag]) -> usize {
    const GAP: f32 = 3.;
    const PAD: f32 = 10.;
    let ink = Color32::from_rgb(30, 36, 48);
    let painter = ui.painter().with_clip_rect(row);
    let font = TextStyle::Small.resolve(ui.style());
    let layout = |label| painter.layout_no_wrap(label, font.clone(), ink);
    let mut badges = Vec::new();
    let mut used = 0.;
    for tag in tags {
        let text = layout(tag.name.clone());
        let width = text.size().x + PAD;
        if used + width > row.width() {
            break;
        }
        badges.push((text, color(tag.id)));
        used += width + GAP;
    }
    // Reserve room for the counter, including changes in its digit count.
    let mut hidden = tags.len() - badges.len();
    while hidden > 0 {
        let text = layout(format!("+{hidden}"));
        if used + text.size().x + PAD <= row.width() || badges.is_empty() {
            used += text.size().x + PAD + GAP;
            badges.push((text, Color32::from_rgb(216, 222, 232)));
            break;
        }
        let (last, _) = badges.pop().unwrap();
        used -= last.size().x + PAD + GAP;
        hidden += 1;
    }
    let mut x = row.center().x - (used - GAP) / 2.;
    for (text, fill) in badges {
        let width = text.size().x + PAD;
        let rect = Rect::from_min_size(egui::pos2(x, row.top()), vec2(width, row.height()));
        painter.rect_filled(rect, 5., fill);
        painter.galley(rect.center() - text.size() / 2., text, ink);
        x += width + GAP;
    }
    hidden
}

#[test]
fn overflow_counts_only_hidden_tags() {
    let ctx = egui::Context::default();
    let mut frame = ctx.run_ui(Default::default(), |ui| {
        let row = Rect::from_min_size(ui.min_rect().min, vec2(150., 20.));
        let short = Tag {
            id: 1,
            name: "Лес".into(),
        };
        let long = Tag {
            id: 2,
            name: "Очень длинное название тега".repeat(4),
        };
        assert_eq!(paint(ui, row, &[]), 0);
        assert_eq!(paint(ui, row, &[&short]), 0);
        assert_eq!(paint(ui, row, &[&long]), 1);
        assert_eq!(paint(ui, row, &[&short, &long, &short]), 2);
    });
    frame.textures_delta.clear();
}
