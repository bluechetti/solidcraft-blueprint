//! BluePrint Edition: the live link from Design to Simulate (docs/blueprint/shared-model.md).
//!
//! **Simulate** on a body or a part (the browser's menu, command search, `craft.simulate` over MCP)
//! hands FieldCraft the design's own evaluated B-rep in memory, with every face's persistent name
//! (an `exact: false` one too) and the names merged into it, and switches to Simulate. FieldCraft
//! takes them with `geometry.link` (`crafts/fieldcraft/crates/engine/src/cmd/link.rs`) and keeps a
//! link to the design in the study: the design's permanent id (kept in the design's metadata under
//! [`META_KEY`]), the bodies, the revision and content hash taken, and the design's path as a hint.
//!
//! While Simulate is shown the linked bodies are compared with the design whenever the design's
//! revision moves ([`tick`]): a different content hash shows "Design changed: update geometry"
//! above FieldCraft ([`strip`]), and Update (or FieldCraft's *Update automatically* setting, never
//! during a solve or meshing) hands the bodies over again. FieldCraft re-resolves its picks by name
//! (exact, merged, split, by geometry or missing), refuses to solve while one is missing, and the
//! strip lists each missing one with Re-pick and Remove. The meshing that made the old mesh runs
//! again with FieldCraft's own mesher.
//!
//! A study opened again is linked again as soon as the design with its id is open. Show in Design
//! goes back to the bodies; the browser badges each body that has a live study ([`badge`]).

use serde_json::Value;

use crate::SolveApp;

/// The design metadata key BluePrint Edition keeps its data under: `{"design_id": "…"}`.
pub(crate) const META_KEY: &str = "org.solidcraft.blueprint";

/// The permanent id of `session`'s design, once a body of it was sent to a Craft.
pub(crate) fn design_id(session: &solidcraft_engine::Session) -> Option<String> {
    let id = session.doc.metadata.get(META_KEY)?.get("design_id")?.as_str()?;
    (!id.is_empty()).then(|| id.to_owned())
}

/// Save As (Decision 2 in docs/blueprint/shared-model.md): a design that has a permanent id gets a
/// new one before it is written under the new name, so the copy is a design of its own and the
/// studies linked to the original stay linked to the original file. One undo step, saved with
/// the copy.
pub(crate) fn renew_id(app: &mut SolveApp) {
    if design_id(&app.session).is_none() {
        return;
    }
    let seed = || solidcraft_engine::doc::ids::IdSource::from_entropy().seed();
    let id = format!("{:016x}{:016x}", seed(), seed());
    let mut value = app.session.doc.metadata.get(META_KEY).filter(|v| v.is_object()).cloned().unwrap_or_else(|| serde_json::json!({}));
    value["design_id"] = serde_json::json!(id);
    if let Err(e) = app.run("document.metadata.set", serde_json::json!({"key": META_KEY, "value": value})) {
        log::warn!("Save As: the copy's design id: {e}");
    }
}

/// `craft.simulate` as a script or agent runs it: a study on something else is replaced only with
/// `replace: true`.
pub(crate) fn simulate(app: &mut SolveApp, params: &Value) -> Result<Value, String> {
    send(app, params, false)
}

/// The permanent id of the design `craft`'s work is linked to, if it is linked.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn linked_design(app: &SolveApp, craft: crate::craft_workspaces::Craft) -> Option<String> {
    use crate::craft_workspaces::Craft;
    match craft {
        Craft::Simulate => app.craft_workspaces.hosts.simulate_ref()?.session.sources.link.as_ref().map(|l| l.source_id.clone()),
        Craft::Manufacture => crate::cam_link::linked_design(app),
        Craft::Electronics => crate::pcb_link::linked_design(app),
    }
}

/// `craft.send_to {to: simulate}` (`crate::craft_send`): `ask` as from a menu.
pub(crate) fn send_to_simulate(app: &mut SolveApp, params: &Value, ask: bool) -> Result<Value, String> {
    send(app, params, ask)
}

/// Simulate from a menu, a key or command search: a study on something else asks first, in
/// Simulate. Errors go to the status line.
pub(crate) fn simulate_interactive(app: &mut SolveApp, params: Value) {
    if let Err(why) = send(app, &params, true) {
        app.set_status(why, true);
    }
}

/// A link strip under a Craft's workspace (Simulate, Manufacture, Electronics): the same floating
/// card, place and chrome as Design's History strip (`ui_kit::Panel::bottom_strip`), as tall as
/// its content was the frame before. Returns the strip's rect and the rest of `ui`'s rect, for the
/// Craft.
pub(crate) fn link_strip(ui: &mut egui::Ui, id: &'static str, add: impl FnOnce(&mut egui::Ui)) -> (egui::Rect, egui::Rect) {
    let full = ui.max_rect();
    let t = solidcraft_theme::Tokens::get();
    let kept = egui::Id::unique(id).with("height");
    let height = ui.ctx().data(|d| d.get_temp::<f32>(kept)).unwrap_or(t.control_height + 2.0 * t.space_8).clamp(t.control_height, full.height().max(t.control_height));
    let shown = crate::ui_kit::Panel::bottom_strip(ui, id, full, height, |ui| {
        let room = ui.max_rect().height();
        let used = ui
            .vertical(|ui| {
                ui.add_space(t.space_2);
                add(ui);
            })
            .response
            .rect
            .height();
        height - room + used + t.space_2
    });
    let Some(shown) = shown else { return (egui::Rect::NOTHING, full) };
    if (shown.inner - height).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(kept, shown.inner));
        ui.ctx().request_repaint();
    }
    let strip = shown.response.rect;
    let rest = egui::Rect::from_min_max(full.min, egui::pos2(full.right(), strip.top().max(full.top())));
    (strip, rest)
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn send(_app: &mut SolveApp, _params: &Value, _ask: bool) -> Result<Value, String> {
    Err(tr!("ui.craft_workspace.not_built").to_owned())
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn execute(_app: &mut SolveApp, _p: &Value) -> Result<Value, String> {
    Err(tr!("ui.craft_workspace.not_built").to_owned())
}

/// The badge on a body's browser row when a live study is linked to it.
#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn badge(_app: &SolveApp, _body: &str) -> Option<crate::ui_kit::IconBadge<'static>> {
    None
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) use live::{State, badge, ensure_id, execute, kept, send, stale, strip, tick, update_stale};
#[cfg(all(test, feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) use live::{answer_replace, remove_first, repick_first, update_now};

/// The link's state in a window without the Crafts.
#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
#[derive(Default)]
pub(crate) struct State;

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
mod live {
    use std::collections::{BTreeMap, VecDeque};
    use std::sync::Arc;

    use blueprint_crafts::sim::ModelApp;
    use blueprint_crafts::sim_core::engine::cmd::link::{Broken, Delivery, broken};
    use blueprint_crafts::sim_core::geometry::linked::{LinkedBody, LinkedFace, linked_design};
    use blueprint_crafts::sim_core::io::link::{DesignLink, LinkedBody as BodyId};
    use blueprint_crafts::sim_core::model::{Entity, GeometryRef};
    use serde_json::{Value, json};
    use sha2::{Digest as _, Sha256};
    use solidcraft_engine::Sel;
    use solidcraft_engine::doc::ModelBody;

    use super::{META_KEY, design_id};
    use crate::SolveApp;

    /// What the link is doing in this window.
    #[derive(Default)]
    pub(crate) struct State {
        /// Bodies to hand over on Simulate's next frame (Simulate is made on its first frame).
        outbox: Option<Outgoing>,
        /// Bodies waiting for the answer to "replace the study open in Simulate?".
        asking: Option<Outgoing>,
        /// The source design's tab and revision the linked bodies were last compared at.
        checked: Option<(String, u64)>,
        /// The linked bodies differ from the design's now.
        changed: bool,
        /// The source design is open in a tab.
        source_open: bool,
        /// A body the link takes is gone from the design.
        gone: Option<String>,
        /// Meshing to run again after the bodies changed, one job at a time.
        remesh: VecDeque<(String, Value)>,
        /// What the last hand-over did, for the strip: the picks to check, and its error.
        last: Option<Taken>,
        /// A study opened again with its design unchanged since it was saved links again as it
        /// was: its saved mesh stands (no remesh), and linking leaves it as saved, so opening a
        /// design and closing it asks nothing.
        quiet: bool,
        /// The shown design's kept study, before Simulate has opened it: the design's tab and
        /// revision it was compared at, and whether the design changed since the study last took
        /// its bodies (by the hash kept beside the study, `crate::craft_keep`).
        saved: Option<((String, u64), bool)>,
        /// Update all was taken on that kept study (by the design's tab): the study takes the
        /// design as it is when Simulate opens it.
        saved_taken: Option<String>,
    }

    /// The study's link as the design's file keeps it beside the study (`crate::craft_keep`): only
    /// what tells whether the design changed since, not every face's place.
    #[derive(serde::Serialize, serde::Deserialize)]
    struct Kept {
        source_id: String,
        bodies: Vec<BodyId>,
        hash: String,
    }

    /// Simulate's link, for the design's file: a design opened again knows whether its study is
    /// out of date before Simulate opens the study.
    pub(crate) fn kept(app: &SolveApp) -> Option<Value> {
        let link = sim_ref(app)?.session.sources.link.as_ref()?;
        serde_json::to_value(Kept { source_id: link.source_id.clone(), bodies: link.bodies.clone(), hash: link.hash.clone() }).ok()
    }

    /// Compare the shown design with the study it kept, once per revision, while Simulate has
    /// not opened that study.
    fn check_saved(app: &mut SolveApp) {
        let session = &app.session;
        let key = (session.document_id.clone(), session.revision);
        if app.craft_workspaces.link.saved.as_ref().is_some_and(|(at, _)| *at == key) {
            return;
        }
        let kept = session
            .doc
            .metadata
            .get(crate::craft_keep::KEY)
            .and_then(|v| v.get(crate::craft_keep::SIM_LINK))
            .and_then(|v| serde_json::from_value::<Kept>(v.clone()).ok())
            .filter(|k| design_id(session).as_deref() == Some(k.source_id.as_str()));
        let changed = kept.is_some_and(|k| gather(session, &k.bodies).map_or(true, |(_, _, hash)| hash != k.hash));
        app.craft_workspaces.link.saved = Some((key, changed));
    }

    /// The study Simulate has is linked to the shown design.
    fn live_here(app: &SolveApp) -> bool {
        let id = design_id(&app.session);
        sim_ref(app).and_then(|s| s.session.sources.link.as_ref()).is_some_and(|link| id.as_deref() == Some(link.source_id.as_str()))
    }

    /// What `geometry.link` replied, as the strip shows it.
    #[derive(Default, Clone)]
    struct Taken {
        /// The reply itself.
        reply: Value,
        /// Picks that held, by outcome.
        counts: BTreeMap<String, usize>,
        /// Picks to check: split or found by geometry (owner, face, outcome, what it names now).
        check: Vec<(String, String, String, Vec<String>)>,
        error: Option<String>,
    }

    impl State {
        /// Bodies are on their way to Simulate, or wait for the answer to replace its study.
        pub(crate) fn pending(&self) -> bool {
            self.outbox.is_some() || self.asking.is_some()
        }
    }

    #[cfg(test)]
    impl State {
        /// `geometry.link`'s last reply.
        pub(crate) fn last_reply(&self) -> Option<&Value> {
            self.last.as_ref().map(|l| &l.reply).filter(|r| !r.is_null())
        }

        pub(crate) fn changed(&self) -> bool {
            self.changed
        }

        pub(crate) fn asking(&self) -> bool {
            self.asking.is_some()
        }
    }

    /// The strip's Update.
    #[cfg(test)]
    pub(crate) fn update_now(app: &mut SolveApp) -> Result<(), String> {
        update(app)
    }

    /// The strip's Replace (`yes`) or Cancel.
    #[cfg(test)]
    pub(crate) fn answer_replace(app: &mut SolveApp, yes: bool) {
        run(app, if yes { Action::Replace } else { Action::Cancel }, &[]);
    }

    /// The strip's Re-pick on the first broken pick.
    #[cfg(test)]
    pub(crate) fn repick_first(app: &mut SolveApp) -> Result<(), String> {
        let b = sim_ref(app).map(|s| broken(&s.session)).unwrap_or_default();
        repick(app, b.first().ok_or("nothing broken")?)
    }

    /// The strip's Remove on the first broken pick.
    #[cfg(test)]
    pub(crate) fn remove_first(app: &mut SolveApp) -> Result<(), String> {
        let b = sim_ref(app).map(|s| broken(&s.session)).unwrap_or_default();
        remove(app, b.first().ok_or("nothing broken")?)
    }

    /// Bodies gathered from a design, ready for FieldCraft.
    pub(crate) struct Outgoing {
        bodies: Vec<LinkedBody>,
        aliases: BTreeMap<String, BTreeMap<String, String>>,
        link: DesignLink,
        /// `keep` (the same bodies again: re-resolve) or `new` (a new study).
        model: &'static str,
    }

    /// FieldCraft's app, once Simulate was shown.
    fn sim(app: &mut SolveApp) -> Option<&mut ModelApp> {
        app.craft_workspaces.hosts.simulate_app()
    }

    fn sim_ref(app: &SolveApp) -> Option<&ModelApp> {
        app.craft_workspaces.hosts.simulate_ref()
    }

    /// The open tab (as `documents::open_sessions` counts them) whose design has id `id`.
    fn source(app: &SolveApp, id: &str) -> Option<usize> {
        crate::documents::open_sessions(app).iter().position(|s| design_id(s).as_deref() == Some(id))
    }

    /// The body of `world` the link's `id` names: by name when its feature agrees, else the one
    /// body its feature made (renamed since), else by name.
    fn find<'a>(world: &'a solidcraft_engine::doc::ModelState, id: &BodyId) -> Option<&'a ModelBody> {
        let named = world.body(&id.name);
        if let (Some(b), Some(f)) = (named, id.feature)
            && b.feature == f
        {
            return Some(b);
        }
        if let Some(f) = id.feature {
            let mut made = world.bodies.iter().filter(|b| b.feature == f);
            if let (Some(one), None) = (made.next(), made.next()) {
                return Some(one);
            }
        }
        named
    }

    /// The bodies `ids` of `session`'s design as FieldCraft takes them (named as the link names
    /// them), the names merged into their faces, and their content hash.
    #[expect(clippy::type_complexity)]
    fn gather(
        session: &solidcraft_engine::Session,
        ids: &[BodyId],
    ) -> Result<(Vec<LinkedBody>, BTreeMap<String, BTreeMap<String, String>>, String), String> {
        let world = crate::open_meshing::session_world(session);
        let mut hash = Sha256::new();
        let mut bodies = Vec::with_capacity(ids.len());
        let mut aliases = BTreeMap::new();
        for id in ids {
            let b = find(&world, id).ok_or_else(|| format!("the design has no body `{}` any more", id.name))?;
            let names = solidcraft_engine::doc::naming::face_names(b);
            let count = b.body.face_count();
            if names.len() != count {
                return Err(format!("body `{}` has {count} faces but {} names", b.name, names.len()));
            }
            let faces: Vec<LinkedFace> = (0..count)
                .map(|i| LinkedFace {
                    name: names[i].clone(),
                    exact: solidcraft_engine::doc::naming::face_name_exact(b, i),
                    aliases: solidcraft_engine::doc::naming::face_aliases(b, i),
                })
                .collect();
            let merged: BTreeMap<String, String> =
                faces.iter().flat_map(|f| f.aliases.iter().map(move |a| (a.clone(), f.name.clone()))).collect();
            if !merged.is_empty() {
                aliases.insert(id.name.clone(), merged);
            }
            hash.update(id.name.as_bytes());
            hash.update([0]);
            hash.update(solidcraft_kernel::encode_native_body(&b.body).map_err(|e| format!("body `{}`: {e}", b.name))?);
            for f in &faces {
                hash.update(f.name.as_bytes());
                hash.update([u8::from(f.exact)]);
            }
            let color = session.doc.model_body_look(b).map(|l| l.color);
            bodies.push(LinkedBody { name: id.name.clone(), body: b.body.clone(), faces, color });
        }
        let hash = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        Ok((bodies, aliases, hash))
    }

    /// The link to `session`'s design (id `id`) for `bodies`, with their hash.
    fn link_for(app: &SolveApp, session: &solidcraft_engine::Session, id: &str, bodies: Vec<BodyId>, hash: String) -> DesignLink {
        DesignLink {
            app: "solidcraft".into(),
            source_id: id.to_owned(),
            design: crate::documents::tab_name(app, session),
            bodies,
            revision: session.revision.to_string(),
            hash,
            path: session.path.clone(),
            places: BTreeMap::new(),
        }
    }

    /// The study open in Simulate has nothing in it yet.
    fn empty(sim: &ModelApp) -> bool {
        let s = &sim.session;
        s.design.is_none() && s.surfaces.is_empty() && s.model.nodes().is_empty() && s.model.sets().is_empty()
    }

    /// The study open in Simulate is linked to these bodies of design `id`.
    fn linked_to(sim: &ModelApp, id: &str, bodies: &[BodyId]) -> bool {
        sim.session.sources.link.as_ref().is_some_and(|l| l.source_id == id && l.bodies == bodies)
    }

    /// The bodies `craft.simulate`'s parameters name: a body, a part's bodies, or the selection.
    fn targets(app: &SolveApp, p: &solidcraft_engine::schema::craft_link::CraftSimulateParams) -> Result<Vec<String>, String> {
        let world = crate::open_meshing::session_world(&app.session);
        let exists = |n: &String| world.body(n).is_some() && !app.session.body_removed_later(n);
        let names = if let Some(body) = &p.body {
            if !exists(body) {
                return Err(format!("the design has no body `{body}`"));
            }
            vec![body.clone()]
        } else if let Some(part) = p.component {
            if part != 0 && !app.session.doc.components.iter().any(|c| c.id == part) {
                return Err(format!("the design has no part {part}"));
            }
            crate::context_menu::component_bodies(app, part)
        } else {
            let mut names: Vec<String> = Vec::new();
            for sel in app.session.selected_items().unwrap_or_default() {
                let name = match sel {
                    Sel::Body { name } => name,
                    Sel::Face { body, .. } | Sel::Edge { body, .. } | Sel::Vertex { body, .. } => body,
                    _ => continue,
                };
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            if names.is_empty()
                && let Some(part) = crate::dialogs_part_size::selected_component(app)
            {
                names = crate::context_menu::component_bodies(app, part);
            }
            names
        };
        let names: Vec<String> = names.into_iter().filter(exists).collect();
        if names.is_empty() {
            return Err(tr!("ui.craft_link.nothing").to_owned());
        }
        Ok(names)
    }

    /// The design's permanent id, made (one undo step) the first time a body of it is sent.
    pub(crate) fn ensure_id(app: &mut SolveApp) -> Result<String, String> {
        if let Some(id) = design_id(&app.session) {
            return Ok(id);
        }
        let seed = || solidcraft_engine::doc::ids::IdSource::from_entropy().seed();
        let id = format!("{:016x}{:016x}", seed(), seed());
        let mut value = app.session.doc.metadata.get(META_KEY).filter(|v| v.is_object()).cloned().unwrap_or_else(|| json!({}));
        value["design_id"] = json!(id);
        app.run("document.metadata.set", json!({"key": META_KEY, "value": value}))?;
        Ok(id)
    }

    pub(crate) fn send(app: &mut SolveApp, params: &Value, ask: bool) -> Result<Value, String> {
        let p: solidcraft_engine::schema::craft_link::CraftSimulateParams =
            serde_json::from_value(if params.is_null() { json!({}) } else { params.clone() }).map_err(|e| format!("craft.simulate: {e}"))?;
        let names = targets(app, &p)?;
        let world = crate::open_meshing::session_world(&app.session);
        let ids: Vec<BodyId> = names.iter().map(|n| BodyId { name: n.clone(), feature: world.body(n).map(|b| b.feature) }).collect();
        // Gathered before the id is made: a body that cannot be sent leaves the design as it was.
        gather(&app.session, &ids)?;
        let id = ensure_id(app)?;
        let (bodies, aliases, hash) = gather(&app.session, &ids)?;
        let faces = bodies.iter().map(|b| b.faces.len()).sum::<usize>();
        let link = link_for(app, &app.session, &id, ids.clone(), hash);
        let (same, empty) = sim_ref(app).map_or((false, true), |s| (linked_to(s, &id, &ids), empty(s)));
        let model = if same { "keep" } else { "new" };
        let out = Outgoing { bodies, aliases, link, model };
        let reply = json!({
            "body": names[0],
            "bodies": names,
            "faces": faces,
            "design_id": id,
            "model": if same { "kept" } else { "new" },
        });
        if !same && !empty && !p.replace.unwrap_or(false) {
            if !ask {
                return Err(tr!("ui.craft_link.replace_refused").to_owned());
            }
            crate::workspace::enter(app, "simulate")?;
            app.craft_workspaces.link.asking = Some(out);
            return Ok(reply);
        }
        crate::workspace::enter(app, "simulate")?;
        let state = &mut app.craft_workspaces.link;
        state.asking = None;
        state.outbox = Some(out);
        state.checked = None;
        Ok(reply)
    }

    /// Hand `out` to FieldCraft: a new study first when it replaces one.
    fn deliver(sim: &mut ModelApp, state: &mut State, out: Outgoing) -> Result<Value, String> {
        if out.model == "new" && !empty(sim) {
            sim.run("file.new", json!({}))?;
        }
        let quiet = std::mem::take(&mut state.quiet);
        let remesh = if out.model == "keep" && !quiet { sim.mesh_history() } else { Vec::new() };
        let design = linked_design(&out.link.design, out.bodies).map_err(|e| e.to_string())?;
        sim.session.link_inbox = Some(Arc::new(Delivery { design, aliases: out.aliases, link: out.link }));
        let reply = sim.run("geometry.link", json!({"model": out.model}));
        sim.session.link_inbox = None;
        let reply = reply?;
        if quiet {
            sim.session.mark_kept();
        }
        state.remesh = remesh.into();
        state.changed = false;
        state.last = Some(taken(&reply));
        Ok(reply)
    }

    fn taken(reply: &Value) -> Taken {
        let mut t = Taken { reply: reply.clone(), ..Taken::default() };
        for o in reply["outcomes"].as_array().into_iter().flatten() {
            let outcome = o["outcome"].as_str().unwrap_or_default().to_owned();
            *t.counts.entry(outcome.clone()).or_default() += 1;
            if matches!(outcome.as_str(), "split" | "geometry" | "merged") {
                let now = o["now"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
                t.check.push((o["owner"].as_str().unwrap_or_default().to_owned(), o["face"].as_str().unwrap_or_default().to_owned(), outcome, now));
            }
        }
        t
    }

    /// Hand the linked bodies over again from the design, as it is now.
    fn update(app: &mut SolveApp) -> Result<(), String> {
        let Some(link) = sim_ref(app).and_then(|s| s.session.sources.link.clone()) else { return Ok(()) };
        let Some(tab) = source(app, &link.source_id) else {
            return Err(tr!("ui.craft_link.not_open", design = &link.design));
        };
        let session = crate::documents::open_sessions(app)[tab];
        let (bodies, aliases, hash) = gather(session, &link.bodies)?;
        let out = Outgoing { bodies, aliases, link: link_for(app, session, &link.source_id, link.bodies.clone(), hash), model: "keep" };
        app.craft_workspaces.link.outbox = Some(out);
        app.craft_workspaces.link.checked = None;
        Ok(())
    }

    /// Each Simulate frame, before FieldCraft draws: hand bodies over, compare the linked
    /// bodies with the design, link a reopened study again, update automatically, and remesh.
    pub(crate) fn tick(app: &mut SolveApp) {
        if !live_here(app) {
            check_saved(app);
        }
        if let Some(out) = app.craft_workspaces.link.outbox.take() {
            let cw = &mut app.craft_workspaces;
            match cw.hosts.simulate_app() {
                Some(sim) => {
                    if let Err(why) = deliver(sim, &mut cw.link, out) {
                        sim.set_status(why.clone(), true);
                        cw.link.last = Some(Taken { error: Some(why), ..Taken::default() });
                    }
                }
                // Simulate is made on its first frame: hand over on the next.
                None => cw.link.outbox = Some(out),
            }
        }
        let Some(link) = sim_ref(app).and_then(|s| s.session.sources.link.clone()) else {
            let state = &mut app.craft_workspaces.link;
            (state.changed, state.source_open, state.gone, state.checked) = (false, false, None, None);
            return;
        };
        let tab = source(app, &link.source_id);
        app.craft_workspaces.link.source_open = tab.is_some();
        let Some(tab) = tab else { return };
        let session = crate::documents::open_sessions(app)[tab];
        let key = (session.document_id.clone(), session.revision);
        let linked = sim_ref(app).is_some_and(|s| s.session.design.is_some());
        if app.craft_workspaces.link.checked.as_ref() != Some(&key) {
            let (changed, gone) = match gather(session, &link.bodies) {
                Ok((_, _, hash)) => (hash != link.hash, None),
                Err(why) => (true, Some(why)),
            };
            let clean = sim_ref(app).is_some_and(|s| !s.session.is_dirty());
            let state = &mut app.craft_workspaces.link;
            state.quiet = !linked && !changed && gone.is_none() && clean;
            (state.changed, state.gone, state.checked) = (changed || !linked, gone, Some(key));
        }
        if !linked {
            // A study opened again has the link but no geometry yet.
            app.craft_workspaces.link.changed = true;
        }
        let state = &app.craft_workspaces.link;
        let idle = sim_ref(app).is_some_and(|s| s.busy().is_none());
        let auto = sim_ref(app).is_some_and(ModelApp::link_auto_update);
        // A study opened again (no geometry yet) links again by itself; a changed design waits
        // for Update unless the setting says otherwise. Never while FieldCraft meshes or solves.
        if state.changed && state.gone.is_none() && idle && (auto || !linked) && state.outbox.is_none() {
            if let Err(why) = update(app) {
                app.craft_workspaces.link.last = Some(Taken { error: Some(why), ..Taken::default() });
            }
            return;
        }
        // Remeshing runs where it can be seen: while Simulate is shown.
        if crate::craft_workspaces::active(app) != Some(crate::craft_workspaces::Craft::Simulate) {
            return;
        }
        let cw = &mut app.craft_workspaces;
        if let Some(sim) = cw.hosts.simulate_app()
            && sim.busy().is_none()
            && let Some((command, params)) = cw.link.remesh.pop_front()
            && let Err(why) = sim.start_job(&command, params)
        {
            sim.set_status(format!("{command}: {why}"), true);
            cw.link.remesh.clear();
        }
    }

    /// The study open in Simulate is linked to the shown design, and the design changed since its
    /// geometry was taken (not counting a body gone, which Update cannot mend).
    pub(crate) fn stale(app: &SolveApp) -> bool {
        let state = &app.craft_workspaces.link;
        if live_here(app) {
            return state.changed && state.gone.is_none() && state.outbox.is_none();
        }
        // The study the design kept, not opened yet: by the hash kept beside it.
        let doc = app.session.document_id.as_str();
        state.saved.as_ref().is_some_and(|((at, _), changed)| *changed && at == doc) && state.saved_taken.as_deref() != Some(doc)
    }

    /// Update the study from the design, from anywhere (Design's "out of date" notice): its
    /// geometry is handed over at once; remeshing runs when Simulate is next shown. A study the
    /// design kept and Simulate has not opened yet takes the design when it opens.
    pub(crate) fn update_stale(app: &mut SolveApp) -> Result<(), String> {
        if !stale(app) {
            return Ok(());
        }
        if !live_here(app) {
            app.craft_workspaces.link.saved_taken = Some(app.session.document_id.clone());
            return Ok(());
        }
        update(app)
    }

    /// The badge on body `body`'s browser row: a live study takes it (a warning badge once the
    /// design changed since).
    pub(crate) fn badge(app: &SolveApp, body: &str) -> Option<crate::ui_kit::IconBadge<'static>> {
        let link = sim_ref(app)?.session.sources.link.as_ref()?;
        if design_id(&app.session).as_deref() != Some(link.source_id.as_str()) || !link.bodies.iter().any(|b| b.name == body) {
            return None;
        }
        let t = solidcraft_theme::Tokens::get();
        let changed = app.craft_workspaces.link.changed;
        let (fill, ink) = if changed { (t.warning, t.on_accent) } else { (t.selected_bg, t.accent) };
        Some(crate::ui_kit::IconBadge { glyph: "curvature_map", fill, ink, outlined: false })
    }

    /// What the strip's buttons asked for.
    enum Action {
        Replace,
        Cancel,
        Update,
        Auto(bool),
        ShowInDesign,
        OpenDesign(String),
        Repick(usize),
        Remove(usize),
    }

    /// The strip above FieldCraft in Simulate: the link's state and its buttons. Returns the
    /// rest of `ui`'s rect, for FieldCraft.
    pub(crate) fn strip(app: &mut SolveApp, ui: &mut egui::Ui) -> egui::Rect {
        let full = ui.max_rect();
        let asking = app.craft_workspaces.link.asking.as_ref().map(|o| (o.link.bodies.iter().map(|b| b.name.clone()).collect::<Vec<_>>().join(", "), o.link.design.clone()));
        let link = sim_ref(app).and_then(|s| s.session.sources.link.clone());
        if asking.is_none() && link.is_none() {
            return full;
        }
        let broken: Vec<Broken> = sim_ref(app).map(|s| broken(&s.session)).unwrap_or_default();
        let busy = sim_ref(app).and_then(ModelApp::busy).map(str::to_owned);
        let auto = sim_ref(app).is_some_and(ModelApp::link_auto_update);
        let state = &app.craft_workspaces.link;
        let t = solidcraft_theme::Tokens::get();
        let mut action = None;
        // At the bottom of the workspace, as Design's History strip.
        let (strip_rect, rest) = super::link_strip(ui, "craft_link_strip", |ui| {
            if let Some((bodies, design)) = &asking {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(tr!("ui.craft_link.replace_ask", bodies = bodies, design = design)).color(t.text));
                    if published(crate::ui_kit::button(ui, tr!("ui.craft_link.replace"), crate::ui_kit::Button::Primary), "replace").clicked() {
                        action = Some(Action::Replace);
                    }
                    if crate::ui_kit::button(ui, tr!("ui.craft_link.cancel"), crate::ui_kit::Button::Normal).clicked() {
                        action = Some(Action::Cancel);
                    }
                });
            }
            let Some(link) = &link else { return };
            let bodies = link.bodies.iter().map(|b| b.name.as_str()).collect::<Vec<_>>().join(", ");
            ui.horizontal(|ui| {
                let (icon, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                crate::icons::paint_icon(ui.painter(), icon, "link", 1.0);
                ui.label(egui::RichText::new(tr!("ui.craft_link.linked", bodies = &bodies, design = &link.design)).color(t.text));
                if !state.source_open {
                    ui.label(egui::RichText::new(tr!("ui.craft_link.not_open", design = &link.design)).color(t.warning));
                    if let Some(path) = &link.path
                        && crate::ui_kit::button(ui, tr!("ui.craft_link.open_design"), crate::ui_kit::Button::Normal).clicked()
                    {
                        action = Some(Action::OpenDesign(path.clone()));
                    }
                } else if let Some(gone) = &state.gone {
                    ui.label(egui::RichText::new(gone).color(t.error));
                } else if state.changed {
                    let text = if busy.is_some() { tr!("ui.craft_link.changed_busy") } else { tr!("ui.craft_link.changed") };
                    ui.label(egui::RichText::new(text).color(t.warning).strong());
                    let can = busy.is_none();
                    if published(crate::ui_kit::button(ui, tr!("ui.craft_link.update"), crate::ui_kit::Button::Enabled(can)), "update").clicked() && can {
                        action = Some(Action::Update);
                    }
                }
                let mut on = auto;
                if crate::ui_kit::checkbox(ui, tr!("ui.craft_link.auto"), &mut on).changed() {
                    action = Some(Action::Auto(on));
                }
                if state.source_open
                    && published(crate::ui_kit::button(ui, tr!("ui.craft_link.show_in_design"), crate::ui_kit::Button::Normal), "show_in_design").clicked()
                {
                    action = Some(Action::ShowInDesign);
                }
            });
            if let Some(error) = state.last.as_ref().and_then(|l| l.error.as_ref()) {
                ui.label(egui::RichText::new(error).color(t.error));
            }
            if !broken.is_empty() {
                ui.label(egui::RichText::new(tr!("ui.craft_link.broken_title")).color(t.error).strong());
            }
            for (i, b) in broken.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(b.message()).color(t.error));
                    if b.set.is_some()
                        && published(crate::ui_kit::button(ui, tr!("ui.craft_link.repick"), crate::ui_kit::Button::Normal), &format!("repick:{i}")).clicked()
                    {
                        action = Some(Action::Repick(i));
                    }
                    if published(crate::ui_kit::button(ui, tr!("ui.craft_link.remove"), crate::ui_kit::Button::DangerOutlined), &format!("remove:{i}")).clicked() {
                        action = Some(Action::Remove(i));
                    }
                });
            }
            for (owner, face, outcome, now) in state.last.iter().flat_map(|l| l.check.iter()) {
                let text = match outcome.as_str() {
                    "split" => tr!("ui.craft_link.check_split", owner = owner, face = face, now = &now.join(", ")),
                    "merged" => tr!("ui.craft_link.check_merged", owner = owner, face = face, now = &now.join(", ")),
                    _ => tr!("ui.craft_link.check_geometry", owner = owner, face = face, now = &now.join(", ")),
                };
                ui.label(egui::RichText::new(text).color(t.warning));
            }
        });
        crate::scenario::publish_rect("craft_link:strip", strip_rect);
        if let Some(action) = action {
            run(app, action, &broken);
        }
        rest
    }

    /// `response`, its rect published as `craft_link:<name>` for scripts and agents to click.
    fn published(response: egui::Response, name: &str) -> egui::Response {
        crate::scenario::publish_rect(&format!("craft_link:{name}"), response.rect);
        response
    }

    /// `simulate.execute {command, params?}` (the control channel, so scripts and agents reach
    /// Simulate as they reach Design): a FieldCraft command on Simulate's study, or `link.status`:
    /// the link, whether the design changed, and the broken picks.
    pub(crate) fn execute(app: &mut SolveApp, p: &Value) -> Result<Value, String> {
        let command = p.get("command").and_then(Value::as_str).ok_or("simulate.execute takes command: a FieldCraft command id")?.to_owned();
        let params = p.get("params").cloned().unwrap_or_else(|| json!({}));
        if command == "link.status" {
            let state = &app.craft_workspaces.link;
            let (changed, source_open, gone) = (state.changed, state.source_open, state.gone.clone());
            let last = state.last.as_ref().map(|l| l.reply.clone());
            let s = sim_ref(app).ok_or_else(|| tr!("ui.craft_link.no_link").to_owned())?;
            return Ok(json!({
                "link": s.session.sources.link,
                "changed": changed,
                "source_open": source_open,
                "gone": gone,
                "busy": s.busy(),
                "broken": broken(&s.session).iter().map(Broken::json).collect::<Vec<_>>(),
                "last": last,
                // The strip's buttons as last drawn, by name: their centres, to click.
                "buttons": crate::scenario::rects("craft_link:")
                    .into_iter()
                    .map(|(name, r)| (name, json!([r.center().x, r.center().y])))
                    .collect::<serde_json::Map<_, _>>(),
            }));
        }
        let sim = sim(app).ok_or("Simulate isn't made yet: show the Simulate workspace first")?;
        sim.run(&command, params)
    }

    fn run(app: &mut SolveApp, action: Action, broken: &[Broken]) {
        let result = match action {
            Action::Replace => {
                let state = &mut app.craft_workspaces.link;
                if let Some(mut out) = state.asking.take() {
                    out.model = "new";
                    state.outbox = Some(out);
                    state.checked = None;
                }
                Ok(())
            }
            Action::Cancel => {
                app.craft_workspaces.link.asking = None;
                Ok(())
            }
            Action::Update => update(app),
            Action::Auto(on) => {
                if let Some(sim) = sim(app) {
                    sim.set_link_auto_update(on);
                }
                Ok(())
            }
            Action::ShowInDesign => show_in_design(app),
            Action::OpenDesign(path) => {
                app.open_path_async(&path);
                Ok(())
            }
            Action::Repick(i) => broken.get(i).map_or(Ok(()), |b| repick(app, b)),
            Action::Remove(i) => broken.get(i).map_or(Ok(()), |b| remove(app, b)),
        };
        if let Err(why) = result {
            app.craft_workspaces.link.last = Some(Taken { error: Some(why), ..Taken::default() });
        }
    }

    /// Show the linked bodies in Design: the design's tab, the bodies selected.
    fn show_in_design(app: &mut SolveApp) -> Result<(), String> {
        let link = sim_ref(app).and_then(|s| s.session.sources.link.clone()).ok_or_else(|| tr!("ui.craft_link.no_link").to_owned())?;
        let tab = source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
        let document = crate::documents::open_sessions(app)[tab].document_id.clone();
        crate::workspace::enter(app, "design")?;
        if app.session.document_id != document {
            app.run("document.activate", json!({"document_id": document}))?;
        }
        let world = crate::open_meshing::session_world(&app.session);
        let items: Vec<Value> =
            link.bodies.iter().filter_map(|id| find(&world, id)).map(|b| json!({"type": "body", "name": b.name})).collect();
        app.run("select.set", json!({"items": items}))?;
        Ok(())
    }

    /// The set `b` names its face in, as `model.set.edit` takes it, with `geometry` in place of
    /// its members.
    fn set_with(sim: &ModelApp, name: &str, geometry: Vec<GeometryRef>) -> Result<Value, String> {
        let set = sim.session.model.sets().get(name).ok_or_else(|| format!("no set `{name}`"))?;
        let mut set = set.clone();
        set.geometry = geometry;
        let mut v = serde_json::to_value(&set).map_err(|e| e.to_string())?;
        v["name"] = json!(name);
        Ok(v)
    }

    /// Put the faces picked in FieldCraft's view in place of `b`'s missing face.
    fn repick(app: &mut SolveApp, b: &Broken) -> Result<(), String> {
        let sim = sim(app).ok_or_else(|| tr!("ui.craft_link.no_link").to_owned())?;
        let set = b.set.clone().ok_or_else(|| tr!("ui.craft_link.repick_no_set").to_owned())?;
        let picked: Vec<GeometryRef> = sim
            .pick
            .selection
            .items()
            .iter()
            .filter_map(|i| match i {
                blueprint_crafts::sim::selection::Item::Geometry(g) if matches!(g.entity, Entity::Face(_)) => Some(g.clone()),
                _ => None,
            })
            .collect();
        if picked.is_empty() {
            return Err(tr!("ui.craft_link.repick_nothing").to_owned());
        }
        let mut geometry: Vec<GeometryRef> = sim.session.model.sets().get(&set).map(|s| s.geometry.clone()).unwrap_or_default();
        geometry.retain(|g| *g != b.reference);
        for g in picked {
            if !geometry.contains(&g) {
                geometry.push(g);
            }
        }
        let params = set_with(sim, &set, geometry)?;
        sim.run("model.set.edit", params)?;
        Ok(())
    }

    /// Take `b`'s missing face out of its set; a set it was all of goes, with the loads and
    /// boundary conditions on it.
    fn remove(app: &mut SolveApp, b: &Broken) -> Result<(), String> {
        let sim = sim(app).ok_or_else(|| tr!("ui.craft_link.no_link").to_owned())?;
        let Some(set) = b.set.clone() else {
            return Err(tr!("ui.craft_link.remove_no_set", owner = &b.owner));
        };
        let mut geometry: Vec<GeometryRef> = sim.session.model.sets().get(&set).map(|s| s.geometry.clone()).unwrap_or_default();
        geometry.retain(|g| *g != b.reference);
        let others = sim.session.model.sets().get(&set).is_some_and(|s| !s.nodes.is_empty() || !s.elements.is_empty() || !s.faces.is_empty());
        if !geometry.is_empty() || others {
            let params = set_with(sim, &set, geometry)?;
            sim.run("model.set.edit", params)?;
            return Ok(());
        }
        for user in &b.users {
            let (command, name) = if let Some(n) = quoted(user, "load ") {
                ("model.load.delete", n)
            } else if let Some(n) = quoted(user, "boundary condition ") {
                ("model.boundary_condition.delete", n)
            } else {
                return Err(tr!("ui.craft_link.remove_used", owner = &b.owner, user = user));
            };
            sim.run(command, json!({"name": name}))?;
        }
        sim.run("model.set.delete", json!({"name": set}))?;
        Ok(())
    }

    /// `name` of `` kind`name` ``.
    fn quoted<'a>(text: &'a str, kind: &str) -> Option<&'a str> {
        text.strip_prefix(kind)?.strip_prefix('`')?.strip_suffix('`')
    }
}

#[cfg(test)]
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
#[path = "craft_link_tests.rs"]
mod tests;
