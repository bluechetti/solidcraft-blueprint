//! #4563: the UI scale. A user on a display that reports a scale of 1.0
//! makes the whole UI larger: in the Settings window (Appearance) or with
//! Ctrl+Plus / Ctrl+Minus / Ctrl+0. Each choice zooms egui at once, goes
//! to the per-user view file, queues no command, and "Reset to defaults"
//! puts 100 % back.
//! Gate map: covers ui::egui_app::ui_scale, ui::egui_app::settings_window,
//! ui::state_view, app::view through the State handoff.
//! Provenance: our own tests over our own window and keys; no vendor material.

use camcraft_app::view::{self, UiScale};
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

use super::super::settings_drop::SETTINGS;
use super::super::settings_window::{self as settings, Section};
use super::*;

type H = Harness<'static, ShellUi>;

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("camcraft-ui-scale-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("make the test folder");
    d
}

/// A shell that keeps its view settings in `dir`.
fn shell_in(dir: &std::path::Path) -> H {
    let mut h = shell_harness();
    h.state_mut().state.view_store = Some(dir.join(view::FILE_NAME));
    h.run();
    h
}

fn zoom(h: &H) -> f32 {
    h.ctx.zoom_factor()
}

fn ctrl(h: &mut H, key: egui::Key) {
    h.key_press_modifiers(egui::Modifiers::COMMAND, key);
    h.run_steps(3);
}

#[test]
fn ctrl_plus_minus_and_zero_step_the_ui_scale_and_keep_it() {
    let dir = temp_dir("keys");
    let file = dir.join(view::FILE_NAME);
    let mut h = shell_in(&dir);
    assert_eq!(h.state().state.ui_scale, UiScale::default());
    assert!((zoom(&h) - 1.0).abs() < 1e-6, "100 % on a fresh state");
    ctrl(&mut h, egui::Key::Plus);
    assert_eq!(h.state().state.ui_scale, UiScale::P125, "Ctrl+Plus is one step up");
    assert!((zoom(&h) - 1.25).abs() < 1e-6, "egui draws at the new scale");
    assert_eq!(view::load(&file).0.ui_scale, UiScale::P125, "kept at once");
    ctrl(&mut h, egui::Key::Equals);
    assert_eq!(h.state().state.ui_scale, UiScale::P150, "Ctrl+= is Ctrl+Plus without Shift");
    ctrl(&mut h, egui::Key::Minus);
    assert_eq!(h.state().state.ui_scale, UiScale::P125, "Ctrl+Minus is one step down");
    ctrl(&mut h, egui::Key::Num0);
    assert_eq!(h.state().state.ui_scale, UiScale::P100, "Ctrl+0 resets");
    assert!((zoom(&h) - 1.0).abs() < 1e-6);
    ctrl(&mut h, egui::Key::Minus);
    ctrl(&mut h, egui::Key::Minus);
    assert_eq!(h.state().state.ui_scale, UiScale::P75, "the smallest step holds");
    assert!(h.state().state.pending.is_empty(), "the scale is a view setting, never a command");
}

#[test]
fn the_appearance_ui_scale_pick_zooms_and_reset_restores_it() {
    let dir = temp_dir("pick");
    let file = dir.join(view::FILE_NAME);
    let mut h = shell_in(&dir);
    h.get_by_role_and_label(Role::Button, SETTINGS).click();
    // The window is centred: let its sizing pass settle before a click.
    h.run_steps(4);
    h.get_by_label(Section::Appearance.label()).click();
    h.run_steps(2);
    let value = h.get_by_role_and_label(Role::ComboBox, settings::UI_SCALE).accesskit_node().value();
    assert_eq!(value.as_deref(), Some("100 %"));
    h.get_by_role_and_label(Role::ComboBox, settings::UI_SCALE).click();
    h.run();
    h.get_by_label("150 %").click();
    h.run_steps(3);
    assert_eq!(h.state().state.ui_scale, UiScale::P150);
    assert!((zoom(&h) - 1.5).abs() < 1e-6, "egui draws at 150 %");
    assert_eq!(view::load(&file).0.ui_scale, UiScale::P150, "kept at once");
    h.run_steps(4);
    h.get_by_label(settings::RESET).click();
    h.run_steps(3);
    assert_eq!(h.state().state.ui_scale, UiScale::P100, "the reset puts 100 % back");
    assert_eq!(view::load(&file).0.ui_scale, UiScale::P100, "the reset is kept");
}
