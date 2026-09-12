use eframe::egui::response::Flags;
use eframe::egui::{pos2, vec2, Id, LayerId, Order, Rect, Response, Sense, StrokeKind, Ui, Vec2, Widget, Color32};
use eframe::epaint::ColorMode::Solid;
use eframe::epaint::PathStroke;

pub struct TableWidget {}

impl TableWidget {
    pub fn new() -> Self {
        Self {}
    }
}

impl Widget for TableWidget {
    fn ui(self, ui: &mut Ui) -> Response {
        let (resp, p) = ui.allocate_painter(vec2(200.0, 200.0), Sense::FOCUSABLE);

        p.line(
            vec![pos2(0.0, 0.0), pos2(150.0, 150.0)],
            PathStroke {
                width: 1.0,
                color: Solid(Color32::WHITE),
                kind: StrokeKind::Inside,
            },
        );

        resp

        // Response{
        //     ctx: Default::default(),
        //     layer_id: LayerId::new(Order::Foreground, Id::new("aaaa")),
        //     id: Id::new("bbb"),
        //     rect: Rect { min: Default::default(), max: Default::default() },
        //     interact_rect: Rect { min: Default::default(), max: Default::default() },
        //     sense: Sense::empty(),
        //     interact_pointer_pos_or_nan: Default::default(),
        //     intrinsic_size_or_nan: Default::default(),
        //     flags: Flags::empty(),
        // }
    }
}
