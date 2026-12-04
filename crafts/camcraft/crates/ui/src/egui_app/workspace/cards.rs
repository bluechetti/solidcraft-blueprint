//! The workspace frame (#5228, UI revD slice 3): the panes draw as cards
//! with rounded corners, a thin edge and a soft shadow, a small gap apart
//! and a small gap from the window edge. The ground between them is the
//! viewport's own colour, so the cards read as raised over the view.
//! The cards behave like docked panes (the UI owners' decision on #5228):
//! open, close, fold, resize and the saved setups are the dock's, as
//! before. Only the look changes here: the dock's style and one shadow
//! layer under the side cards.
//! Provenance: our own code, specced from the egui_dock 0.22 `Style` docs
//! and epaint's `Shadow`; no HSMWorks material involved.

use egui::{Color32, CornerRadius, Rect, Stroke};
use egui_dock::{DockArea, DockState, Style as DockStyle, TabViewer};

use super::{dock, PaneBody};
use crate::egui_app::shell::Tab;
use crate::egui_app::theme::Tokens;

/// The gap between two cards. The gap to the window edge, the ribbon and
/// the status strip is the central panel's own margin (8 pt), so the cards
/// take no height and no outer width from the panes.
pub(crate) const CARD_GAP: f32 = 6.0;
/// The shadow under a side card: its blur width and how far it drops.
const SHADOW_BLUR: u8 = 10;
const SHADOW_DROP: i8 = 2;

/// The dock's style for the card frame: the egui style's dock look, with
/// the cards' gap, corners and edge. The separators keep their hover and
/// drag colours (a resize stays visible); at rest they are the ground.
pub(super) fn card_style(base: &egui::Style, pal: &Tokens) -> DockStyle {
    let mut s = DockStyle::from_egui(base);
    let r = pal.radius_window;
    s.dock_area_padding = None;
    s.main_surface_border_stroke = Stroke::NONE;
    s.main_surface_border_rounding = CornerRadius::ZERO;
    s.separator.width = CARD_GAP;
    s.separator.color_idle = Color32::TRANSPARENT;
    s.tab_bar.corner_radius = CornerRadius { nw: r, ne: r, sw: 0, se: 0 };
    s.tab.tab_body.corner_radius = CornerRadius { nw: 0, ne: 0, sw: r, se: r };
    s.tab.tab_body.stroke = Stroke::new(1.0, pal.border);
    s
}

/// How much of the handle shade a card shadow keeps: the shade is made
/// for a sharp edge under a handle, a card's blur wants less of it.
const SHADOW_SHARE: f32 = 0.35;

/// The shadow under one card. The colour is the theme's handle shade,
/// the one shadow ink that each theme table already holds.
fn shadow(pal: &Tokens) -> egui::epaint::Shadow {
    egui::epaint::Shadow {
        offset: [0, SHADOW_DROP],
        blur: SHADOW_BLUR,
        spread: 0,
        color: pal.handle_shade.gamma_multiply(SHADOW_SHARE),
    }
}

/// The card rect of each side pane of the main area (each leaf that does
/// not hold the viewport), for the shadow layer.
fn side_cards(dock: &DockState<Tab>) -> Vec<Rect> {
    dock.main_surface()
        .iter()
        .filter_map(|n| n.get_leaf())
        .filter(|l| !l.tabs.iter().any(|t| matches!(t, Tab::Viewport)))
        .map(|l| l.rect)
        .filter(|r| r.is_finite() && r.is_positive())
        .collect()
}

/// The dock's tab viewer over our own `PaneBody`: the seam's one bridge
/// from the engine's trait to the shell's pane bodies.
struct Viewer<'a, B: PaneBody + ?Sized> {
    body: &'a mut B,
}

impl<B: PaneBody + ?Sized> TabViewer for Viewer<'_, B> {
    type Tab = Tab;

    fn id(&mut self, tab: &mut Self::Tab) -> egui::Id {
        // Title-derived: stable across frames, collision-free while the
        // dock holds one tab per title.
        egui::Id::unique(tab.title())
    }

    fn title(&mut self, tab: &mut Self::Tab) -> egui::WidgetText {
        tab.title().into()
    }

    /// The viewport is permanent: no X, no middle-click close, no
    /// context-menu close. The View door reopens the other panes.
    fn is_closeable(&self, tab: &Self::Tab) -> bool {
        dock::closeable(tab)
    }

    /// The viewport never floats: it stays in the main area, so the main
    /// surface always has a root to reopen panels against.
    fn allowed_in_windows(&self, tab: &mut Self::Tab) -> bool {
        dock::closeable(tab)
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Self::Tab) {
        self.body.draw(ui, tab);
    }
}

/// Draw the whole workspace into `ui`: the ground, the shadow layer, then
/// the dock with the card style. The shadows use this frame's card rects:
/// their slot is taken before the dock draws and filled after it, so they
/// sit under the cards and never lag a resize.
pub(super) fn show<B: PaneBody + ?Sized>(ui: &mut egui::Ui, dock: &mut DockState<Tab>, pal: &Tokens, body: &mut B) {
    let style = card_style(ui.style().as_ref(), pal);
    // The ground fills the whole central panel, its margin included.
    ui.painter().rect_filled(ui.clip_rect(), CornerRadius::ZERO, pal.viewport);
    let slot = ui.painter().add(egui::Shape::Noop);
    DockArea::new(&mut *dock)
        .style(style)
        // No per-area close-all: it is the X that took whole panes away
        // by accident. Tabs keep their own X where closable.
        .show_leaf_close_all_buttons(false)
        .show_inside(ui, &mut Viewer { body });
    let sh = shadow(pal);
    let r = CornerRadius::same(pal.radius_window);
    let shapes: Vec<egui::Shape> = side_cards(dock)
        .into_iter()
        .map(|rect| egui::Shape::Rect(sh.as_shape(rect, r)))
        .collect();
    ui.painter().set(slot, egui::Shape::Vec(shapes));
}

/// The host's look ([`super::Workspace::show_host`]): the viewport under everything, the
/// browser card on the left, the other open panes' cards stacked on the right.
pub(super) fn show_host<B: PaneBody + ?Sized>(ui: &mut egui::Ui, dock: &DockState<Tab>, body: &mut B) {
    use crate::egui_app::host_look::{self, Part};
    let full = ui.max_rect();
    let open: Vec<Tab> = [Tab::Browser, Tab::Properties, Tab::Machines, Tab::AiChat, Tab::DebugInfo]
        .into_iter()
        .filter(|t| dock::is_open(dock, t))
        .collect();
    let left = open.contains(&Tab::Browser).then(|| {
        Rect::from_min_size(full.min + egui::vec2(host_look::EDGE, host_look::EDGE), egui::vec2(host_look::BROWSER_W, full.height() - 2.0 * host_look::EDGE))
    });
    let right_tabs: Vec<Tab> = open.iter().filter(|t| **t != Tab::Browser).cloned().collect();
    let right = (!right_tabs.is_empty()).then(|| {
        Rect::from_min_size(
            egui::pos2(full.right() - host_look::EDGE - host_look::PROPERTIES_W, full.top() + host_look::EDGE),
            egui::vec2(host_look::PROPERTIES_W, full.height() - 2.0 * host_look::EDGE),
        )
    });
    let clear = Rect::from_min_max(
        egui::pos2(left.map_or(full.left(), |r| r.right()), full.top()),
        egui::pos2(right.map_or(full.right(), |r| r.left()), full.bottom()),
    );
    host_look::set_clear(Some(clear));
    // The viewport first: the cards draw over it and take the pointer where they are.
    let mut view = ui.new_child(egui::UiBuilder::new().id_salt("cam_host_viewport").max_rect(full));
    body.draw(&mut view, &Tab::Viewport);
    let card = |ui: &mut egui::Ui, max: Rect, tab: &Tab, body: &mut B| -> Rect {
        let count = body.host_count(tab);
        let menu = body.host_menu(None, tab);
        let id = tab.title().to_lowercase();
        host_look::card(ui, max, &id, tab.title(), &count, menu, &mut |ui, part| match part {
            Part::Menu => {
                body.host_menu(Some(ui), tab);
            }
            Part::Body => body.draw(ui, tab),
        })
    };
    let mut rects = Vec::new();
    if let Some(max) = left {
        rects.push(card(ui, max, &Tab::Browser, body));
    }
    if let Some(mut max) = right {
        for tab in &right_tabs {
            let used = card(ui, max, tab, body);
            rects.push(used);
            max.min.y = used.bottom() + CARD_GAP;
            if max.height() < 80.0 {
                break;
            }
        }
    }
    host_look::set_cards(rects);
}

/// The tab bar height of the card style, for the fold chips.
pub(super) fn tab_bar_height(ui: &egui::Ui, pal: &Tokens) -> f32 {
    card_style(ui.style().as_ref(), pal).tab_bar.height
}

#[cfg(test)]
mod tests {
    use super::*;

    /// #5228: the card look, as the dock's style holds it.
    #[test]
    fn the_card_style_rounds_the_cards_and_opens_the_gaps() {
        let pal = Tokens::DARK;
        let s = card_style(&egui::Style::default(), &pal);
        assert_eq!(s.dock_area_padding, None, "the panel's margin is the gap at the edge");
        assert!((s.separator.width - CARD_GAP).abs() < f32::EPSILON, "a gap between the cards");
        assert_eq!(s.separator.color_idle, Color32::TRANSPARENT, "the ground shows in the gap");
        assert_eq!(s.main_surface_border_stroke, Stroke::NONE, "no frame round the whole area");
        let r = pal.radius_window;
        assert_eq!(s.tab_bar.corner_radius, CornerRadius { nw: r, ne: r, sw: 0, se: 0 });
        assert_eq!(s.tab.tab_body.corner_radius, CornerRadius { nw: 0, ne: 0, sw: r, se: r });
        let shade = shadow(&pal).color.a();
        assert!(shade > 0 && shade < pal.handle_shade.a(), "a soft shadow: alpha {shade}");
    }
}
