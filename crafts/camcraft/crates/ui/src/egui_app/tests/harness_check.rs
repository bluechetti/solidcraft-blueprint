//! The harness's own unnamed-widget check (egui_app/test_harness.rs):
//! it skips only the dock's resize handles. An unnamed button, and an
//! unnamed splitter that the dock did not draw, still fail it.
//! Provenance: our own accessibility law over the AccessKit tree.

use super::*;
use crate::egui_app::test_harness::{is_dock_splitter, unnamed_widgets};
use egui::accesskit::Role;
use egui_kittest::kittest::NodeT;

/// An unnamed widget of our own, beside the dock's splitters.
fn unnamed_button(ui: &mut egui::Ui) {
    ui.add(egui::Button::new(""));
}

#[test]
#[should_panic(expected = "1 widget(s) lack accessible name")]
fn an_unnamed_button_fails_the_harness_check() {
    let mut h = Harness::builder().build_ui(unnamed_button);
    h.run();
}

#[test]
fn the_harness_check_lists_an_unnamed_button_and_an_unnamed_splitter() {
    let h = Harness::builder().with_accessibility_check(false).build_ui(|ui| {
        unnamed_button(ui);
        // A splitter that is not the dock's: no fraction range, no actions.
        let r = ui.allocate_response(egui::vec2(4.0, 40.0), egui::Sense::click_and_drag());
        r.widget_info(|| egui::WidgetInfo::new(Role::Splitter));
    });
    let found = unnamed_widgets(&h);
    assert_eq!(found.len(), 2, "the button and the splitter: {found:?}");
    assert!(found.iter().any(|l| l.starts_with("Button")), "{found:?}");
    assert!(found.iter().any(|l| l.starts_with("Splitter")), "{found:?}");
}

#[test]
fn the_shell_dock_splitters_are_the_only_skipped_widgets() {
    let h = shell_harness();
    let skipped: Vec<_> = h
        .root()
        .children_recursive()
        .map(|n| n.accesskit_node())
        .filter(|n| n.label().is_none_or(|l| l.trim().is_empty()) && is_dock_splitter(n))
        .collect();
    assert!(!skipped.is_empty(), "the seeded shell has dock splitters");
    assert!(unnamed_widgets(&h).is_empty(), "{:?}", unnamed_widgets(&h));
}
