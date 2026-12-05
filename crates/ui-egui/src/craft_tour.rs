//! BluePrint Edition: a short tour the first time each linked workspace (Simulate, Manufacture,
//! Electronics) is shown. Three or four steps in SolidCraft's own toast, bottom-centre over the
//! view, clear of the Craft's side panels: how work comes in (Send to), the link strip, and
//! Update. What floats over the workspace (a Craft's dialog, toast or notice) keeps its place:
//! the card moves to the top centre, or to a bottom corner, clear of it ([`place`]). **Next** steps on, **Skip tour** or the × ends it; Help ▸ Workspace Tour shows it
//! again.
//!
//! Which tours were seen is kept in SolidCraft's settings folder (`crafts/tours.json`), so
//! `SOLIDCRAFT_SETTINGS_DIR` keeps a test run's apart. Unit tests have no tours unless they ask.

use crate::SolveApp;
use crate::craft_workspaces::Craft;
use crate::ui_kit::toast;

/// The tour's state for the window.
pub(crate) struct State {
    /// Tours are offered (off in unit tests, which turn them on to test them).
    pub(crate) on: bool,
    /// The tour on show: its workspace and step.
    step: Option<(Craft, usize)>,
    /// The workspaces whose tour was seen, once read.
    seen: Option<Vec<String>>,
}

impl Default for State {
    fn default() -> Self {
        State { on: !cfg!(test), step: None, seen: None }
    }
}

/// The tour's steps for `craft`, as message ids.
fn steps(craft: Craft) -> &'static [&'static str] {
    match craft {
        Craft::Simulate => &["ui.craft_tour.simulate_1", "ui.craft_tour.send_to", "ui.craft_tour.strip", "ui.craft_tour.simulate_update"],
        Craft::Manufacture => &["ui.craft_tour.manufacture_1", "ui.craft_tour.send_to", "ui.craft_tour.strip", "ui.craft_tour.auto_update"],
        Craft::Electronics => &["ui.craft_tour.electronics_1", "ui.craft_tour.electronics_face", "ui.craft_tour.strip", "ui.craft_tour.electronics_update"],
    }
}

/// The file the seen tours are kept in.
fn file() -> Option<std::path::PathBuf> {
    Some(solidcraft_engine::plugin::user_storage::settings_dir()?.join("crafts").join("tours.json"))
}

/// The workspaces whose tour was seen.
fn seen(state: &mut State) -> &mut Vec<String> {
    state.seen.get_or_insert_with(|| {
        file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
    })
}

/// Note `craft`'s tour as seen, in the settings folder.
fn mark_seen(state: &mut State, craft: Craft) {
    let list = seen(state);
    if list.iter().any(|id| id == craft.id()) {
        return;
    }
    list.push(craft.id().to_owned());
    let text = serde_json::to_string(list).unwrap_or_default();
    if let Some(f) = file() {
        if let Some(dir) = f.parent()
            && let Err(e) = std::fs::create_dir_all(dir)
        {
            log::warn!("{}: {e}", dir.display());
        }
        if let Err(e) = std::fs::write(&f, text) {
            log::warn!("{}: {e}", f.display());
        }
    }
}

/// Help ▸ Workspace Tour: the shown workspace's tour from its first step. Whether there was one.
pub(crate) fn restart(app: &mut SolveApp) -> bool {
    let Some(craft) = crate::craft_workspaces::active(app) else { return false };
    app.craft_workspaces.tour.step = Some((craft, 0));
    true
}

/// Over `craft`'s workspace, in `free` (its room, the link strip left out): start its tour on the
/// first visit, and draw the step on show.
pub(crate) fn show(app: &mut SolveApp, ui: &egui::Ui, craft: Craft, free: egui::Rect) {
    let state = &mut app.craft_workspaces.tour;
    if state.step.is_none() && state.on && !seen(state).iter().any(|id| id == craft.id()) {
        state.step = Some((craft, 0));
        mark_seen(state, craft);
    }
    let Some((on, index)) = state.step else { return };
    if on != craft {
        state.step = None;
        return;
    }
    // Not over a dialog or a menu: the tour waits for them.
    if app.dialog.is_some() || app.viewport.context_menu.is_some() {
        return;
    }
    let list = steps(craft);
    let Some(id) = list.get(index) else {
        app.craft_workspaces.tour.step = None;
        return;
    };
    let text = format!("{}  {}", tr!("ui.craft_tour.count", step = &(index + 1).to_string(), steps = &list.len().to_string()), solidcraft_ui_text::tr_by_id(id));
    let last = index + 1 == list.len();
    let next = if last { tr!("ui.craft_tour.done") } else { tr!("ui.craft_tour.next") };
    let skip = tr!("ui.craft_tour.skip");
    let actions: Vec<(&str, toast::Action)> =
        if last { vec![(next, toast::Action::Primary)] } else { vec![(next, toast::Action::Primary), (skip, toast::Action::Dismiss)] };
    let extras = toast::Extras { close: Some("toast:craft_tour:close"), ..Default::default() };
    // Bottom-centre over the view, above the navigation bar: the Crafts keep their panels at the
    // sides (browser left, properties and results right), so the corner would cover them.
    let t = solidcraft_theme::Tokens::get();
    let mut free = free.shrink(t.space_8);
    if app.preferences.navigation_bar.edge == crate::ui_kit::NavigationEdge::Bottom {
        free.max.y -= crate::ui_kit::NavigationMetrics::for_size(app.preferences.navigation_bar.size).height() + crate::ui_kit::NAV_BOTTOM + t.space_8;
    }
    let mut picked = None;
    let id = egui::Id::unique("craft_tour");
    let size_id = id.with("size");
    let size = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(size_id)).unwrap_or(egui::vec2(440.0, 120.0));
    let slot = slot(free, place(free, size, &floating(ui.ctx(), id, free)));
    egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(free.min)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            ui.set_clip_rect(free);
            if let Some(shown) = toast::show(ui, slot, toast::Place::Centre, text, toast::Lead::Dot(false), &actions, extras) {
                ui.ctx().data_mut(|d| d.insert_temp(size_id, shown.rect.size()));
                crate::scenario::publish_rect("toast:craft_tour", shown.rect);
                for (i, button) in shown.buttons.iter().enumerate() {
                    crate::scenario::publish_target(&format!("toast:craft_tour:button:{i}"), *button);
                }
                picked = if shown.closed { Some(false) } else { shown.clicked.map(|i| i == 0 && !last) };
            }
        });
    match picked {
        Some(true) => app.craft_workspaces.tour.step = Some((craft, index + 1)),
        Some(false) => app.craft_workspaces.tour.step = None,
        None => {}
    }
}

/// What floats over `free` (as last drawn): windows, notices and toasts, egui's areas of the
/// middle and foreground orders but the tour (`own`) and tooltips. An area over most of `free` is
/// the workspace itself, not something floating on it.
fn floating(ctx: &egui::Context, own: egui::Id, free: egui::Rect) -> Vec<egui::Rect> {
    ctx.memory(|m| {
        m.areas()
            .visible_layer_ids()
            .into_iter()
            .filter(|layer| matches!(layer.order, egui::Order::Middle | egui::Order::Foreground) && layer.id != own)
            .filter_map(|layer| m.area_rect(layer.id))
            .filter(|r| r.is_positive() && r.intersects(free) && r.area() < 0.6 * free.area())
            .collect()
    })
}

/// Where a card of `size` goes in `free`, clear of `floating`: the bottom centre (above the
/// navigation bar, clear of the Craft's side panels), else the top centre, else a bottom corner,
/// else a top corner; a place over the view's centre (where the model is) only when no other is
/// clear. The bottom centre when nothing is clear.
fn place(free: egui::Rect, size: egui::Vec2, floating: &[egui::Rect]) -> egui::Rect {
    let size = egui::vec2(size.x.min(free.width()), size.y.min(free.height()));
    let at = |x: f32, y: f32| egui::Rect::from_min_size(egui::pos2(x, y), size);
    let (centre, left, right) = (free.center().x - size.x / 2.0, free.left(), free.right() - size.x);
    let (bottom, top) = (free.bottom() - size.y, free.top());
    let spots = [at(centre, bottom), at(centre, top), at(left, bottom), at(right, bottom), at(left, top), at(right, top)];
    let clear = |r: &egui::Rect| !floating.iter().any(|f| f.intersects(*r));
    spots
        .iter()
        .find(|r| clear(r) && !r.contains(free.center()))
        .or_else(|| spots.iter().find(|r| clear(r)))
        .copied()
        .unwrap_or(spots[0])
}

/// The part of `free` whose bottom centre is `card`'s: the toast lays a centre card there, as
/// wide as its text (up to 440 points).
fn slot(free: egui::Rect, card: egui::Rect) -> egui::Rect {
    let half = (card.center().x - free.left()).min(free.right() - card.center().x).max(card.width() / 2.0);
    egui::Rect::from_min_max(egui::pos2(card.center().x - half, free.top()), egui::pos2(card.center().x + half, card.bottom()))
}

#[cfg(test)]
mod tests {
    use egui::{Rect, pos2, vec2};

    const FREE: Rect = Rect { min: pos2(0.0, 0.0), max: pos2(1200.0, 800.0) };
    const CARD: egui::Vec2 = vec2(440.0, 110.0);

    #[test]
    fn the_card_sits_at_the_bottom_centre_when_nothing_floats_there() {
        let r = super::place(FREE, CARD, &[]);
        assert_eq!((r.center().x, r.bottom()), (600.0, 800.0));
    }

    #[test]
    fn a_dialog_or_toast_at_the_bottom_centre_sends_the_card_to_the_top() {
        let dialog = Rect::from_min_max(pos2(300.0, 150.0), pos2(900.0, 780.0));
        let r = super::place(FREE, CARD, &[dialog]);
        assert!(!r.intersects(dialog), "{r:?}");
        let toast = Rect::from_min_max(pos2(500.0, 650.0), pos2(1190.0, 790.0));
        let r = super::place(FREE, CARD, &[toast]);
        assert_eq!((r.center().x, r.top()), (600.0, 0.0), "the top centre");
    }

    #[test]
    fn the_card_keeps_off_the_centre_of_a_short_view() {
        let short = Rect::from_min_max(pos2(0.0, 0.0), pos2(1200.0, 200.0));
        let r = super::place(short, CARD, &[]);
        assert!(!r.contains(short.center()), "{r:?}");
    }

    #[test]
    fn the_slot_puts_a_centre_toast_where_the_card_was_placed() {
        let card = Rect::from_min_size(pos2(0.0, 690.0), CARD);
        let slot = super::slot(FREE, card);
        assert_eq!((slot.center().x, slot.bottom()), (card.center().x, card.bottom()));
        assert!(slot.width() >= card.width());
    }
}
