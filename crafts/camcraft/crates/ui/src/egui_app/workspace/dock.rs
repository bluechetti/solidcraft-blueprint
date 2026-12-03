//! The dock's layout law, behind the workspace seam (#5228): the default
//! three-pane split, the permanence law and the View door's asks (open,
//! close, toggle, reset). Moved unchanged from `layout/mod.rs`; only the
//! seam calls it. Layout is view state - immediate-mode, never a command,
//! never written to the project file.
//! Provenance: our own code, specced from the egui_dock 0.21 docs and
//! vendored sources; no HSMWorks material involved.

use egui_dock::{DockState, Node, NodePath, Split, SurfaceIndex};

use crate::state::{LayoutRequest, Panel, PanelsOpen};

use super::fold;
use crate::egui_app::shell::Tab;

/// The browser's share of the window, left (shell.rs's DockLayout ratio).
/// #5228: 0.172, not 0.17: the card gap takes half of its 6 pt from the
/// browser, and the share gives those points back at 1280 pt.
pub(super) const BROWSER_FRAC: f32 = 0.172;
/// The viewport's share of what the browser leaves; the properties pane
/// takes the rest at the right. #5228: 0.732, not 0.735, for the same
/// reason - the Properties pages keep their width.
const VIEWPORT_FRAC: f32 = 0.732;
/// The share the rest of the dock keeps when the properties pane is
/// reopened alone at the far right - 22% of the window for the pane,
/// the default layout's width for it.
pub(super) const REOPEN_PROPS_FRAC: f32 = 0.78;

/// The shell's default three-pane layout, as egui_dock splits: the browser
/// takes 17% at the left and the properties pane 22% at the right of what
/// remains. A fraction governs the TOP/LEFT child (SplitNode docs), and a
/// `Left` split puts the NEW node left, a `Right` split the OLD one - so
/// the first fraction is the browser's share, the second the viewport's.
pub(super) fn build_dock() -> DockState<Tab> {
    let mut dock = DockState::new(vec![Tab::Viewport]);
    let [vp, _browser] =
        dock.split(NodePath::MAIN_ROOT, Split::Left, BROWSER_FRAC, Node::leaf(Tab::Browser));
    dock.split(
        NodePath::new(SurfaceIndex::main(), vp),
        Split::Right,
        VIEWPORT_FRAC,
        Node::leaf(Tab::Properties),
    );
    dock
}

/// The permanence law: the viewport never closes and never floats; the
/// other panes may do both. One predicate, read by the seam's tab viewer
/// for `is_closeable` and `allowed_in_windows` alike.
pub(crate) fn closeable(tab: &Tab) -> bool {
    !matches!(tab, Tab::Viewport)
}

fn tab_of(p: Panel) -> Tab {
    match p {
        Panel::Browser => Tab::Browser,
        Panel::Properties => Tab::Properties,
        Panel::Machines => Tab::Machines,
        Panel::AiChat => Tab::AiChat,
    }
}

/// Whether the dock holds `tab` anywhere - main surface or a float.
pub(super) fn is_open(dock: &DockState<Tab>, tab: &Tab) -> bool {
    dock.find_tab(tab).is_some()
}

/// Whether `tab` draws this frame (#667): in the dock, the active tab
/// of its leaf, and that leaf not collapsed. A tab behind another in its
/// leaf, or closed, does not.
pub(super) fn is_shown(dock: &DockState<Tab>, tab: &Tab) -> bool {
    dock.find_tab(tab)
        .is_some_and(|p| dock.leaf(p.node_path()).is_ok_and(|l| l.active == p.tab && !l.collapsed))
}

/// The closable panels' presence, for the View door's checkmarks.
pub(super) fn panels_open(dock: &DockState<Tab>) -> PanelsOpen {
    PanelsOpen {
        browser: is_open(dock, &Tab::Browser),
        properties: is_open(dock, &Tab::Properties),
        machines: is_open(dock, &Tab::Machines),
        ai_chat: is_open(dock, &Tab::AiChat),
    }
}

/// Reopen a closed panel at its default side of the whole main dock.
/// A main surface with no usable root (egui_dock's `split` asserts on
/// one) takes the panel as its first leaf instead - placed, not lost.
fn reopen(dock: &mut DockState<Tab>, tab: Tab) {
    if is_open(dock, &tab) {
        return;
    }
    let rooted = dock
        .main_surface()
        .root_node()
        .is_some_and(|n| n.is_leaf() || n.is_parent());
    if !rooted {
        dock.push_to_first_leaf(tab);
        return;
    }
    // #287: the Machines pane opens as a tab beside the properties pane
    // when that is open (same side, same width - one more context pane),
    // else alone at the right like the properties pane would.
    if matches!(tab, Tab::Machines | Tab::AiChat | Tab::DebugInfo)
        && let Some(props) = dock.find_tab(&Tab::Properties)
        && let Ok(leaf) = dock.leaf_mut(props.node_path())
    {
        leaf.append_tab(tab);
        return;
    }
    let (side, frac) = match tab {
        Tab::Browser => (Split::Left, BROWSER_FRAC),
        _ => (Split::Right, REOPEN_PROPS_FRAC),
    };
    dock.split(NodePath::MAIN_ROOT, side, frac, Node::leaf(tab));
}

fn show(dock: &mut DockState<Tab>, tab: Tab) {
    reopen(dock, tab.clone());
    if let Some(path) = dock.find_tab(&tab)
        && let Ok(leaf) = dock.leaf_mut(path.node_path())
    {
        leaf.active = path.tab;
        leaf.collapsed = false;
        // #4483: the parents' fold counts follow the flag; the fold law
        // puts a side pane's open share back on the next frame.
        if path.surface == SurfaceIndex::main() {
            fold::fix_counts(dock.main_surface_mut(), path.node);
        }
    }
}

/// Take `tab` out of the dock, as its own X does. The viewport refuses.
pub(super) fn close(dock: &mut DockState<Tab>, tab: &Tab) {
    if !closeable(tab) {
        return;
    }
    if let Some(path) = dock.find_tab(tab) {
        dock.remove_tab(path);
    }
}

/// Carry out one View-door ask on the dock.
pub(super) fn apply(dock: &mut DockState<Tab>, req: LayoutRequest) {
    match req {
        LayoutRequest::Show(p) => show(dock, tab_of(p)),
        LayoutRequest::ToggleDebugInfo if is_open(dock, &Tab::DebugInfo) => close(dock, &Tab::DebugInfo),
        LayoutRequest::ToggleDebugInfo => show(dock, Tab::DebugInfo),
        LayoutRequest::Toggle(p) if is_open(dock, &tab_of(p)) => close(dock, &tab_of(p)),
        LayoutRequest::Toggle(p) => show(dock, tab_of(p)),
        LayoutRequest::Reset => *dock = build_dock(),
    }
}
