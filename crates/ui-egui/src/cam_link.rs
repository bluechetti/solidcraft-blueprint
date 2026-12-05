//! BluePrint Edition: the live link from Design to Manufacture (docs/blueprint/shared-model.md).
//!
//! A body taken to Manufacture is handed to CamCraft as the design's own B-rep (its native
//! record) with every face's persistent name, in memory (`camcraft_kernel::solidcraft::LINK_MAGIC`).
//! CamCraft meshes it with its machining mesher and keeps the names beside the facets, so its
//! setups' and operations' face picks are known by SolidCraft name.
//!
//! While Manufacture is shown the linked body is compared with the design whenever the design's
//! revision moves ([`tick`]): a different content hash shows "Design changed: update geometry"
//! ([`strip`]), and Update (or *Update automatically*) hands the body over again. CamCraft updates
//! the model in one undo step: each pick follows its face by name (exact, or by geometry, split
//! or merged per RFC 0001 §4, `camcraft_geometry::source_follow`), and an operation with a
//! followed pick is marked for review. A pick that cannot follow stays as it was and is named in
//! the strip; Generate refuses its operation, naming it, until it is picked again. With nothing
//! broken, the stale toolpaths are generated again.
//!
//! Show in Design goes back to the body; the browser badges a body Manufacture is linked to
//! ([`badge`]).
//!
//! Manufacture can machine several bodies of one design, each linked. Sending a body while it
//! machines another is a choice, asked on the strip (or given as `join` by a script): **Replace**
//! takes the other bodies out of CamCraft's job, with the operations that machine them; **Add as
//! a model** machines the body beside them; **Add in a new setup** machines it in a setup of its
//! own. Bodies linked from another design are always taken out: the work follows the design
//! shown.

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};
use solidcraft_engine::doc::ModelBody;

use crate::SolveApp;

/// The link: the design (its permanent id, its name and path when taken), the body (its name,
/// and the feature that made it, to find it renamed) and the content hash taken.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Link {
    source_id: String,
    design: String,
    path: Option<String>,
    body: String,
    feature: Option<u64>,
    hash: String,
}

/// How a body joins Manufacture's work when Manufacture machines other bodies already.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Join {
    /// The other bodies leave CamCraft's job, with the operations that machine them.
    Replace,
    /// The body is machined beside them, as another model.
    Model,
    /// The body is machined in a new setup of its own.
    Setup,
}

impl Join {
    /// `replace`, `model` or `setup`.
    pub(crate) fn parse(text: &str) -> Option<Join> {
        match text {
            "replace" => Some(Join::Replace),
            "model" => Some(Join::Model),
            "setup" => Some(Join::Setup),
            _ => None,
        }
    }
}

/// A body sent while Manufacture machines others, waiting for the strip's answer.
#[derive(Clone)]
struct Asking {
    body: String,
    /// The bodies Manufacture machines now, by name.
    others: Vec<String>,
    /// They are of another design: only Replace is offered.
    elsewhere: bool,
}

/// What the link is doing in this window.
#[derive(Default)]
pub(crate) struct State {
    /// The linked bodies, in the order they were sent.
    links: Vec<Link>,
    /// A body waiting for the strip's Replace / Add answer.
    asking: Option<Asking>,
    /// The source design's tab and revision the bodies were last compared at.
    checked: Option<(String, u64)>,
    /// A body differs from the design's now.
    changed: bool,
    /// The source design is open in a tab.
    source_open: bool,
    /// A body is gone from the design.
    gone: Option<String>,
    /// Wait for Update when the design changes (*Update automatically* off). Off by default:
    /// the update is quick, so the work follows the design by itself (docs/blueprint/shared-model.md).
    manual: bool,
    /// An update was handed over: generate the stale toolpaths once CamCraft took it.
    regenerate: bool,
    /// What the last update said, or why it failed (`true`: an error).
    last: Option<(String, bool)>,
    /// The links the shown design kept in its file, while Manufacture has not opened its work
    /// yet: the design's tab and revision they were compared at, whether a body changed since,
    /// and the bodies linked ([`check_saved`]).
    saved: Option<((String, u64), bool, Vec<String>)>,
    /// The design (its tab) whose kept links Update all took while Manufacture had not opened
    /// them: they update when Manufacture opens them, whatever *Update automatically* says.
    saved_taken: Option<String>,
}

/// The body of `world` the link names: by name when its feature agrees, else the one body its
/// feature made (renamed since), else by name.
pub(crate) fn find<'a>(world: &'a solidcraft_engine::doc::ModelState, name: &str, feature: Option<u64>) -> Option<&'a ModelBody> {
    let named = world.body(name);
    if let (Some(b), Some(f)) = (named, feature)
        && b.feature == f
    {
        return Some(b);
    }
    if let Some(f) = feature {
        let mut made = world.bodies.iter().filter(|b| b.feature == f);
        if let (Some(one), None) = (made.next(), made.next()) {
            return Some(one);
        }
    }
    named
}

/// Body `name` (made by `feature`) of `session`'s design as CamCraft takes it, and its content
/// hash: the native record and each face's name and whether it is exact.
fn payload(session: &solidcraft_engine::Session, design: &str, name: &str, feature: Option<u64>) -> Result<(Vec<u8>, String, u64), String> {
    let world = crate::open_meshing::session_world(session);
    let b = find(&world, name, feature).ok_or_else(|| format!("the design has no body `{name}` any more"))?;
    let names = solidcraft_engine::doc::naming::face_names(b);
    let count = b.body.face_count();
    if names.len() != count {
        return Err(format!("body `{}` has {count} faces but {} names", b.name, names.len()));
    }
    let faces: Vec<Value> = (0..count)
        .map(|i| json!({"name": names[i], "verified": solidcraft_engine::doc::naming::face_name_exact(b, i)}))
        .collect();
    let native = solidcraft_kernel::encode_native_body(&b.body).map_err(|e| format!("body `{}`: {e}", b.name))?;
    let mut hash = Sha256::new();
    hash.update(name.as_bytes());
    hash.update([0]);
    hash.update(&native);
    for f in &faces {
        hash.update(f.to_string().as_bytes());
    }
    let hash = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    let header = json!({"design": design, "body": name, "faces": faces}).to_string();
    let mut bytes = Vec::with_capacity(native.len() + header.len() + 12);
    bytes.extend_from_slice(b"SCLINK01");
    bytes.extend_from_slice(&u32::try_from(header.len()).map_err(|_| "the face names are too long".to_owned())?.to_le_bytes());
    bytes.extend_from_slice(header.as_bytes());
    bytes.extend_from_slice(&native);
    Ok((bytes, hash, b.feature))
}

/// The open tab (as `documents::open_sessions` counts them) whose design has id `id`.
pub(crate) fn source(app: &SolveApp, id: &str) -> Option<usize> {
    crate::documents::open_sessions(app).iter().position(|s| crate::craft_link::design_id(s).as_deref() == Some(id))
}

/// The links to bodies of the shown design.
fn here<'a>(app: &'a SolveApp) -> impl Iterator<Item = &'a Link> + 'a {
    let id = crate::craft_link::design_id(&app.session);
    app.craft_workspaces.cam.links.iter().filter(move |l| id.as_deref() == Some(l.source_id.as_str()))
}

/// Take body `name` of the open design to Manufacture, linked: from the start page, a menu or a
/// script. While Manufacture machines other bodies, `join` says how this one joins them; without
/// it, `ask` asks on Manufacture's strip, else the send is refused, naming the choices. A refusal
/// leaves the design as it was.
pub(crate) fn send(app: &mut SolveApp, name: &str, join: Option<Join>, ask: bool) -> Result<Value, String> {
    let design = crate::documents::tab_name(app, &app.session);
    let feature = crate::open_meshing::session_world(&app.session).body(name).map(|b| b.feature);
    // Gathered before the id is made: a body that cannot be sent leaves the design as it was.
    payload(&app.session, &design, name, feature)?;
    let id = crate::craft_link::ensure_id(app)?;
    let same = |l: &Link| l.source_id == id && (l.body == name || (feature.is_some() && l.feature == feature));
    let others: Vec<&Link> = app.craft_workspaces.cam.links.iter().filter(|l| !same(l)).collect();
    let elsewhere = others.iter().any(|l| l.source_id != id);
    if !others.is_empty() && join.is_none_or(|j| elsewhere && j != Join::Replace) {
        let names: Vec<String> = others.iter().map(|l| l.body.clone()).collect();
        if !ask {
            let choices = if elsewhere { "join: \"replace\"" } else { "join: \"replace\", \"model\" or \"setup\"" };
            return Err(tr!("ui.cam_link.join_refused", bodies = &names.join(", "), choices = choices).to_owned());
        }
        app.craft_workspaces.cam.asking = Some(Asking { body: name.to_owned(), others: names, elsewhere });
        return Ok(json!({"body": name, "design_id": id, "asking": true}));
    }
    let (bytes, hash, feature) = payload(&app.session, &design, name, feature)?;
    let link = Link { source_id: id.clone(), design, path: app.session.path.clone(), body: name.to_owned(), feature: Some(feature), hash };
    // Out: every body of another design, and with Replace every other body.
    let join = join.unwrap_or(Join::Model);
    let (out, kept): (Vec<Link>, Vec<Link>) = std::mem::take(&mut app.craft_workspaces.cam.links)
        .into_iter()
        .filter(|l| !same(l))
        .partition(|l| l.source_id != id || join == Join::Replace);
    let removed: Vec<String> = out.iter().map(|l| l.body.clone()).collect();
    for body in &removed {
        app.craft_workspaces.hosts.machine(crate::craft_workspaces::hosts::Handover::Remove(body.clone()));
    }
    let setup = join == Join::Setup && !kept.is_empty();
    app.craft_workspaces.hosts.machine(crate::craft_workspaces::hosts::Handover::Model { name: name.to_owned(), bytes, setup });
    let state = &mut app.craft_workspaces.cam;
    state.links = kept;
    state.links.push(link);
    state.asking = None;
    state.checked = None;
    state.changed = false;
    state.last = None;
    let bodies: Vec<&str> = state.links.iter().map(|l| l.body.as_str()).collect();
    Ok(json!({"body": name, "design_id": id, "bodies": bodies, "removed": removed, "setup": setup}))
}

/// The links as the design keeps them in its file (`crate::craft_keep`, key `manufacture_link`):
/// one link as an object (as earlier files have it), several as a list; `None` without one.
pub(crate) fn kept(app: &SolveApp) -> Option<Value> {
    match app.craft_workspaces.cam.links.as_slice() {
        [] => None,
        [one] => serde_json::to_value(one).ok(),
        many => serde_json::to_value(many).ok(),
    }
}

/// The links a design kept, linked again: the bodies are compared with the design on the next
/// frame, as after any edit.
pub(crate) fn restore(app: &mut SolveApp, value: &Value) {
    let links = match value {
        Value::Array(_) => serde_json::from_value::<Vec<Link>>(value.clone()),
        _ => serde_json::from_value::<Link>(value.clone()).map(|l| vec![l]),
    };
    match links {
        Ok(links) => {
            let state = &mut app.craft_workspaces.cam;
            state.links = links;
            state.checked = None;
        }
        Err(e) => log::warn!("the design's Manufacture link does not read: {e}"),
    }
}

/// The links the shown design kept, read from its file.
fn kept_links(session: &solidcraft_engine::Session) -> Vec<Link> {
    let Some(value) = session.doc.metadata.get(crate::craft_keep::KEY).and_then(|v| v.get(crate::craft_keep::CAM_LINK)) else {
        return Vec::new();
    };
    let links = match value {
        Value::Array(_) => serde_json::from_value::<Vec<Link>>(value.clone()).unwrap_or_default(),
        _ => serde_json::from_value::<Link>(value.clone()).map(|l| vec![l]).unwrap_or_default(),
    };
    let id = crate::craft_link::design_id(session);
    links.into_iter().filter(|l| id.as_deref() == Some(l.source_id.as_str())).collect()
}

/// While Manufacture has not opened the shown design's work: compare the links it kept with the
/// design (once per revision), so Design's notice and the browser know at once that Manufacture
/// is out of date, as after an edit (P17).
fn check_saved(app: &mut SolveApp) {
    if here(app).next().is_some() {
        return;
    }
    let session = &app.session;
    let key = (session.document_id.clone(), session.revision);
    if app.craft_workspaces.cam.saved.as_ref().is_some_and(|(at, _, _)| *at == key) {
        return;
    }
    let links = kept_links(session);
    let design = crate::documents::tab_name(app, session);
    // A body gone does not count: Update cannot mend it.
    let changed = links.iter().any(|l| payload(session, &design, &l.body, l.feature).is_ok_and(|(_, hash, _)| hash != l.hash));
    let bodies = links.into_iter().map(|l| l.body).collect();
    app.craft_workspaces.cam.saved = Some((key, changed, bodies));
}

/// The shown design's kept links, while Manufacture has not opened them: whether one changed,
/// and the bodies.
fn saved_here(app: &SolveApp) -> Option<(bool, &[String])> {
    if here(app).next().is_some() {
        return None;
    }
    let ((at, _), changed, bodies) = app.craft_workspaces.cam.saved.as_ref()?;
    (*at == app.session.document_id).then_some((*changed, bodies.as_slice()))
}

/// Hand the linked bodies that changed over again from the design, as it is now.
fn update(app: &mut SolveApp) -> Result<(), String> {
    let links = app.craft_workspaces.cam.links.clone();
    let mut taken = Vec::new();
    for (i, link) in links.iter().enumerate() {
        let tab = source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
        let session = crate::documents::open_sessions(app)[tab];
        let (bytes, hash, feature) = payload(session, &link.design, &link.body, link.feature)?;
        if hash != link.hash {
            taken.push((i, bytes, hash, feature));
        }
    }
    for (i, bytes, hash, feature) in taken {
        let name = links[i].body.clone();
        app.craft_workspaces.hosts.machine(crate::craft_workspaces::hosts::Handover::Model { name, bytes, setup: false });
        if let Some(l) = app.craft_workspaces.cam.links.get_mut(i) {
            l.hash = hash;
            l.feature = Some(feature);
        }
    }
    let state = &mut app.craft_workspaces.cam;
    state.changed = false;
    state.checked = None;
    state.regenerate = true;
    Ok(())
}

/// Each Manufacture frame, before CamCraft draws: compare the linked body with the design, update
/// automatically, and generate the stale toolpaths after an update.
pub(crate) fn tick(app: &mut SolveApp) {
    // CamCraft's status bar is hidden here: what it would say shows as SolidCraft's own status
    // (a broken pick only on the strip, not twice).
    if let Some((text, alert)) = app.craft_workspaces.hosts.manufacture_shell().and_then(|shell| shell.host_take_status()) {
        app.set_localized_status(format!("{}: {text}", app.tr_label("Manufacture")), alert);
    }
    if app.craft_workspaces.cam.regenerate && !app.craft_workspaces.hosts.machine_pending() {
        app.craft_workspaces.cam.regenerate = false;
        if let Some(shell) = app.craft_workspaces.hosts.manufacture_shell() {
            let status = shell.host_status();
            let broken = shell.host_link_broken();
            if broken.is_empty() && shell.host_stale() > 0 {
                shell.host_regenerate();
            }
            app.craft_workspaces.cam.last = Some((status, false));
        }
    }
    check_saved(app);
    let Some(first) = app.craft_workspaces.cam.links.first().cloned() else { return };
    let tab = source(app, &first.source_id);
    app.craft_workspaces.cam.source_open = tab.is_some();
    let Some(tab) = tab else { return };
    let session = crate::documents::open_sessions(app)[tab];
    // The design's name as its tab shows it now (it was saved under a name since, or renamed).
    let named = crate::documents::tab_name(app, session);
    let key = (session.document_id.clone(), session.revision);
    let doc = key.0.clone();
    if app.craft_workspaces.cam.checked.as_ref() != Some(&key) {
        let (mut changed, mut gone) = (false, None);
        for link in app.craft_workspaces.cam.links.iter().filter(|l| l.source_id == first.source_id) {
            match payload(session, &link.design, &link.body, link.feature) {
                Ok((_, hash, _)) => changed |= hash != link.hash,
                Err(why) => {
                    changed = true;
                    gone = gone.or(Some(why));
                }
            }
        }
        let state = &mut app.craft_workspaces.cam;
        (state.changed, state.gone, state.checked) = (changed, gone, Some(key));
        for l in state.links.iter_mut().filter(|l| l.source_id == first.source_id) {
            l.design = named.clone();
        }
    }
    let state = &app.craft_workspaces.cam;
    // Update all took these links before Manufacture opened them.
    let taken = state.saved_taken.as_ref().is_some_and(|taken| *taken == doc);
    if taken && !state.changed {
        app.craft_workspaces.cam.saved_taken = None;
    }
    let state = &app.craft_workspaces.cam;
    if state.changed
        && state.gone.is_none()
        && (!state.manual || taken)
        && !state.regenerate
        && !app.craft_workspaces.hosts.machine_pending()
        && let Err(why) = update(app)
    {
        app.craft_workspaces.cam.last = Some((why, true));
    }
}

/// Manufacture is linked to a body of the shown design, and the design changed since the body
/// was taken (not counting a body gone, which Update cannot mend).
pub(crate) fn stale(app: &SolveApp) -> bool {
    let state = &app.craft_workspaces.cam;
    if let Some((changed, _)) = saved_here(app) {
        // The links the design kept, not opened yet: by the hash kept beside them.
        return changed && state.saved_taken.as_deref() != Some(app.session.document_id.as_str());
    }
    here(app).next().is_some() && state.changed && state.gone.is_none()
}

/// The linked body's name as the shown design has it now (it follows a rename), else as it was
/// linked.
fn current_name(app: &SolveApp, link: &Link) -> String {
    if crate::craft_link::design_id(&app.session).as_deref() == Some(link.source_id.as_str()) {
        let world = crate::open_meshing::session_world(&app.session);
        if let Some(b) = find(&world, &link.body, link.feature) {
            return b.name.clone();
        }
    }
    link.body.clone()
}

/// The linked bodies' names as the shown design has them now ("Post, Lid"); `None` without a
/// link.
pub(crate) fn linked_body(app: &SolveApp) -> Option<String> {
    let links = &app.craft_workspaces.cam.links;
    (!links.is_empty()).then(|| links.iter().map(|l| current_name(app, l)).collect::<Vec<_>>().join(", "))
}

/// The permanent id of the design the links are to, if there is one.
pub(crate) fn linked_design(app: &SolveApp) -> Option<String> {
    app.craft_workspaces.cam.links.first().map(|l| l.source_id.clone())
}

/// Update Manufacture's body from the design, from anywhere (Design's "out of date" notice).
pub(crate) fn update_stale(app: &mut SolveApp) -> Result<(), String> {
    if !stale(app) {
        return Ok(());
    }
    if saved_here(app).is_some() {
        // Taken when Manufacture opens the design's work.
        app.craft_workspaces.cam.saved_taken = Some(app.session.document_id.clone());
        return Ok(());
    }
    update(app)
}

/// The badge on body `body`'s browser row while Manufacture is linked to it (a warning badge
/// once the design changed since).
pub(crate) fn badge(app: &SolveApp, body: &str) -> Option<crate::ui_kit::IconBadge<'static>> {
    let state = &app.craft_workspaces.cam;
    let changed = match saved_here(app) {
        Some((changed, bodies)) => {
            bodies.iter().find(|b| *b == body)?;
            changed && state.saved_taken.as_deref() != Some(app.session.document_id.as_str())
        }
        None => {
            here(app).find(|l| l.body == body || current_name(app, l) == body)?;
            state.changed
        }
    };
    let t = solidcraft_theme::Tokens::get();
    let (fill, ink) = if changed { (t.warning, t.on_accent) } else { (t.selected_bg, t.accent) };
    Some(crate::ui_kit::IconBadge { glyph: "cam", fill, ink, outlined: false })
}

/// What the strip's buttons asked for.
enum Action {
    /// The answer to "Manufacture machines Post: add Lid how?" (`None`: Cancel).
    Join(Option<Join>),
    Update,
    Auto(bool),
    ShowInDesign,
    OpenDesign(String),
}

/// The strip under Manufacture: the link's state, its buttons and the broken picks. Returns the
/// rest of `ui`'s rect, for CamCraft.
pub(crate) fn strip(app: &mut SolveApp, ui: &mut egui::Ui) -> egui::Rect {
    let full = ui.max_rect();
    let asking = app.craft_workspaces.cam.asking.clone();
    let Some(link) = app.craft_workspaces.cam.links.first().cloned() else { return full };
    let bodies = linked_body(app).unwrap_or_default();
    let broken = app.craft_workspaces.hosts.manufacture_shell().map(|s| s.host_link_broken()).unwrap_or_default();
    let state = &app.craft_workspaces.cam;
    let t = solidcraft_theme::Tokens::get();
    let mut action = None;
    // At the bottom of the workspace, as Design's History strip.
    let (strip_rect, rest) = crate::craft_link::link_strip(ui, "cam_link_strip", |ui| {
        if let Some(asking) = &asking {
            ui.horizontal_wrapped(|ui| {
                let others = asking.others.join(", ");
                let text = if asking.elsewhere {
                    tr!("ui.cam_link.join_ask_elsewhere", bodies = &others, body = &asking.body)
                } else {
                    tr!("ui.cam_link.join_ask", bodies = &others, body = &asking.body)
                };
                ui.label(egui::RichText::new(text).color(t.text).strong());
                let replace = tr!("ui.cam_link.join_replace", bodies = &others);
                if published(crate::ui_kit::button(ui, replace, crate::ui_kit::Button::Normal), "join_replace").clicked() {
                    action = Some(Action::Join(Some(Join::Replace)));
                }
                if !asking.elsewhere {
                    if published(crate::ui_kit::button(ui, tr!("ui.cam_link.join_model"), crate::ui_kit::Button::Primary), "join_model").clicked() {
                        action = Some(Action::Join(Some(Join::Model)));
                    }
                    if published(crate::ui_kit::button(ui, tr!("ui.cam_link.join_setup"), crate::ui_kit::Button::Normal), "join_setup").clicked() {
                        action = Some(Action::Join(Some(Join::Setup)));
                    }
                }
                if published(crate::ui_kit::button(ui, tr!("ui.craft_link.cancel"), crate::ui_kit::Button::Normal), "join_cancel").clicked() {
                    action = Some(Action::Join(None));
                }
            });
        }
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
                ui.label(egui::RichText::new(tr!("ui.craft_link.changed")).color(t.warning).strong());
                if published(crate::ui_kit::button(ui, tr!("ui.craft_link.update"), crate::ui_kit::Button::Primary), "update").clicked() {
                    action = Some(Action::Update);
                }
            }
            let mut on = !state.manual;
            let auto = crate::ui_kit::checkbox(ui, tr!("ui.craft_link.auto"), &mut on);
            crate::scenario::publish_target("cam_link:auto", auto.rect);
            if auto.changed() {
                action = Some(Action::Auto(on));
            }
            if state.source_open
                && published(crate::ui_kit::button(ui, tr!("ui.craft_link.show_in_design"), crate::ui_kit::Button::Normal), "show_in_design").clicked()
            {
                action = Some(Action::ShowInDesign);
            }
        });
        if let Some((text, error)) = &state.last
            && (*error || broken.is_empty())
            && !text.is_empty()
        {
            ui.label(egui::RichText::new(text).color(if *error { t.error } else { t.text_dim }));
        }
        if !broken.is_empty() {
            ui.label(egui::RichText::new(tr!("ui.cam_link.broken_title")).color(t.error).strong());
        }
        for (operation, pick, why) in &broken {
            ui.label(egui::RichText::new(tr!("ui.cam_link.broken_row", operation = operation, pick = pick, why = why)).color(t.error));
        }
    });
    crate::scenario::publish_rect("cam_link:strip", strip_rect);
    if let Some(action) = action {
        let result = match action {
            Action::Join(join) => match (app.craft_workspaces.cam.asking.take(), join) {
                (Some(asking), Some(join)) => send(app, &asking.body, Some(join), false).map(drop),
                _ => Ok(()),
            },
            Action::Update => update(app),
            Action::Auto(on) => {
                app.craft_workspaces.cam.manual = !on;
                Ok(())
            }
            Action::ShowInDesign => show_in_design(app),
            Action::OpenDesign(path) => {
                app.open_path_async(&path);
                Ok(())
            }
        };
        if let Err(why) = result {
            app.craft_workspaces.cam.last = Some((why, true));
        }
    }
    rest
}

/// `response`, its rect published as `cam_link:<name>` for scripts and agents to click.
fn published(response: egui::Response, name: &str) -> egui::Response {
    crate::scenario::publish_target(&format!("cam_link:{name}"), response.rect);
    response
}

/// Show the linked body in Design: the design's tab, the body selected.
fn show_in_design(app: &mut SolveApp) -> Result<(), String> {
    let links = app.craft_workspaces.cam.links.clone();
    let link = links.first().ok_or_else(|| tr!("ui.cam_link.no_link").to_owned())?;
    let tab = source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
    let document = crate::documents::open_sessions(app)[tab].document_id.clone();
    crate::workspace::enter(app, "design")?;
    if app.session.document_id != document {
        app.run("document.activate", json!({"document_id": document}))?;
    }
    let world = crate::open_meshing::session_world(&app.session);
    let items: Vec<Value> = links.iter().filter_map(|l| find(&world, &l.body, l.feature)).map(|b| json!({"type": "body", "name": b.name})).collect();
    if items.is_empty() {
        return Err(format!("the design has no body `{}` any more", link.body));
    }
    app.run("select.set", json!({"items": items}))?;
    Ok(())
}

/// `manufacture.execute` (the control channel, so scripts and agents reach Manufacture as they
/// reach Design): `{tool, arguments}` is a CamCraft MCP tool call on Manufacture's document;
/// `{command: "link.status"}` the links, whether the design changed, and the broken picks;
/// `{command: "link", body, join?}` takes a body to Manufacture, linked (`join`: how it joins
/// the bodies Manufacture machines already); `{command: "answer", join?}` answers the strip's
/// question; `{command: "update"}` and
/// `{command: "auto", on}` are the strip's.
pub(crate) fn execute(app: &mut SolveApp, p: &Value) -> Result<Value, String> {
    match p.get("command").and_then(Value::as_str) {
        Some("link") => {
            let body = p.get("body").and_then(Value::as_str).ok_or("link takes body: a body of the open design")?.to_owned();
            let join = match p.get("join").and_then(Value::as_str) {
                Some(text) => Some(Join::parse(text).ok_or("join is \"replace\", \"model\" or \"setup\"")?),
                None => None,
            };
            return send(app, &body, join, false);
        }
        Some("answer") => {
            // The strip's question, answered: `join` ("replace", "model", "setup"), or none to cancel.
            let asking = app.craft_workspaces.cam.asking.take().ok_or("Manufacture asks nothing")?;
            return match p.get("join").and_then(Value::as_str).and_then(Join::parse) {
                Some(join) => send(app, &asking.body, Some(join), false),
                None => Ok(json!({"cancelled": asking.body})),
            };
        }
        Some("update") => return update(app).map(|()| json!({"updating": true})),
        Some("auto") => {
            app.craft_workspaces.cam.manual = !p.get("on").and_then(Value::as_bool).unwrap_or(true);
            return Ok(json!({"auto": !app.craft_workspaces.cam.manual}));
        }
        Some("regenerate") => {
            let shell = app.craft_workspaces.hosts.manufacture_shell().ok_or("Manufacture isn't made yet")?;
            shell.host_regenerate();
            return Ok(json!({"regenerating": true}));
        }
        Some("view") => {
            let shell = app.craft_workspaces.hosts.manufacture_shell().ok_or("Manufacture isn't made yet")?;
            if let Some(on) = p.get("all_paths").and_then(Value::as_bool) {
                shell.host_show_all_paths(on);
            }
            if p.get("frame").and_then(Value::as_bool) == Some(true) {
                shell.run_host("inspect.frame");
            }
            return Ok(json!({"view": true}));
        }
        Some("show_in_design") => return show_in_design(app).map(|()| json!({"shown": true})),
        Some("link.status") => {
            let broken = app.craft_workspaces.hosts.manufacture_shell().map(|s| s.host_link_broken()).unwrap_or_default();
            let status = app.craft_workspaces.hosts.manufacture_shell().map(|s| (s.host_status(), s.host_stale()));
            let state = &app.craft_workspaces.cam;
            return Ok(json!({
                "link": state.links.first().map(|l| json!({"design": l.design, "design_id": l.source_id, "body": l.body, "hash": l.hash})),
                "links": state.links.iter().map(|l| json!({"design": l.design, "design_id": l.source_id, "body": l.body, "hash": l.hash})).collect::<Vec<_>>(),
                "asking": state.asking.as_ref().map(|a| json!({"body": a.body, "others": a.others, "elsewhere": a.elsewhere})),
                "changed": state.changed,
                "source_open": state.source_open,
                "gone": state.gone,
                "auto": !state.manual,
                "last": state.last.as_ref().map(|l| &l.0),
                "status": status.as_ref().map(|s| &s.0),
                "stale": status.map(|s| s.1),
                "broken": broken.iter().map(|(o, p, w)| json!({"operation": o, "pick": p, "why": w})).collect::<Vec<_>>(),
                "buttons": crate::scenario::rects("cam_link:")
                    .into_iter()
                    .map(|(name, r)| (name, json!([r.center().x, r.center().y])))
                    .collect::<serde_json::Map<_, _>>(),
            }));
        }
        Some(other) => return Err(format!("manufacture.execute: unknown command `{other}`")),
        None => {}
    }
    let tool = p.get("tool").and_then(Value::as_str).ok_or("manufacture.execute takes tool (a CamCraft MCP tool) or command")?;
    let arguments = p.get("arguments").cloned().unwrap_or_else(|| json!({}));
    let shell = app.craft_workspaces.hosts.manufacture_shell().ok_or("Manufacture isn't made yet: show the Manufacture workspace first")?;
    // A pick the design's update broke blocks generating, as the window's Generate is blocked.
    if tool == "generate"
        && let Some(why) = shell.host_link_refusal(arguments.get("name").and_then(Value::as_str))
    {
        return Err(format!("generate: {why}"));
    }
    let line = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": arguments}}).to_string();
    let reply = shell.host_mcp(&line).ok_or("no answer")?;
    let reply: Value = serde_json::from_str(&reply).map_err(|e| e.to_string())?;
    if let Some(error) = reply.get("error") {
        return Err(error.to_string());
    }
    let result = reply.get("result").cloned().unwrap_or(Value::Null);
    if result.get("isError").and_then(Value::as_bool) == Some(true) {
        return Err(result["content"][0]["text"].as_str().unwrap_or("refused").to_owned());
    }
    // The tool's text answer, as JSON when it is.
    let text = result["content"][0]["text"].as_str().unwrap_or_default();
    Ok(serde_json::from_str(text).unwrap_or_else(|_| result.clone()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::scenario::Harness;

    /// An L bracket with a pocket in its base, named `Bracket`.
    fn bracket() -> Harness {
        let mut h = Harness::new();
        h.app.run("solid.box", json!({"length": 60, "width": 40, "height": 8, "corner": [0, 0, 0], "body_name": "Bracket"})).unwrap();
        h.app.run("solid.box", json!({"length": 8, "width": 40, "height": 10, "corner": [0, 0, 0], "operation": "join", "targets": ["Bracket"]})).unwrap();
        h.app.run("solid.box", json!({"length": 20, "width": 14, "height": 4, "corner": [28, 13, 4], "operation": "cut", "targets": ["Bracket"]})).unwrap();
        h.frames(2);
        h
    }

    #[test]
    fn camcraft_reads_the_body_and_every_face_name_and_the_hash_follows_the_body() {
        let mut h = bracket();
        let feature = crate::open_meshing::session_world(&h.app.session).body("Bracket").map(|b| b.feature);
        let (bytes, hash, _) = super::payload(&h.app.session, "Untitled", "Bracket", feature).expect("the bracket");
        let (mesh, _, faces) = blueprint_crafts::cam_geometry::solidcraft::parse(&bytes, 1_000_000, 0.05).expect("CamCraft reads it");
        let faces = faces.expect("with SolidCraft's face names");
        assert!(faces.tiles(mesh.len()), "the names cover every facet");
        let world = crate::open_meshing::session_world(&h.app.session);
        let names = solidcraft_engine::doc::naming::face_names(world.body("Bracket").expect("bracket"));
        let got: Vec<&str> = faces.names.iter().map(|n| n.name.as_str()).collect();
        assert_eq!(got, names.iter().map(String::as_str).collect::<Vec<_>>(), "SolidCraft's names, in face order");
        // Unchanged design: the same hash. A deeper pocket: another one, the names kept.
        let (_, again, _) = super::payload(&h.app.session, "Untitled", "Bracket", feature).expect("again");
        assert_eq!(hash, again);
        h.app.run("timeline.edit", json!({"feature": "Box3", "set": {"length": 26}})).unwrap();
        h.frames(2);
        let (_, edited, _) = super::payload(&h.app.session, "Untitled", "Bracket", feature).expect("edited");
        assert_ne!(hash, edited, "an edit to the body changes its hash");
    }
}
