//! The Crafts' work kept in the design's own file: Manufacture's CAM setups, Simulate's study and
//! Electronics' board go into the `.sc` under [`KEY`] when the design is saved, and come back
//! when it is opened again. The work belongs to one design of the window (its owner, the tab it
//! was made or opened in); its unsaved changes are that design's, so Close and Quit ask about
//! them by name.

use crate::SolveApp;

/// The design property that holds the Crafts' work: `{manufacture?, simulate?, electronics?,
/// manufacture_link?, electronics_link?, simulate_link?, modes?, simulate_resolve?}`. Simulate's study keeps its
/// results when they are small enough (`RESULTS_KEPT` in `crate::craft_workspaces`).
pub(crate) const KEY: &str = "org.solidcraft.blueprint.crafts";

/// Beside the work under [`KEY`]: Manufacture's link to the design's body (its hash too, so a
/// reopened design knows Manufacture is out of date before Manufacture opens its setups).
pub(crate) const CAM_LINK: &str = "manufacture_link";
/// Beside the work under [`KEY`]: Electronics' link to the design's face (its board outline).
const PCB_LINK: &str = "electronics_link";
/// Beside the work under [`KEY`]: each Craft's mode as it was saved (`{craft id: mode id}`,
/// Electronics' PCB Layout, Simulate's Results), so a reopened design shows each where it was.
const MODES: &str = "modes";
/// Beside the work under [`KEY`]: Simulate's link to the design's bodies (the design's id, the
/// bodies and their hash), so a reopened design knows its study is out of date before Simulate
/// opens the study.
pub(crate) const SIM_LINK: &str = "simulate_link";
/// Beside the work under [`KEY`]: Simulate's results were too large to keep, so the study is
/// solved again when the design is opened (`true`).
const RESOLVE: &str = "simulate_resolve";

/// Which design of the window owns the Crafts' work, and the designs looked at for kept work.
#[derive(Default)]
pub(crate) struct State {
    /// The session (`Session::uid`) the work belongs to; `None` before there is any.
    owner: Option<u64>,
    /// Sessions whose kept work was looked for already.
    seen: std::collections::HashSet<u64>,
}

/// The Crafts' unsaved work that belongs to `session`, by name ("Manufacture: CAM setup ·
/// Bracket").
pub(crate) fn unsaved_for(app: &SolveApp, session: &solidcraft_engine::Session) -> Vec<String> {
    if !owns(app, session) {
        return Vec::new();
    }
    unsaved(app)
}

/// Whether `session` owns the Crafts' work: it was made or opened there, or (made before any
/// design owned it) the design is the one shown.
pub(crate) fn owns(app: &SolveApp, session: &solidcraft_engine::Session) -> bool {
    match app.craft_workspaces.keep.owner {
        Some(owner) => owner == session.uid,
        None => session.uid == app.session.uid,
    }
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn unsaved(app: &SolveApp) -> Vec<String> {
    let hosts = &app.craft_workspaces.hosts;
    let open = hosts.unsaved();
    hosts
        .documents()
        .into_iter()
        .filter(|(craft, _, _)| open.contains(craft))
        .map(|(craft, name, _)| format!("{}: {name}", app.tr_label(craft.label())))
        .collect()
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn unsaved(_app: &SolveApp) -> Vec<String> {
    Vec::new()
}

/// The work belongs to the design shown now (a body of it was handed to a Craft).
pub(crate) fn claim(app: &mut SolveApp) {
    app.craft_workspaces.keep.owner = Some(app.session.uid);
}

/// Before the shown design is saved: put the Crafts' work it owns into it. Nothing is written,
/// and no undo step made, when the design already holds it.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn stamp(app: &mut SolveApp) {
    if !owns(app, &app.session) {
        return;
    }
    let (kept, resolve) = match app.craft_workspaces.hosts.kept() {
        Ok(kept) => kept,
        Err(why) => {
            log::warn!("the Crafts' work was not kept in the design: {why}");
            return;
        }
    };
    if kept.is_empty() && app.session.doc.metadata.get(KEY).is_none() {
        return;
    }
    let mut value: serde_json::Map<String, serde_json::Value> =
        kept.into_iter().map(|(craft, text)| (craft.id().to_owned(), serde_json::Value::String(text))).collect();
    // The live links to Manufacture and Electronics (`crate::cam_link`, `crate::pcb_link`): the
    // work above was made from this design's bodies, so it is linked again when it is opened.
    // A link not taken up again in this window (its Craft not shown since the design opened)
    // is kept as the design had it.
    let before = |key: &str| app.session.doc.metadata.get(KEY).and_then(|v| v.get(key)).cloned();
    if value.contains_key("manufacture")
        && let Some(link) = crate::cam_link::kept(app).or_else(|| before(CAM_LINK))
    {
        value.insert(CAM_LINK.to_owned(), link);
    }
    if value.contains_key("electronics")
        && let Some(link) = crate::pcb_link::kept(app).or_else(|| before(PCB_LINK))
    {
        value.insert(PCB_LINK.to_owned(), link);
    }
    if value.contains_key("simulate")
        && let Some(link) = crate::craft_link::kept(app).or_else(|| before(SIM_LINK))
    {
        value.insert(SIM_LINK.to_owned(), link);
    }
    // Each Craft's mode: the one shown now for a Craft made in this window, else as the design
    // had it.
    let mut modes = match before(MODES) {
        Some(serde_json::Value::Object(modes)) => modes,
        _ => serde_json::Map::new(),
    };
    for craft in crate::craft_workspaces::Craft::ALL {
        if !value.contains_key(craft.id()) {
            modes.remove(craft.id());
        } else if let Some((id, ..)) = crate::craft_workspaces::modes(app, craft).into_iter().find(|(_, _, shown)| *shown) {
            modes.insert(craft.id().to_owned(), serde_json::Value::String(id));
        }
    }
    if !modes.is_empty() {
        value.insert(MODES.to_owned(), serde_json::Value::Object(modes));
    }
    if resolve {
        value.insert(RESOLVE.to_owned(), serde_json::Value::Bool(true));
    }
    let value = serde_json::Value::Object(value);
    if app.session.doc.metadata.get(KEY) != Some(&value) {
        app.session.doc_mut().metadata.0.insert(KEY.to_owned(), value);
    }
    app.craft_workspaces.keep.owner = Some(app.session.uid);
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn stamp(_app: &mut SolveApp) {}

/// The shown design was saved with its Crafts' work: none of it is unsaved now.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn saved(app: &mut SolveApp) {
    if owns(app, &app.session) {
        app.craft_workspaces.hosts.mark_kept();
    }
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn saved(_app: &mut SolveApp) {}

/// The first time a Craft is shown over a design, open the work the design kept: unless the
/// Crafts hold unsaved work of another design, which stays.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn restore(app: &mut SolveApp) {
    let uid = app.session.uid;
    if !app.craft_workspaces.keep.seen.insert(uid) {
        return;
    }
    let Some(serde_json::Value::Object(kept)) = app.session.doc.metadata.get(KEY).cloned() else { return };
    if app.craft_workspaces.keep.owner.is_some_and(|o| o != uid) && !app.craft_workspaces.hosts.unsaved().is_empty() {
        log::info!("the design's Craft work waits: the Crafts hold unsaved work of another design");
        app.craft_workspaces.keep.seen.remove(&uid);
        return;
    }
    for (id, text) in kept {
        match (crate::craft_workspaces::Craft::from_id(&id), text) {
            (Some(craft), serde_json::Value::String(text)) => app.craft_workspaces.hosts.restore(craft, text),
            (None, link) if id == CAM_LINK => crate::cam_link::restore(app, &link),
            (None, link) if id == PCB_LINK => crate::pcb_link::restore(app, &link),
            (None, serde_json::Value::Bool(true)) if id == RESOLVE => {
                app.craft_workspaces.hosts.queue(crate::craft_workspaces::Craft::Simulate, "cmd:solve.run");
            }
            (None, serde_json::Value::Object(modes)) if id == MODES => {
                // On the Craft's first frame, after its work opens there.
                for (craft, mode) in modes {
                    if let (Some(craft), serde_json::Value::String(mode)) = (crate::craft_workspaces::Craft::from_id(&craft), mode) {
                        app.craft_workspaces.hosts.queue(craft, &format!("mode:{mode}"));
                    }
                }
            }
            _ => {}
        }
    }
    app.craft_workspaces.keep.owner = Some(uid);
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn restore(_app: &mut SolveApp) {}
