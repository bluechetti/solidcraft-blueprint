//! #5228 (UI revD slice 3): the shell's workspace frame. The panes draw
//! as cards a gap apart and a gap from the window edge, in the order
//! Browser | Viewport | Properties, at the plan's 1366 x 768 and at
//! 1280 x 720. And the seam holds: no UI source file outside
//! `egui_app/workspace/` names the dock engine.
//! Gate map: covers ui::egui_app::workspace (cards, the seam).
//! Provenance: our own tests over the egui_kittest harness; no HSMWorks
//! material involved.

use super::*;

/// The named layout check of the card frame at one window size.
fn assert_cards(w: f32, h_px: f32) {
    let mut h = Harness::builder()
        .with_size(Vec2::new(w, h_px))
        .build_ui_state(frame, ShellUi::seeded());
    h.run_steps(3);
    let gap = workspace::CARD_GAP;
    let mut cards = h.state().dock.rects();
    assert_eq!(cards.len(), 3, "{w}x{h_px}: three cards by default: {cards:?}");
    cards.sort_by(|a, b| a.card.left().total_cmp(&b.card.left()));
    let order: Vec<Tab> = cards.iter().map(|c| c.tab.clone()).collect();
    assert_eq!(order, [Tab::Browser, Tab::Viewport, Tab::Properties], "{w}x{h_px}: card order");
    let (first, last) = (&cards[0].card, &cards[2].card);
    assert!(first.left() >= gap - 0.5, "{w}x{h_px}: a gap at the left edge: {first:?}");
    assert!(last.right() <= w - gap + 0.5, "{w}x{h_px}: a gap at the right edge: {last:?}");
    for pair in cards.windows(2) {
        let (a, b) = (&pair[0].card, &pair[1].card);
        assert!(b.left() - a.right() >= gap - 1.0, "{w}x{h_px}: a gap between cards: {a:?} | {b:?}");
        assert!((a.top() - b.top()).abs() < 1.0, "{w}x{h_px}: the cards share a top: {a:?} | {b:?}");
    }
    for c in &cards {
        assert!(c.card.contains_rect(c.body), "{w}x{h_px}: {:?} body inside its card", c.tab);
        assert!(!c.folded, "{w}x{h_px}: the default folds nothing");
    }
    let props = &cards[2].body;
    assert!(props.width() > 200.0, "{w}x{h_px}: Properties keeps a usable width: {props:?}");
    assert!(cards[1].card.width() > props.width(), "{w}x{h_px}: the view is the widest card");
    // The cards are still docked panes: the dock's splitters stay.
    let splitters = h.query_all_by_role(egui::accesskit::Role::Splitter).count();
    assert!(splitters >= 2, "{w}x{h_px}: the cards resize at their gaps ({splitters} splitters)");
}

#[test]
fn layout_shell_cards() {
    assert_cards(1366.0, 768.0);
    assert_cards(1280.0, 720.0);
}

/// The seam (#5228 done-means): only `egui_app/workspace/` names the dock
/// engine in code. A comment may name it; a `use` or a path may not.
#[test]
fn only_the_workspace_seam_names_the_dock_engine() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let seam = src.join("egui_app").join("workspace");
    let mut stack = vec![src];
    let mut hits = Vec::new();
    let mut read = 0_usize;
    // Spelled in two parts, so this file does not find itself.
    let engine = concat!("egui", "_dock");
    while let Some(dir) = stack.pop() {
        let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{dir:?}: {e}"));
        for entry in entries {
            let path = entry.unwrap_or_else(|e| panic!("{dir:?}: {e}")).path();
            if path.is_dir() {
                if path != seam {
                    stack.push(path);
                }
                continue;
            }
            if path.extension().is_none_or(|x| x != "rs") {
                continue;
            }
            read += 1;
            let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path:?}: {e}"));
            for (n, line) in text.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                if code.contains(engine) {
                    hits.push(format!("{}:{}: {}", path.display(), n + 1, line.trim()));
                }
            }
        }
    }
    assert!(read > 100, "the walk read the UI sources ({read} files)");
    assert!(hits.is_empty(), "the dock engine outside the workspace seam:\n{}", hits.join("\n"));
}
