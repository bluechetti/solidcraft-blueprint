//! The workspace layout seam (#5228, UI revD slice 3). The shell, the
//! View door and the tests call only this module to open, close, fold,
//! reset, measure, save, load and draw the panes. The seam's types are our
//! own (`Workspace`, `Tab`, `PaneBody`, `PaneRect`, egui's `Rect`); no
//! file outside it names the dock engine. Today the engine is egui_dock;
//! the later move to another engine (#5229) is one new implementation
//! here plus a `load` that converts the old saved setups.
//! Layout is view state - immediate-mode, never a command, never written
//! to the project file (the dock law, `dock.rs`).
//! Provenance: our own code, specced from our design note on the panel
//! layout check (2026-12-02, section 6) and the egui_dock 0.22 docs; no
//! HSMWorks material involved.

mod cards;
mod dock;
mod fold;
mod fold_state;
mod setups;
#[cfg(test)]
mod test_hooks;
#[cfg(test)]
pub(crate) use test_hooks::{PaneSnapshot, Side};

#[cfg(test)]
pub(crate) use cards::CARD_GAP;
#[cfg(test)]
pub(crate) use dock::closeable;

use egui::Rect;
use egui_dock::DockState;

use crate::state::{LayoutRequest, PanelsOpen, State};

use super::shell::Tab;
use super::theme::Tokens;

/// The shell's pane bodies, as the seam asks for them: one call for each
/// pane that draws this frame, inside that pane's card.
pub(crate) trait PaneBody {
    fn draw(&mut self, ui: &mut egui::Ui, tab: &Tab);
    /// A host's card header for `tab`: its count ("2 setups"), empty for none.
    fn host_count(&self, _tab: &Tab) -> String {
        String::new()
    }
    /// A host's card header for `tab`: its "..." menu, when it has one (`None`: no menu).
    fn host_menu(&mut self, _ui: Option<&mut egui::Ui>, _tab: &Tab) -> bool {
        false
    }
}

/// One pane of the main area as the last frame laid it out: its active
/// tab, its whole card (tab bar and body), its body, and whether it is
/// folded. The engine-free view of the layout for a check or a later
/// overlay (#5230, #5231).
#[derive(Clone, Debug)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) struct PaneRect {
    pub(crate) tab: Tab,
    pub(crate) card: Rect,
    pub(crate) body: Rect,
    pub(crate) folded: bool,
}

/// The panes of the window: where each is, which is open, which is folded.
#[derive(Clone)]
pub(crate) struct Workspace {
    dock: DockState<Tab>,
}

impl Workspace {
    /// The default three panes: Browser | Viewport | Properties.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn default_layout() -> Self {
        Self { dock: dock::build_dock() }
    }

    /// The layout the window starts with (#2339): the last setup the user
    /// saved or loaded, when auto-load is on and it reads back; otherwise
    /// the default, with the refusal on the status line.
    pub(crate) fn start(state: &mut State) -> Self {
        Self { dock: setups::start_dock(state) }
    }

    /// Whether `tab` is in the workspace - docked or floating.
    pub(crate) fn is_open(&self, tab: &Tab) -> bool {
        dock::is_open(&self.dock, tab)
    }

    /// Whether `tab` draws this frame (#667): open, the active tab of its
    /// pane, and that pane not folded.
    pub(crate) fn is_shown(&self, tab: &Tab) -> bool {
        dock::is_shown(&self.dock, tab)
    }

    /// The closable panels' presence, for the View door's checkmarks.
    pub(crate) fn panels_open(&self) -> PanelsOpen {
        dock::panels_open(&self.dock)
    }

    /// Carry out one View-door ask: show, toggle or reset.
    pub(crate) fn apply(&mut self, req: LayoutRequest) {
        dock::apply(&mut self.dock, req);
    }

    /// Take `tab` out, as its own X does. The viewport refuses.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn close(&mut self, tab: &Tab) {
        dock::close(&mut self.dock, tab);
    }

    /// The shell's per-frame step: land any pending ask, then mirror the
    /// panes into `state.panels_open`. Called before the ribbon draws (so
    /// its checkmarks are current) and after (so a click lands before the
    /// panes lay out this same frame).
    pub(crate) fn settle(&mut self, state: &mut State) {
        if let Some(req) = state.layout_request.take() {
            // #4483: the default layout folds nothing, so no stored share
            // may outlive it.
            if req == LayoutRequest::Reset {
                state.pane_folds.clear();
            }
            self.apply(req);
        }
        // #2339: the Panel setups window files one ask; the layout is
        // read or swapped here, where the shell keeps it.
        if let Some(ask) = state.panel_setup_ask.take() {
            setups::apply_ask(state, &mut self.dock, ask);
        }
        state.panels_open = self.panels_open();
        // #2262: the tab's own X closes the panel too, so the flag follows.
        state.debug_info_open = self.is_open(&Tab::DebugInfo);
    }

    /// Fold the pane that holds `tab` to its title, the way its arrow
    /// does. The viewport refuses. Returns whether the pane is folded now.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn fold(&mut self, tab: &Tab) -> bool {
        fold::fold(&mut self.dock, tab)
    }

    /// Unfold the pane that holds `tab` and give it its open width back.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn unfold(&mut self, folds: &mut Vec<(Tab, f32, f32)>, tab: &Tab) {
        fold::unfold(&mut self.dock, folds, tab);
    }

    /// Whether the pane that holds `tab` is folded.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn is_folded(&self, tab: &Tab) -> bool {
        fold::is_folded(&self.dock, tab)
    }

    /// The fold law (#4483), once a frame before the panes lay out.
    /// Returns whether the shell must ask for one more frame.
    pub(crate) fn hold_folds(&mut self, folds: &mut Vec<(Tab, f32, f32)>) -> bool {
        fold::settle(&mut self.dock, folds)
    }

    /// The whole arrangement as one JSON value for a saved setup (#2339),
    /// with the fold state and each folded pane's open width (#4483).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn save(&self, folds: &[(Tab, f32, f32)]) -> Result<serde_json::Value, String> {
        setups::encode_folded(&self.dock, folds)
    }

    /// Read a saved arrangement back. A shape this build does not know, or
    /// one that breaks the permanence law, is refused by name.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn load(value: &serde_json::Value) -> Result<Self, String> {
        setups::decode(value).map(|dock| Self { dock })
    }

    /// The panes of the main area as the last frame laid them out.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn rects(&self) -> Vec<PaneRect> {
        self.dock
            .main_surface()
            .iter()
            .filter_map(|n| n.get_leaf())
            .filter_map(|l| {
                Some(PaneRect {
                    tab: l.tabs.get(l.active.0)?.clone(),
                    card: l.rect,
                    body: l.viewport,
                    folded: l.collapsed,
                })
            })
            .collect()
    }

    /// The card of the pane that holds `tab` (tab bar and body), if laid
    /// out. Docked or floating.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn rect_of(&self, tab: &Tab) -> Option<Rect> {
        let path = self.dock.find_tab(tab)?;
        self.dock.leaf(path.node_path()).ok().map(|l| l.rect)
    }

    /// The body of the pane that holds `tab` (under its tab bar).
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn body_of(&self, tab: &Tab) -> Option<Rect> {
        let path = self.dock.find_tab(tab)?;
        self.dock.leaf(path.node_path()).ok().map(|l| l.viewport)
    }

    /// Whether `a` and `b` are tabs of one pane.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn same_pane(&self, a: &Tab, b: &Tab) -> bool {
        match (self.dock.find_tab(a), self.dock.find_tab(b)) {
            (Some(x), Some(y)) => x.node_path() == y.node_path(),
            _ => false,
        }
    }

    /// Draw the panes as cards over the view (`cards`), each body through
    /// `body`.
    pub(crate) fn show<B: PaneBody + ?Sized>(&mut self, ui: &mut egui::Ui, pal: &Tokens, body: &mut B) {
        cards::show(ui, &mut self.dock, pal, body);
    }

    /// Draw the workspace as a host app draws its own (BluePrint Edition): the viewport fills
    /// `ui`, and the other open panes float over it as the host's panel cards, the browser on
    /// the left and the rest on the right. No dock tabs, no dock seams.
    pub(crate) fn show_host<B: PaneBody + ?Sized>(&mut self, ui: &mut egui::Ui, body: &mut B) {
        cards::show_host(ui, &self.dock, body);
    }

    /// Draw the title chip of each folded side pane, after the panes drew.
    /// A click on a chip unfolds that pane.
    pub(crate) fn chips(&mut self, ui: &mut egui::Ui, state: &mut State, pal: &Tokens) {
        let tab_bar = cards::tab_bar_height(ui, pal);
        fold::chips(ui, &mut self.dock, state, pal, tab_bar);
    }
}
