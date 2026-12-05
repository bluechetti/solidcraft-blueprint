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

/// What the link is doing in this window.
#[derive(Default)]
pub(crate) struct State {
    link: Option<Link>,
    /// The source design's tab and revision the body was last compared at.
    checked: Option<(String, u64)>,
    /// The body differs from the design's now.
    changed: bool,
    /// The source design is open in a tab.
    source_open: bool,
    /// The body is gone from the design.
    gone: Option<String>,
    /// Wait for Update when the design changes (*Update automatically* off). Off by default:
    /// the update is quick, so the work follows the design by itself (docs/blueprint/shared-model.md).
    manual: bool,
    /// An update was handed over: generate the stale toolpaths once CamCraft took it.
    regenerate: bool,
    /// What the last update said, or why it failed (`true`: an error).
    last: Option<(String, bool)>,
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

/// Take body `name` of the open design to Manufacture, linked: from the start page, a menu or a
/// script. A refusal leaves the design as it was.
pub(crate) fn send(app: &mut SolveApp, name: &str) -> Result<Value, String> {
    let design = crate::documents::tab_name(app, &app.session);
    let feature = crate::open_meshing::session_world(&app.session).body(name).map(|b| b.feature);
    // Gathered before the id is made: a body that cannot be sent leaves the design as it was.
    payload(&app.session, &design, name, feature)?;
    let id = crate::craft_link::ensure_id(app)?;
    let (bytes, hash, feature) = payload(&app.session, &design, name, feature)?;
    let link = Link { source_id: id.clone(), design, path: app.session.path.clone(), body: name.to_owned(), feature: Some(feature), hash };
    app.craft_workspaces.hosts.machine(name, bytes);
    let state = &mut app.craft_workspaces.cam;
    state.link = Some(link);
    state.checked = None;
    state.changed = false;
    state.last = None;
    Ok(json!({"body": name, "design_id": id}))
}

/// The link as the design keeps it in its file (`crate::craft_keep`, key `manufacture_link`);
/// `None` without one.
pub(crate) fn kept(app: &SolveApp) -> Option<Value> {
    serde_json::to_value(app.craft_workspaces.cam.link.as_ref()?).ok()
}

/// The link a design kept, linked again: the body is compared with the design on Manufacture's
/// next frame, as after any edit.
pub(crate) fn restore(app: &mut SolveApp, value: &Value) {
    match serde_json::from_value::<Link>(value.clone()) {
        Ok(link) => {
            let state = &mut app.craft_workspaces.cam;
            state.link = Some(link);
            state.checked = None;
        }
        Err(e) => log::warn!("the design's Manufacture link does not read: {e}"),
    }
}

/// Hand the linked body over again from the design, as it is now.
fn update(app: &mut SolveApp) -> Result<(), String> {
    let Some(link) = app.craft_workspaces.cam.link.clone() else { return Ok(()) };
    let tab = source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
    let session = crate::documents::open_sessions(app)[tab];
    let (bytes, hash, feature) = payload(session, &link.design, &link.body, link.feature)?;
    app.craft_workspaces.hosts.machine(&link.body, bytes);
    let state = &mut app.craft_workspaces.cam;
    if let Some(l) = state.link.as_mut() {
        l.hash = hash;
        l.feature = Some(feature);
    }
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
    let Some(link) = app.craft_workspaces.cam.link.clone() else { return };
    let tab = source(app, &link.source_id);
    app.craft_workspaces.cam.source_open = tab.is_some();
    let Some(tab) = tab else { return };
    let session = crate::documents::open_sessions(app)[tab];
    // The design's name as its tab shows it now (it was saved under a name since, or renamed).
    let named = crate::documents::tab_name(app, session);
    let key = (session.document_id.clone(), session.revision);
    if app.craft_workspaces.cam.checked.as_ref() != Some(&key) {
        let (changed, gone) = match payload(session, &link.design, &link.body, link.feature) {
            Ok((_, hash, _)) => (hash != link.hash, None),
            Err(why) => (true, Some(why)),
        };
        let state = &mut app.craft_workspaces.cam;
        (state.changed, state.gone, state.checked) = (changed, gone, Some(key));
        if let Some(l) = state.link.as_mut() {
            l.design = named;
        }
    }
    let state = &app.craft_workspaces.cam;
    if state.changed
        && state.gone.is_none()
        && !state.manual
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
    state.link.as_ref().is_some_and(|l| crate::craft_link::design_id(&app.session).as_deref() == Some(l.source_id.as_str()))
        && state.changed
        && state.gone.is_none()
}

/// The permanent id of the design the link is to, if there is one.
pub(crate) fn linked_design(app: &SolveApp) -> Option<String> {
    app.craft_workspaces.cam.link.as_ref().map(|l| l.source_id.clone())
}

/// Update Manufacture's body from the design, from anywhere (Design's "out of date" notice).
pub(crate) fn update_stale(app: &mut SolveApp) -> Result<(), String> {
    if !stale(app) {
        return Ok(());
    }
    update(app)
}

/// The badge on body `body`'s browser row while Manufacture is linked to it (a warning badge
/// once the design changed since).
pub(crate) fn badge(app: &SolveApp, body: &str) -> Option<crate::ui_kit::IconBadge<'static>> {
    let state = &app.craft_workspaces.cam;
    let link = state.link.as_ref()?;
    if crate::craft_link::design_id(&app.session).as_deref() != Some(link.source_id.as_str()) || link.body != body {
        return None;
    }
    let t = solidcraft_theme::Tokens::get();
    let (fill, ink) = if state.changed { (t.warning, t.on_accent) } else { (t.selected_bg, t.accent) };
    Some(crate::ui_kit::IconBadge { glyph: "cam", fill, ink, outlined: false })
}

/// What the strip's buttons asked for.
enum Action {
    Update,
    Auto(bool),
    ShowInDesign,
    OpenDesign(String),
}

/// The strip under Manufacture: the link's state, its buttons and the broken picks. Returns the
/// rest of `ui`'s rect, for CamCraft.
pub(crate) fn strip(app: &mut SolveApp, ui: &mut egui::Ui) -> egui::Rect {
    let full = ui.max_rect();
    let Some(link) = app.craft_workspaces.cam.link.clone() else { return full };
    let broken = app.craft_workspaces.hosts.manufacture_shell().map(|s| s.host_link_broken()).unwrap_or_default();
    let state = &app.craft_workspaces.cam;
    let t = solidcraft_theme::Tokens::get();
    let mut action = None;
    // At the bottom of the workspace, as Design's History strip.
    let (strip_rect, rest) = crate::craft_link::link_strip(ui, "cam_link_strip", |ui| {
        ui.horizontal(|ui| {
            let (icon, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            crate::icons::paint_icon(ui.painter(), icon, "link", 1.0);
            ui.label(egui::RichText::new(tr!("ui.craft_link.linked", bodies = &link.body, design = &link.design)).color(t.text));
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
    let link = app.craft_workspaces.cam.link.clone().ok_or_else(|| tr!("ui.cam_link.no_link").to_owned())?;
    let tab = source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
    let document = crate::documents::open_sessions(app)[tab].document_id.clone();
    crate::workspace::enter(app, "design")?;
    if app.session.document_id != document {
        app.run("document.activate", json!({"document_id": document}))?;
    }
    let world = crate::open_meshing::session_world(&app.session);
    let name = find(&world, &link.body, link.feature).map(|b| b.name.clone()).ok_or_else(|| format!("the design has no body `{}` any more", link.body))?;
    app.run("select.set", json!({"items": [{"type": "body", "name": name}]}))?;
    Ok(())
}

/// `manufacture.execute` (the control channel, so scripts and agents reach Manufacture as they
/// reach Design): `{tool, arguments}` is a CamCraft MCP tool call on Manufacture's document;
/// `{command: "link.status"}` the link, whether the design changed, and the broken picks;
/// `{command: "link", body}` takes a body to Manufacture, linked; `{command: "update"}` and
/// `{command: "auto", on}` are the strip's.
pub(crate) fn execute(app: &mut SolveApp, p: &Value) -> Result<Value, String> {
    match p.get("command").and_then(Value::as_str) {
        Some("link") => {
            let body = p.get("body").and_then(Value::as_str).ok_or("link takes body: a body of the open design")?.to_owned();
            return send(app, &body);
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
                "link": state.link.as_ref().map(|l| json!({"design": l.design, "design_id": l.source_id, "body": l.body, "hash": l.hash})),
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
