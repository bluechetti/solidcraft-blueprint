//! BluePrint: when a host app draws the chrome (BluePrint Edition's Manufacture), the Browser
//! card's View, Expand all and Collapse all leave the strip over its tree for the card's own
//! "..." menu, as SolidCraft's panels keep theirs. The panel runtime lists the rows its
//! controller advertises and hands a picked one back to it; the controller holds no State, so
//! the rows are a snapshot taken where the shell has it ([`frame`]) and a pick waits there for the
//! next frame. Standalone, nothing is advertised and the strip stays.

use std::cell::RefCell;

use solidcraft_panel_layout::ControlId;
use solidcraft_ui_kit::panel_runtime::RuntimeAction;

use crate::state::{State, UiTarget};
use crate::viewport::ProjectionMode;

thread_local! {
    /// This frame's rows of the Browser card's menu (empty standalone).
    static ROWS: RefCell<Vec<RuntimeAction>> = const { RefCell::new(Vec::new()) };
    /// Rows picked since the last frame, oldest first.
    static PICKED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

const ENVELOPE_OFF: &str = "Mount a machine on the active setup to show its work envelope.";

fn row(id: &str, label: &str, pressed: Option<bool>) -> Option<RuntimeAction> {
    Some(RuntimeAction { id: ControlId::new(id).ok()?, label: label.to_owned(), enabled: true, disabled_reason: None, pressed })
}

fn rows_for(state: &State) -> Vec<RuntimeAction> {
    let mounted = crate::work_envelope::machine_mounted(state);
    let envelope_on = mounted && state.show_work_envelope;
    let perspective = state.cam.projection == ProjectionMode::Perspective;
    let gated = |id: &str, label: &str, on: bool, enabled: bool, why: &str| {
        row(id, label, Some(on)).map(|r| RuntimeAction { enabled, disabled_reason: (!enabled).then(|| why.to_owned()), ..r })
    };
    [
        row("browser.tool_library", "Tool library…", None),
        row("browser.axes", "Show world origin axes", Some(state.show_world_axes)),
        row("browser.paths", "Show all toolpaths", Some(state.show_all_paths)),
        gated("browser.envelope", "Show work envelope", state.show_work_envelope, mounted, ENVELOPE_OFF),
        gated("browser.operator_side", crate::operator_side::SWITCH, state.show_operator_side, envelope_on, crate::operator_side::TIP_OFF),
        row("browser.perspective", "Perspective", Some(perspective)),
        row("browser.orthographic", "Orthographic", Some(!perspective)),
        row("browser.expand", "Expand all", None),
        row("browser.collapse", "Collapse all", None),
    ]
    .into_iter()
    .flatten()
    .collect()
}

/// Once a frame, where the shell holds the State: run the rows picked since the last frame,
/// then take this frame's rows (none unless a host draws the chrome).
pub(super) fn frame(state: &mut State) {
    for id in PICKED.with(|p| std::mem::take(&mut *p.borrow_mut())) {
        run(state, &id);
    }
    let rows = if crate::egui_app::shell::host_chrome() { rows_for(state) } else { Vec::new() };
    ROWS.with(|r| *r.borrow_mut() = rows);
}

fn run(state: &mut State, id: &str) {
    match id {
        "browser.tool_library" => crate::actions::target(state, UiTarget::Tool(String::new())),
        "browser.axes" => state.show_world_axes = !state.show_world_axes,
        "browser.paths" => state.toggle_all_toolpaths(),
        "browser.envelope" => state.show_work_envelope = !state.show_work_envelope,
        "browser.operator_side" => state.show_operator_side = !state.show_operator_side,
        "browser.perspective" => state.cam.projection = ProjectionMode::Perspective,
        "browser.orthographic" => state.cam.projection = ProjectionMode::Orthographic,
        "browser.expand" => state.set_browser_open(true),
        "browser.collapse" => state.set_browser_open(false),
        _ => {}
    }
}

/// The Browser card's menu rows for its controller's presentation.
pub(super) fn rows() -> Vec<RuntimeAction> {
    ROWS.with(|r| r.borrow().clone())
}

/// The panel runtime handed back a picked row; it runs at the next [`frame`].
pub(super) fn picked(action: &ControlId) {
    PICKED.with(|p| p.borrow_mut().push(action.0.clone()));
}

/// Whether the Browser's menu lives in its card (so its strip is not drawn).
pub(crate) fn in_card() -> bool {
    crate::egui_app::shell::host_chrome()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::egui_app::shell::set_host_chrome;

    /// Standalone the card's menu is empty (the strip stays); hosted it holds the View rows, and
    /// a picked row runs at the next frame.
    #[test]
    fn hosted_the_browser_menu_rows_run_where_the_state_is() {
        let mut state = State::new();
        set_host_chrome(false);
        frame(&mut state);
        assert!(rows().is_empty() && !in_card(), "standalone: no menu rows, the strip draws");
        set_host_chrome(true);
        frame(&mut state);
        let ids: Vec<String> = rows().iter().map(|r| r.id.0.clone()).collect();
        assert_eq!(ids.len(), 9, "{ids:?}");
        assert!(in_card());
        let axes = state.show_world_axes;
        picked(&ControlId::new("browser.axes").expect("id"));
        assert_eq!(state.show_world_axes, axes, "a pick waits for the next frame");
        frame(&mut state);
        assert_eq!(state.show_world_axes, !axes, "the next frame runs it");
        let row = rows().into_iter().find(|r| r.id.0 == "browser.axes").expect("axes row");
        assert_eq!(row.pressed, Some(!axes), "the row's check follows the state");
        set_host_chrome(false);
    }
}
