//! The Browser's dedicated disclosure target for model groups (#4596).
//!
//! Provenance: original CamCraft tree geometry over egui input responses.

use egui::{Pos2, Rect, Shape, Stroke, Ui, Vec2};

use super::painted::{Kind, Row, TreeHit};
use super::theme::Tokens;

#[allow(clippy::too_many_arguments)]
pub(super) fn pick(
    ui: &mut Ui,
    rect: Rect,
    row: &Row,
    index: usize,
    glyph_px: f32,
    inset_x: f32,
    indent: f32,
    hit: &mut TreeHit,
) -> Option<(Rect, bool)> {
    let Kind::ModelGroup(expanded) = row.kind else {
        return None;
    };
    let x = rect.left() + inset_x + row.depth as f32 * indent;
    let target = Rect::from_center_size(
        Pos2::new(x, rect.center().y),
        Vec2::splat(glyph_px.max(12.0)),
    )
    .intersect(rect);
    let response = ui.interact(
        target,
        ui.scope_id().with(("tree-disclosure", index)),
        egui::Sense::click(),
    );
    if response.clicked() {
        hit.disclosure = Some(index);
    }
    let verb = if expanded { "Collapse" } else { "Expand" };
    response.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Button,
            true,
            format!("{verb} model group {}", row.label),
        )
    });
    Some((target, expanded))
}

pub(super) fn paint(shapes: &mut Vec<Shape>, rect: Rect, expanded: bool, pal: &Tokens) {
    let points = if expanded {
        vec![
            rect.center() + Vec2::new(-3.0, -2.0),
            rect.center() + Vec2::new(3.0, -2.0),
            rect.center() + Vec2::new(0.0, 3.0),
        ]
    } else {
        vec![
            rect.center() + Vec2::new(-2.0, -3.0),
            rect.center() + Vec2::new(3.0, 0.0),
            rect.center() + Vec2::new(-2.0, 3.0),
        ]
    };
    shapes.push(Shape::convex_polygon(points, pal.text_dim, Stroke::NONE));
}
