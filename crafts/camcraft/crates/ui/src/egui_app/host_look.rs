//! BluePrint Edition: CamCraft drawn the way SolidCraft draws its own workspaces, while a host
//! draws the chrome (`shell::set_host_chrome`). The viewport fills the window; the browser and
//! the properties float over it as SolidCraft's panel cards (its frame, its header: the grip,
//! the title, a count, a "..." menu and the fold chevron); the view is turned with SolidCraft's
//! view compass at the top right and SolidCraft's navigation bar at the bottom, in place of
//! CamCraft's view cube and its control strip. Only the look and the placement change: every
//! click still lands in CamCraft's own actions.
//! Provenance: our own code over the SolidCraft UI kit (`solidcraft_ui_kit`: `panel_host_frame`,
//! `panel_grip`, `disclosure`, `view_compass`, `nav_bar`), as FieldCraft uses it.

use std::cell::Cell;

use egui::{Rect, Ui, pos2, vec2};
use solidcraft_ui_kit as kit;

use crate::state::{DisplayMode, DragMode, State};

/// The browser card's width, as SolidCraft's browser starts.
pub(crate) const BROWSER_W: f32 = 264.0;
/// The properties card's width: CamCraft's pages want more room than a SolidCraft dialog.
pub(crate) const PROPERTIES_W: f32 = 340.0;
/// The gap from the view's edge to a card.
pub(crate) const EDGE: f32 = 8.0;

thread_local! {
    /// The part of the view clear of the cards this frame: the navigation bar keeps to it.
    static CLEAR: Cell<Option<Rect>> = const { Cell::new(None) };
}

thread_local! {
    /// Where the cards were last frame: the view takes no pointer there.
    static CARDS: std::cell::RefCell<Vec<Rect>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Keep the cards' rects for the next frame's view.
pub(crate) fn set_cards(rects: Vec<Rect>) {
    CARDS.with(|c| *c.borrow_mut() = rects);
}

/// The point is over a card (as last frame laid them out).
pub(crate) fn over_card(p: egui::Pos2) -> bool {
    CARDS.with(|c| c.borrow().iter().any(|r| r.contains(p)))
}

/// Say which part of the view the cards leave clear (the cards' layout, before the view draws).
pub(crate) fn set_clear(rect: Option<Rect>) {
    CLEAR.with(|c| c.set(rect));
}

/// SolidCraft's panel header: the grip, the title, a count, a "..." menu (`menu`, when there is
/// one) and the fold chevron, which folds the card to its header. The fold state is view state
/// (egui's memory under `id`). Returns whether the card is folded.
pub(crate) fn header(ui: &mut Ui, id: &str, title: &str, count: &str, mut menu: Option<&mut dyn FnMut(&mut Ui)>) -> bool {
    let t = solidcraft_theme::Tokens::get();
    let key = egui::Id::unique(("cam_host_card", id));
    let mut folded = ui.data(|d| d.get_temp::<bool>(key)).unwrap_or(false);
    let (band, _) = ui.allocate_exact_size(vec2(ui.available_width(), t.form_header_height), egui::Sense::hover());
    let mut right = band.right() - t.space_6;
    let chevron = Rect::from_min_max(pos2(right - t.form_section_icon_size - t.space_6, band.top()), pos2(right, band.bottom()));
    right = chevron.left();
    let mut menu_rect = None;
    if menu.is_some() {
        let r = Rect::from_center_size(pos2(right - t.space_12, band.center().y), vec2(t.space_24, t.space_24));
        right = r.left() - t.space_4;
        menu_rect = Some(r);
    }
    // The fold takes the band but the grip and the menu button.
    let fold = Rect::from_min_max(pos2(band.left() + t.space_16, band.top()), pos2(menu_rect.map_or(band.right(), |r| r.left()), band.bottom()));
    let response = ui.interact(fold, key.with("fold"), egui::Sense::click());
    if response.hovered() {
        kit::panel_header_hover(ui.painter(), fold);
    }
    kit::disclosure(ui.painter(), pos2(chevron.center().x, band.center().y), !folded, t.text_dim);
    solidcraft_ui_registry::publish_target(&format!("cam:card:{id}"), fold);
    if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        folded = !folded;
        ui.data_mut(|d| d.insert_temp(key, folded));
    }
    if let (Some(r), Some(menu)) = (menu_rect, menu.as_mut()) {
        let button = kit::quiet_icon_button_at(ui, r, "dots", "More");
        solidcraft_ui_registry::publish_target(&format!("cam:card:{id}:more"), r);
        egui::Popup::menu(&button).show(|ui| {
            ui.set_min_width(t.space_24 * 8.0);
            menu(ui);
        });
    }
    if !count.is_empty() {
        let galley = ui.painter().layout_no_wrap(count.to_owned(), egui::FontId::proportional(t.font_body), t.text_dim);
        let width = galley.size().x;
        ui.painter().galley(pos2(right - width, band.center().y - galley.size().y / 2.0), galley, t.text_dim);
        right -= width + t.space_6;
    }
    // The grip, as SolidCraft's panel headers have it (the cards stay where they are).
    let grip = Rect::from_min_size(pos2(band.left() + t.space_6, band.center().y - (t.space_16 + t.space_2) / 2.0), vec2(t.space_10, t.space_16 + t.space_2));
    for row in 0..3 {
        for col in 0..2 {
            ui.painter().circle_filled(grip.left_top() + vec2(2.5 + col as f32 * 5.0, 4.0 + row as f32 * 5.0), 1.1, t.text_dim);
        }
    }
    let title_rect = Rect::from_min_max(pos2(grip.right() + t.space_6, band.top()), pos2(right.max(grip.right() + t.space_6), band.bottom()));
    kit::paint_text(ui, title_rect, title, kit::type_face::semibold(t.font_heading), t.text, false);
    folded
}

/// What a card's content draws: its header's "..." menu, or its body.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    Menu,
    Body,
}

/// One card in `max` (its width, and the most height it may take): SolidCraft's panel frame,
/// the header, then the body in a scroll area under it, unless the card is folded. `content`
/// draws the header's menu (when `menu`) and the body. Returns the card's rect.
pub(crate) fn card(ui: &mut Ui, max: Rect, id: &str, title: &str, count: &str, menu: bool, content: &mut dyn FnMut(&mut Ui, Part)) -> Rect {
    let t = solidcraft_theme::Tokens::get();
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt(("cam_host_card", id)).max_rect(max).layout(egui::Layout::top_down(egui::Align::Min)));
    let frame = kit::panel_host_frame(ui.ctx(), true);
    let shown = frame.show(&mut child, |ui| {
        ui.set_width(max.width() - frame.total_margin().sum().x);
        let spacing = ui.spacing().item_spacing.y;
        ui.spacing_mut().item_spacing.y = 0.0;
        let folded = {
            let mut open_menu = |ui: &mut Ui| content(ui, Part::Menu);
            header(ui, id, title, count, if menu { Some(&mut open_menu) } else { None })
        };
        if !folded {
            let room = (max.height() - frame.total_margin().sum().y - t.form_header_height).max(0.0);
            egui::ScrollArea::vertical()
                .id_salt(("cam_host_card_scroll", id))
                .max_height(room)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = spacing;
                    content(ui, Part::Body);
                });
        }
    });
    let rect = shown.response.rect;
    solidcraft_ui_registry::publish_rect(&format!("cam:card:{id}"), rect);
    rect
}

/// Where the compass and the navigation bar sit in the view `pane`: the compass at the top
/// right, the bar at the bottom centre, kept to the part of the view the cards leave clear.
#[derive(Clone, Copy)]
pub(crate) struct Furniture {
    pub(crate) compass: Rect,
    pub(crate) bar: Rect,
}

/// The navigation bar's slots: (key, kind, name, tooltip), SolidCraft's default bar where
/// CamCraft has the slot, and CamCraft's toolpaths switch before the display menu.
const BAR: [(&str, kit::NavigationKind, &str, &str); 10] = [
    ("orbit", kit::NavigationKind::Tool, "Orbit", "Orbit: left drag turns the view"),
    ("pan", kit::NavigationKind::Tool, "Pan", "Pan: left drag moves the view (or right drag)"),
    ("zoom", kit::NavigationKind::Tool, "Zoom", "Zoom: left drag up and down (or the wheel)"),
    ("separator", kit::NavigationKind::Separator, "", ""),
    ("fit", kit::NavigationKind::Action, "Fit", "Fit the whole document (F)"),
    ("home", kit::NavigationKind::Action, "Home view", "Home view"),
    ("separator", kit::NavigationKind::Separator, "", ""),
    ("paths", kit::NavigationKind::Action, "Toolpaths", "Show every operation's toolpath, or only the selected one's"),
    ("visual_style", kit::NavigationKind::Action, "Visual style", "Visual style: wireframe or shaded with edges"),
    ("display", kit::NavigationKind::Menu, "Display", "Display: the display mode, Look at and graphics"),
];

fn slot_width(kind: kit::NavigationKind) -> f32 {
    let m = kit::NavigationMetrics::for_size(kit::NavigationSize::Regular);
    match kind {
        kit::NavigationKind::Separator => kit::NAV_SEPARATOR,
        kit::NavigationKind::Menu => m.icon + kit::NAV_MENU_LEFT + kit::NAV_MENU_RIGHT + kit::NAV_CHEVRON + kit::NAV_MENU_GAP,
        _ => m.button,
    }
}

impl Furniture {
    pub(crate) fn of(pane: Rect) -> Self {
        let clear = CLEAR.with(Cell::get).map_or(pane, |c| c.intersect(pane));
        let compass = Rect::from_center_size(pos2(clear.right() - 68.0, pane.top() + 68.0), vec2(116.0, 116.0));
        let m = kit::NavigationMetrics::for_size(kit::NavigationSize::Regular);
        let inner = BAR.iter().map(|s| slot_width(s.1)).sum::<f32>() + kit::NAV_GAP * (BAR.len() - 1) as f32;
        let width = inner + 2.0 * (kit::NAV_BORDER + kit::NAV_PADDING);
        let left = (clear.center().x - width / 2.0).min(clear.right() - kit::NAV_EDGE - width).max(clear.left() + kit::NAV_EDGE);
        let bar = Rect::from_min_size(pos2(left, pane.bottom() - m.height() - kit::NAV_BOTTOM), vec2(width, m.height()));
        Self { compass, bar }
    }

    pub(crate) fn contains(&self, p: egui::Pos2) -> bool {
        self.compass.contains(p) || self.bar.contains(p)
    }
}

/// Draw the compass and the navigation bar over the view `pane`, and act on their clicks.
pub(crate) fn draw(ui: &mut Ui, state: &mut State, pane: Rect, hover: Option<egui::Pos2>) {
    let f = Furniture::of(pane);
    // The compass: SolidCraft's, posed by CamCraft's camera.
    let ((rx, ry, rz), (ux, uy, uz), (fx, fy, fz)) = state.cam.view_basis();
    let compass = kit::view_compass::Compass {
        clip: pane,
        centre: f.compass.center(),
        axes: kit::view_compass::ViewAxes { right: [rx, ry, rz], up: [ux, uy, uz], back: [-fx, -fy, -fz] },
        hover: hover.filter(|p| f.compass.contains(*p)),
        orbiting: state.drag.is_some(),
        snap_hint: false,
        home_label: "Home view".into(),
        turn_around_label: None,
    };
    solidcraft_ui_registry::publish_rect("cam:axis_view", f.compass);
    match kit::view_compass::show(ui, &compass) {
        Some(kit::view_compass::ViewAction::Snap { direction, .. }) => crate::actions::orient_view(state, direction),
        Some(kit::view_compass::ViewAction::Home) => crate::actions::view_iso(state),
        Some(kit::view_compass::ViewAction::TurnAround) | None => {}
    }
    // The bar: SolidCraft's slots, CamCraft's actions.
    let m = kit::NavigationMetrics::for_size(kit::NavigationSize::Regular);
    let mut x = f.bar.left() + kit::NAV_BORDER + kit::NAV_PADDING;
    let slots: Vec<kit::nav_bar::SlotView> = BAR
        .iter()
        .enumerate()
        .map(|(index, &(key, kind, name, tip))| {
            let rect = Rect::from_min_size(pos2(x, f.bar.top() + kit::NAV_BORDER + kit::NAV_PADDING), vec2(slot_width(kind), m.button));
            x = rect.right() + kit::NAV_GAP;
            let selected = match key {
                "orbit" => state.nav_tool == Some(DragMode::Orbit),
                "pan" => state.nav_tool == Some(DragMode::Pan),
                "zoom" => state.nav_tool == Some(DragMode::Zoom),
                "paths" => state.show_all_paths,
                "display" => state.display_menu_open,
                _ => false,
            };
            let icon = match key {
                "orbit" => "orbit",
                "pan" => "pan",
                "zoom" => "zoom",
                "fit" => "fit",
                "home" => "home",
                "paths" => "path_flange",
                "visual_style" => "style",
                "display" => "display",
                _ => "",
            };
            kit::nav_bar::SlotView {
                index,
                id: key,
                kind,
                icon,
                text: name.into(),
                name: name.into(),
                tip: tip.into(),
                key: None,
                selected,
                enabled: true,
                hidden: false,
                show_text: false,
                rect,
                alias: None,
                dot: false,
                context: Vec::new(),
            }
        })
        .collect();
    solidcraft_ui_registry::publish_rect("cam:nav_bar", f.bar);
    let responses = kit::nav_bar::paint_slots(ui, f.bar, kit::NavigationSize::Regular, kit::NavigationEdge::Bottom, &slots, None);
    let mut display = None;
    for (slot, resp) in slots.iter().zip(&responses) {
        if slot.kind != kit::NavigationKind::Separator {
            solidcraft_ui_registry::publish_target(&format!("cam:nav_bar:{}", slot.id), slot.rect);
        }
        if slot.id == "display" {
            display = Some(slot.rect);
        }
        if !resp.clicked() {
            continue;
        }
        let tool = |state: &mut State, t: DragMode| state.nav_tool = if state.nav_tool == Some(t) { None } else { Some(t) };
        match slot.id {
            "orbit" => tool(state, DragMode::Orbit),
            "pan" => tool(state, DragMode::Pan),
            "zoom" => tool(state, DragMode::Zoom),
            "fit" => crate::actions::frame_all(state),
            "home" => crate::actions::view_iso(state),
            "paths" => state.toggle_all_toolpaths(),
            "visual_style" => {
                state.display = if state.display.is_wireframe() { DisplayMode::ShadedEdges } else { DisplayMode::Wireframe };
                state.persist_view();
            }
            "display" => state.display_menu_open = !state.display_menu_open,
            _ => {}
        }
    }
    if let Some(anchor) = display {
        super::display_menu::draw(ui, state, anchor, pane);
    }
}
