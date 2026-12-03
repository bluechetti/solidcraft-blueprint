//! Test-only hooks of the workspace seam (#5228): the arrangements that the
//! layout, fold and panel-setup tests build by hand (a tab beside another,
//! a split, a float), and a snapshot of the arrangement to compare. The
//! tests call these, so no test names the dock engine either.
//! Provenance: our own code, specced from the egui_dock 0.22 docs; no
//! HSMWorks material involved.

use egui::Rect;
use egui_dock::{Node, NodePath, Split, Surface, SurfaceIndex};

use super::{fold, Workspace};
use crate::egui_app::shell::Tab;

/// Where a split puts the new pane, relative to what it splits.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Side {
    Below,
}

impl Side {
    fn split(self) -> Split {
        match self {
            Side::Below => Split::Below,
        }
    }
}

/// One tab of the arrangement as the user sees it: its title, its surface
/// (0 is the main area, each float has its own), its pane's card, whether
/// it is the active tab of its pane, and whether that pane is folded.
#[derive(Debug)]
pub(crate) struct PaneSnapshot {
    pub(crate) tab: &'static str,
    pub(crate) surface: usize,
    pub(crate) rect: Rect,
    pub(crate) active: bool,
    pub(crate) folded: bool,
}

impl Workspace {
    /// Each tab of each surface, sorted by title.
    pub(crate) fn arrangement(&self) -> Vec<PaneSnapshot> {
        let mut out: Vec<PaneSnapshot> = self
            .dock
            .iter_all_tabs()
            .filter_map(|(path, tab)| {
                self.dock.leaf(path.node_path()).ok().map(|leaf| PaneSnapshot {
                    tab: tab.title(),
                    surface: path.surface.0,
                    rect: leaf.rect,
                    active: leaf.active == path.tab,
                    folded: leaf.collapsed,
                })
            })
            .collect();
        out.sort_by_key(|l| l.tab);
        out
    }

    /// The rect of each floating window, in surface order.
    pub(crate) fn floats(&self) -> Vec<Rect> {
        self.dock
            .iter_surfaces()
            .filter_map(|s| match s {
                Surface::Window(_, state) => Some(state.rect()),
                _ => None,
            })
            .collect()
    }

    /// Add `tab` to the pane that holds `anchor`, as its active tab.
    pub(crate) fn add_tab_beside(&mut self, anchor: &Tab, tab: Tab) {
        if let Some(path) = self.dock.find_tab(anchor)
            && let Ok(leaf) = self.dock.leaf_mut(path.node_path())
        {
            leaf.append_tab(tab);
        }
    }

    /// Make `tab` the active tab of its pane.
    pub(crate) fn activate(&mut self, tab: &Tab) {
        if let Some(path) = self.dock.find_tab(tab)
            && let Ok(leaf) = self.dock.leaf_mut(path.node_path())
        {
            leaf.active = path.tab;
        }
    }

    /// Split the whole main area: `tab` takes the `side`, and the rest
    /// keeps the share `frac`.
    pub(crate) fn split_main(&mut self, side: Side, frac: f32, tab: Tab) {
        self.dock.split(NodePath::MAIN_ROOT, side.split(), frac, Node::leaf(tab));
    }

    /// Split the main-area pane that holds `anchor`: `tab` takes the
    /// `side`, and the anchor keeps the share `frac`.
    pub(crate) fn split_pane(&mut self, anchor: &Tab, side: Side, frac: f32, tab: Tab) {
        if let Some(path) = self.dock.find_tab(anchor) {
            self.dock.split(
                NodePath::new(SurfaceIndex::main(), path.node),
                side.split(),
                frac,
                Node::leaf(tab),
            );
        }
    }

    /// Open `tab` in a floating window of its own, at `rect` when given.
    pub(crate) fn float(&mut self, tab: Tab, rect: Option<Rect>) {
        let surface = self.dock.add_window(vec![tab]);
        if let Some(r) = rect
            && let Some(w) = self.dock.get_window_state_mut(surface)
        {
            w.set_position(r.min);
            w.set_size(r.size());
        }
    }

    /// Move the open `tab` out to a floating window at `rect`, without the
    /// permanence law: a test builds an arrangement that `load` must refuse.
    pub(crate) fn detach(&mut self, tab: &Tab, rect: Rect) {
        if let Some(path) = self.dock.find_tab(tab) {
            self.dock.detach_tab(path, rect);
        }
    }

    /// A saved setup as an older build wrote it: without the fold mark.
    pub(crate) fn strip_fold_mark(json: &mut serde_json::Value) {
        if let Some(map) = json.as_object_mut() {
            map.remove(fold::FOLD_MARK);
        }
    }
}
