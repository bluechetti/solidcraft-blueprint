//! UI plan F2 (#4494, design on #3025): the per-user settings that moved
//! into the Settings window from other places - "Show origin names" (the
//! browser's View door), "Import tool holders" (the tool library's Import…
//! menu) and "Offline only" (the AI Chat). Each one keeps its old setter
//! and its old per-user file, so an older file shows the same value; none
//! is a command (#877). The old places keep a link to the new row.
//!
//! Provenance: our own rows, written from issues #3025 and #4494; our own
//! wording. No vendor material.

use egui::Ui;

use super::layout;
use super::settings_window::{self, Section};
use crate::state::State;

/// The Graphics row (it was in the browser's View door, #645).
pub(crate) const SHOW_ORIGIN_NAMES: &str = "Show origin names";
/// The Tools and import row (it was in the Import… menu, #889).
pub(crate) const IMPORT_HOLDERS: &str = "Import tool holders";
/// The AI row (it was in the AI Chat, #1945).
pub(crate) const OFFLINE_ONLY: &str = "Offline only";

/// The links that the old places show in place of the moved rows.
pub(crate) const LINK_ORIGIN_NAMES: &str = "Origin names: in Settings\u{2026}";
pub(crate) const LINK_HOLDERS: &str = "Tool holders: in Settings\u{2026}";
pub(crate) const LINK_OFFLINE: &str = "Offline only: in Settings\u{2026}";

/// A link to one section of the Settings window. True when it was clicked
/// (the window is then open on `section`), so a menu can close.
pub(crate) fn link(ui: &mut Ui, state: &mut State, text: &str, section: Section) -> bool {
    let clicked = ui.link(text).on_hover_text("Open this setting in the Settings window.").clicked();
    if clicked {
        settings_window::open_at(state, section);
    }
    clicked
}

/// The Graphics section's "Show origin names" row, through the browser's
/// old setter (`State::set_gizmo_names`, kept in `view.json`).
pub(crate) fn origin_names_row(ui: &mut Ui, state: &mut State) {
    let mut on = state.show_gizmo_names;
    let r = layout::check_row(ui, SHOW_ORIGIN_NAMES, &mut on)
        .on_hover_text("Show the name of each origin (for example G54) beside its axes in the view.");
    if r.changed() {
        state.set_gizmo_names(on);
    }
}

/// The Tools and import section: the holders choice of a tool library
/// import (`ImportTools`' `holders` parameter, kept in `prefs.json`).
pub(crate) fn tools(ui: &mut Ui, state: &mut State) {
    let mut on = state.import_tool_holders;
    let r = layout::check_row(ui, IMPORT_HOLDERS, &mut on).on_hover_text(
        "Take the holder body of each tool from the library file. When clear, tools arrive with their holder cylinder only.",
    );
    if r.changed() {
        state.set_import_tool_holders(on);
    }
    if settings_window::reset_button(ui, "Import the tool holders with the tools.") && !state.import_tool_holders {
        state.set_import_tool_holders(true);
    }
}

/// The AI section: the AI Chat's offline policy (kept in `prefs.json`).
pub(crate) fn ai(ui: &mut Ui, state: &mut State) {
    let mut on = state.ai_chat.offline_only;
    let r = layout::check_row(ui, OFFLINE_ONLY, &mut on)
        .on_hover_text("The AI Chat uses local models only. It never sends a request to a cloud provider.");
    if r.changed() {
        set_offline_only(state, on);
    }
    if settings_window::reset_button(ui, "Permit cloud providers in the AI Chat.") && state.ai_chat.offline_only {
        set_offline_only(state, false);
    }
}

fn set_offline_only(state: &mut State, on: bool) {
    state.ai_chat.offline_only = on;
    state.persist_prefs();
}
