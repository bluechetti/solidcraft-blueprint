//! BluePrint Edition: linked work that is out of date, made plain wherever the design is.
//!
//! Each link (Simulate's study, Manufacture's body, Electronics' board) is compared with the
//! design every frame the design's revision moved, whichever workspace is shown ([`watch`]), so
//! Manufacture and Electronics update by themselves in the background (*Update automatically*,
//! on by default) and the rest is known to be stale at once. Stale work shows:
//! - an **Out of date** badge on its row of the workspace menu;
//! - a warning on its row under the design in the browser;
//! - in Design, a small notice over the view, "Simulate is out of date", with **Update all**
//!   and a close (×): closed, it stays away until another workspace goes stale (or the same one
//!   again, after an update). While the usage statistics notice is up it shows above it.
//!
//! Simulate's and Manufacture's links are kept with their hash in the design's file, so a
//! reopened design knows they are out of date before either opens its work.
//!
//! Simulate never updates by itself unless its setting says so: an update remeshes, and the
//! results then need a new solve. Update all hands the geometry over at once; the remeshing runs
//! when Simulate is next shown.

use crate::SolveApp;
use crate::craft_workspaces::Craft;

/// Follow the design from the Crafts not shown: compare each link with the design (once per
/// revision), update automatically, and hand over what waits. The Craft shown does this itself,
/// before it draws.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn watch(app: &mut SolveApp, ctx: &egui::Context) {
    let shown = crate::craft_workspaces::active(app);
    if shown != Some(Craft::Manufacture) {
        app.craft_workspaces.hosts.take_machine();
        crate::cam_link::tick(app);
    }
    if shown != Some(Craft::Electronics) {
        crate::pcb_link::tick(app, ctx);
    }
    if shown != Some(Craft::Simulate) {
        crate::craft_link::tick(app);
    }
    forget_closed(app);
}

/// A workspace brought up to date leaves the closed notice's list, so its next change shows the
/// notice again.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn forget_closed(app: &mut SolveApp) {
    if app.craft_workspaces.stale_closed.is_empty() {
        return;
    }
    let now = stale(app);
    app.craft_workspaces.stale_closed.retain(|craft| now.contains(craft));
}

/// The notice was closed on every workspace now stale.
fn closed(app: &SolveApp, now: &[Craft]) -> bool {
    !now.is_empty() && now.iter().all(|craft| app.craft_workspaces.stale_closed.contains(craft))
}

/// Where the usage statistics notice is while it is up: the stale notice goes above it, so
/// neither waits for the other (the usage notice keeps its own OK, P16).
#[cfg(feature = "usage-stats")]
fn usage_notice(app: &SolveApp, ctx: &egui::Context) -> Option<egui::Rect> {
    crate::usage_stats::notice_rect(app, ctx)
}

#[cfg(not(feature = "usage-stats"))]
fn usage_notice(_app: &SolveApp, _ctx: &egui::Context) -> Option<egui::Rect> {
    None
}

/// The usage statistics notice is up (the stale notice shows above it).
#[cfg(feature = "usage-stats")]
fn usage_notice_up(app: &SolveApp) -> bool {
    crate::usage_stats::notice_pending(app)
}

#[cfg(not(feature = "usage-stats"))]
fn usage_notice_up(_app: &SolveApp) -> bool {
    false
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn watch(_app: &mut SolveApp, _ctx: &egui::Context) {}

/// The Crafts whose linked work is out of date with the shown design, in the switcher's order.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn stale(app: &SolveApp) -> Vec<Craft> {
    Craft::ALL
        .into_iter()
        .filter(|craft| match craft {
            Craft::Manufacture => crate::cam_link::stale(app),
            Craft::Electronics => crate::pcb_link::stale(app),
            Craft::Simulate => crate::craft_link::stale(app),
        })
        .collect()
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn stale(_app: &SolveApp) -> Vec<Craft> {
    Vec::new()
}

/// Update every stale Craft from the design. The first refusal is returned; the others still run.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn update_all(app: &mut SolveApp) -> Result<(), String> {
    let mut first = Ok(());
    for craft in stale(app) {
        let result = match craft {
            Craft::Manufacture => crate::cam_link::update_stale(app),
            Craft::Electronics => crate::pcb_link::update_stale(app),
            Craft::Simulate => crate::craft_link::update_stale(app),
        };
        if let Err(why) = result {
            let why = format!("{}: {why}", app.tr_label(craft.label()));
            if first.is_ok() {
                first = Err(why);
            }
        }
    }
    first
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn update_all(_app: &mut SolveApp) -> Result<(), String> {
    Ok(())
}

/// "Simulate, Manufacture are out of date", for the notice; `None` when nothing is.
pub(crate) fn notice_text(app: &SolveApp) -> Option<String> {
    let stale = stale(app);
    let names: Vec<&str> = stale.iter().map(|craft| app.tr_label(craft.label())).collect();
    match names.as_slice() {
        [] => None,
        [one] => Some(tr!("ui.craft_stale.one", workspace = one).to_string()),
        _ => Some(tr!("ui.craft_stale.many", workspaces = &names.join(", ")).to_string()),
    }
}

/// The notice over Design's view while linked work is out of date: small, bottom-centred, out of
/// the way of the sketch's own notice, with **Update all**.
pub(crate) fn show_notice(app: &mut SolveApp, ui: &egui::Ui) {
    let elsewhere = crate::render_workspace::active(app) || crate::scan_workspace::active(app) || crate::drawing_workspace::active(app);
    if crate::craft_workspaces::active(app).is_some() || elsewhere {
        return;
    }
    let window = app.view_windows.current_window();
    if app.sketch_notices.has_for(app.session.uid, window) || app.session.active_sketch.is_some() {
        return;
    }
    if closed(app, &stale(app)) {
        return;
    }
    let Some(text) = notice_text(app) else { return };
    let action = tr!("ui.craft_stale.update_all");
    let t = solidcraft_theme::Tokens::get();
    let mut rect = crate::shell::bottom_readout_rect(app, ui.max_rect());
    if app.preferences.navigation_bar.edge == crate::ui_kit::NavigationEdge::Bottom {
        rect.max.y -= crate::ui_kit::NavigationMetrics::for_size(app.preferences.navigation_bar.size).height() + crate::ui_kit::NAV_BOTTOM + t.space_8;
    }
    let free = rect.shrink(t.space_8);
    let size = crate::ui_kit::toast::measure_inline_notice_closable(ui, &text, action, free.width());
    if size.y <= 0.0 {
        return;
    }
    let mut band = egui::Rect::from_min_max(egui::pos2(free.left(), free.bottom() - size.y), free.max);
    if let Some(usage) = usage_notice(app, ui.ctx())
        && usage.intersects(band)
    {
        band = band.translate(egui::vec2(0.0, usage.top() - t.space_8 - band.bottom()));
    }
    let id = egui::Id::unique("craft_stale_notice");
    let Some(shown) = crate::ui_kit::toast::inline_notice_closable(ui, band, id, &text, action, crate::ui_kit::toast::InlineMark::Warning) else { return };
    crate::scenario::publish_rect("craft_stale:notice", shown.rect);
    crate::scenario::publish_target("craft_stale:update_all", shown.link);
    if let Some(close) = shown.close {
        crate::scenario::publish_target("craft_stale:close", close);
    }
    if shown.closed {
        app.craft_workspaces.stale_closed = stale(app);
        return;
    }
    if shown.clicked
        && let Err(why) = update_all(app)
    {
        app.set_status(why, true);
    }
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
}

/// `crafts.stale` (the control channel): which workspaces are out of date, the notice's text and
/// where its Update all is; `{update_all: true}` updates them first.
pub(crate) fn control(app: &mut SolveApp, p: &serde_json::Value) -> Result<serde_json::Value, String> {
    if p.get("update_all").and_then(serde_json::Value::as_bool) == Some(true) {
        update_all(app)?;
    }
    let stale: Vec<&str> = stale(app).into_iter().map(|craft| craft.id()).collect();
    let at = crate::scenario::rects("craft_stale:").into_iter().map(|(name, r)| (name, serde_json::json!([r.center().x, r.center().y])));
    let now = self::stale(app);
    Ok(serde_json::json!({
        "stale": stale,
        "notice": notice_text(app),
        "closed": closed(app, &now),
        "usage_notice_up": usage_notice_up(app),
        "buttons": at.collect::<serde_json::Map<_, _>>(),
    }))
}
