//! BluePrint: CamCraft's view when a host app draws the chrome (BluePrint Edition's
//! Manufacture): the host's view background, a right click that opens the view's menu and a
//! right drag that pans, as in the host's own view. Off (the default), none of this runs.

use crate::interact;
use crate::state::{DragMode, State};

thread_local! {
    /// The host app draws the menu bar, the ribbon and the status.
    static HOST_CHROME: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Leave the menu bar, the ribbon and the status to the host app, which shows them in its own
/// chrome from `panes::host` (on), or draw them (off, the default).
pub(crate) fn set_host_chrome(on: bool) {
    HOST_CHROME.with(|h| h.set(on));
}

/// Whether the host app draws the chrome ([`set_host_chrome`]).
pub(crate) fn host_chrome() -> bool {
    HOST_CHROME.with(std::cell::Cell::get)
}

/// Hosted, the host's view background under the transparent 3D image at `at`.
pub(super) fn background(ui: &egui::Ui, at: egui::Rect) {
    if !super::super::hosted() {
        return;
    }
    let t = solidcraft_theme::Tokens::view();
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(at.left_top(), t.viewport_top);
    mesh.colored_vertex(at.right_top(), t.viewport_top);
    mesh.colored_vertex(at.right_bottom(), t.viewport_bottom);
    mesh.colored_vertex(at.left_bottom(), t.viewport_bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));
}

/// Where a hosted right press in the view landed, until it pans or opens the menu.
fn right_id(view: egui::Id) -> egui::Id {
    view.with("host_right_press")
}

/// Hosted, a right press is held until it travels (a pan) or is released (the menu); true when
/// it was held, so the caller does not start its own pan.
pub(super) fn hold_right_press(ui: &egui::Ui, view: egui::Id, p: egui::Pos2) -> bool {
    if host_chrome() {
        ui.data_mut(|d| d.insert_temp(right_id(view), [p.x, p.y]));
    }
    host_chrome()
}

/// A held right press released where it landed opens the view's menu there.
pub(super) fn release_right(ui: &egui::Ui, view: egui::Id, pos: Option<egui::Pos2>) {
    if ui.input(|i| i.pointer.button_released(egui::PointerButton::Secondary))
        && let Some(q) = ui.data_mut(|d| d.remove_temp::<[f32; 2]>(right_id(view)))
        && let Some(p) = pos.filter(|p| p.distance(egui::pos2(q[0], q[1])) <= interact::CLICK_TRAVEL_PX)
    {
        ui.data_mut(|d| d.insert_temp(right_id(view).with("menu"), (p, true)));
    }
}

/// A held right press travelled past the click distance: it pans from here on ([`pan`]).
pub(super) fn right_travelled(ui: &egui::Ui, view: egui::Id, pos: Option<egui::Pos2>) -> bool {
    let travelled = ui
        .data(|d| d.get_temp::<[f32; 2]>(right_id(view)))
        .zip(pos)
        .is_some_and(|(q, p)| p.distance(egui::pos2(q[0], q[1])) > interact::CLICK_TRAVEL_PX);
    if travelled {
        ui.data_mut(|d| d.remove::<[f32; 2]>(right_id(view)));
    }
    travelled
}

/// The travelled right press becomes the view's pan.
pub(super) fn pan(state: &mut State, motion: egui::Vec2) {
    state.drag = Some(DragMode::Pan);
    state.cam.pan(motion.x, motion.y);
}

/// The view's menu when a host draws CamCraft: Frame all, the grid, the origin axes and every
/// toolpath, and the projection, in the kit's menu. Open where a right click landed until a row
/// is picked, a press lands elsewhere, or Escape.
pub(super) fn menu(ui: &mut egui::Ui, state: &mut State, view: egui::Id) {
    use crate::viewport::ProjectionMode;
    use solidcraft_ui_kit::menu::{Item, Menu, MenuAnchor};
    let id = right_id(view).with("menu");
    if !host_chrome() {
        return;
    }
    let Some((at, fresh)) = ui.data(|d| d.get_temp::<(egui::Pos2, bool)>(id)) else { return };
    let perspective = state.cam.projection == ProjectionMode::Perspective;
    let items = [
        Item::action("frame", "Frame all", "fit"),
        Item::sep(),
        Item::action("grid", "Grid", "").checked(state.show_grid),
        Item::action("axes", "Origin axes", "").checked(state.show_world_axes),
        Item::action("paths", "All toolpaths", "").checked(state.show_all_paths),
        Item::sep(),
        Item::action("perspective", "Perspective", "").checked(perspective),
        Item::action("orthographic", "Orthographic", "").checked(!perspective),
    ];
    let out = Menu::popup(ui.ctx(), id.with("popup"), MenuAnchor::Point(at), &items, fresh);
    if let Some(item) = &out.picked {
        match item.id.as_str() {
            "frame" => crate::actions::frame_all(state),
            "grid" => state.show_grid = !state.show_grid,
            "axes" => state.show_world_axes = !state.show_world_axes,
            "paths" => state.toggle_all_toolpaths(),
            "perspective" => state.cam.projection = ProjectionMode::Perspective,
            "orthographic" => state.cam.projection = ProjectionMode::Orthographic,
            _ => {}
        }
    }
    if out.picked.is_some() || out.close {
        ui.data_mut(|d| d.remove::<(egui::Pos2, bool)>(id));
    } else if fresh {
        ui.data_mut(|d| d.insert_temp(id, (at, false)));
    }
}
