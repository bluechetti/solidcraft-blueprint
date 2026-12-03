//! The machine-mode tabs above the ribbon cells, split from panes.rs
//! (#4393); our own design notes.

use egui::{Rect, Sense, Ui};

use crate::machine_modes;
use crate::state::State;

use crate::egui_app::theme::Tokens;

/// The workspace tab strip above the ribbon cells: one
/// tab per machine mode in `machine_modes::MACHINE_MODES`, the running
/// kind's tab joined to the strip below and underlined in the accent,
/// the rest quiet until hover. A click switches workspaces through the
/// undoable `LoadBuiltinMachine` command. If the mounted kind has no
/// tab, all tabs stay inactive and the workspace switch still works.
pub(super) fn ribbon_tabs(ui: &mut Ui, state: &mut State, pal: &Tokens, strip: Rect, band: Rect) -> f32 {
    ui.painter().rect_filled(band, 0.0, pal.ink);
    ui.painter().line_segment(
        [
            egui::Pos2::new(band.left(), band.bottom() - 0.5),
            egui::Pos2::new(band.right(), band.bottom() - 0.5),
        ],
        egui::Stroke::new(1.0, pal.border),
    );
    let current = camcraft_app::machine::kind_of(&state.world);
    let font = egui::FontId::proportional(pal.font_label);
    let mut x = strip.left() + pal.item_spacing_x;
    for (kind, caption, machine) in machine_modes::MACHINE_MODES {
        let active = kind == current;
        let ink = if active { pal.text } else { pal.text_dim };
        let galley = ui
            .painter()
            .layout_no_wrap(caption.to_uppercase(), font.clone(), ink);
        let w = galley.size().x + pal.ribbon_tab_pad_x * 2.0;
        let r = Rect::from_min_max(
            egui::Pos2::new(x, band.top()),
            egui::Pos2::new(x + w, band.bottom()),
        );
        let resp = ui.interact(r, ui.scope_id().with(("ribbon-tab", caption)), Sense::click());
        let painter = ui.painter();
        if active {
            painter.rect_filled(
                Rect::from_min_max(r.min, egui::Pos2::new(r.right(), r.bottom() - 1.0)),
                0.0,
                pal.strip_fill(),
            );
            let pad = (pal.ribbon_tab_pad_x * 0.5).min(w * 0.25);
            painter.line_segment(
                [
                    egui::Pos2::new(r.left() + pad, r.bottom() - 1.0),
                    egui::Pos2::new(r.right() - pad, r.bottom() - 1.0),
                ],
                egui::Stroke::new(pal.ribbon_tab_stroke, pal.accent),
            );
        } else if resp.clicked() || resp.is_pointer_button_down_on() {
            painter.rect_filled(r, pal.radius_widget, pal.accent);
        } else if resp.hovered() {
            painter.rect_filled(r, pal.radius_widget, pal.field_hover);
        }
        painter.galley(
            egui::Pos2::new(
                r.center().x - galley.size().x * 0.5,
                r.center().y - galley.size().y * 0.5,
            ),
            galley,
            ink,
        );
        let clicked = resp.clicked();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, caption));
        ui.ctx().accesskit_node_builder(resp.id, |b| {
            b.set_role(egui::accesskit::Role::Tab);
            b.set_selected(active);
        });
        resp.on_hover_text(format!("{caption} workspace - mounts {machine} (undoable)"));
        if clicked {
            machine_modes::set_machine_mode(state, kind);
        }
        x += w + pal.ribbon_tab_gap;
    }
    x
}
