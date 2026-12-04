//! BluePrint Edition: the live link between Design and Electronics (docs/blueprint/shared-model.md).
//!
//! **Make Board from Face** on a flat face of a design body hands the face's loops (its outer
//! loop and any holes, in the face's own plane) to PCBCraft as the board outline: a new board
//! when none is open, else the open board's Board Outline drawings replaced. The link keeps the
//! face by its persistent name, so it follows the face through edits as Manufacture's picks do.
//!
//! While Electronics is shown the face is compared with the design whenever the design's
//! revision moves ([`tick`]): a different outline shows "Design changed" on the strip ([`strip`])
//! and Update (or *Update automatically*) hands the outline over again. A face that is gone, or
//! no longer flat, is named on the strip and blocks Update and Send to Design.
//!
//! **Send Board to Design** builds the board back in the design as a body `Board`: a sketch on
//! the face's plane with the board outline, extruded by the board's thickness away from the
//! face, and a box per placed part (its body outline, at its package's typical height) on the
//! side it is placed. Sent again (or after an update, once it was sent), the board's sketches
//! are deleted first, so the body is rebuilt in place. Each send is one undo step.
//!
//! The link is kept in the design's file with Electronics' board (`crate::craft_keep`).

use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use crate::SolveApp;

/// The link: the design (its permanent id, its name and path when made), the body and the face
/// (its persistent name), the outline's hash when handed over, and the board as sent back.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Link {
    source_id: String,
    design: String,
    path: Option<String>,
    body: String,
    feature: Option<u64>,
    face: String,
    hash: String,
    #[serde(default)]
    placed: Option<Placed>,
}

/// The board as sent to Design: the sketches that make it (deleted to rebuild it) and its body.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Placed {
    sketches: Vec<Value>,
    body: String,
}

/// What the link is doing in this window.
#[derive(Default)]
pub(crate) struct State {
    link: Option<Link>,
    /// The source design's tab and revision the face was last compared at.
    checked: Option<(String, u64)>,
    /// The face's outline differs from the board's.
    changed: bool,
    /// The source design is open in a tab.
    source_open: bool,
    /// Why the face can't be followed (gone, or not flat).
    gone: Option<String>,
    /// Update by itself when the design changes.
    auto: bool,
    /// An outline to hand to PCBCraft on Electronics' next frame.
    pending: Option<Vec<Vec<[f64; 2]>>>,
    /// Send the board to Design again once the pending outline is on the board.
    resend: bool,
    /// What the last action said, or why it failed (`true`: an error).
    last: Option<(String, bool)>,
}

/// A face's outline in its own plane: the loops in mm (outer first) and the plane's frame.
struct Outline {
    loops: Vec<Vec<[f64; 2]>>,
    origin: [f64; 3],
    x: [f64; 3],
    y: [f64; 3],
    hash: String,
    feature: u64,
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: [f64; 3]) -> Option<[f64; 3]> {
    let l = dot(a, a).sqrt();
    (l > 1e-12).then(|| [a[0] / l, a[1] / l, a[2] / l])
}

/// The board's frame on a face's plane (its origin, x and y; the normal is x × y, out of the
/// material): the world's origin and X axis seen on the plane (its Y axis on a plane facing X), so
/// a board on a level face has the design's own x and y.
fn frame(o: [f64; 3], px: [f64; 3], py: [f64; 3]) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
    let n = unit(cross(unit(px)?, py))?;
    let on = |a: [f64; 3]| {
        let k = dot(a, n);
        [a[0] - n[0] * k, a[1] - n[1] * k, a[2] - n[2] * k]
    };
    let x = unit(on([1.0, 0.0, 0.0])).filter(|_| dot([1.0, 0.0, 0.0], n).abs() < 0.9).or_else(|| unit(on([0.0, 1.0, 0.0])))?;
    let k = dot(o, n);
    Some(([n[0] * k, n[1] * k, n[2] * k], x, cross(n, x)))
}

/// `points` without repeats and without the points in the middle of a straight run.
fn simplify(points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let mut out: Vec<[f64; 2]> = Vec::new();
    for p in points {
        if out.last().is_some_and(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 1e-6) {
            continue;
        }
        out.push(p);
    }
    while out.len() > 1 && (out[0][0] - out[out.len() - 1][0]).hypot(out[0][1] - out[out.len() - 1][1]) < 1e-6 {
        out.pop();
    }
    let mut changed = true;
    while changed && out.len() > 3 {
        changed = false;
        let n = out.len();
        for i in 0..n {
            let (a, b, c) = (out[(i + n - 1) % n], out[i], out[(i + 1) % n]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            let span = (c[0] - a[0]).hypot(c[1] - a[1]);
            if area.abs() <= 1e-7 * span.max(1.0) {
                out.remove(i);
                changed = true;
                break;
            }
        }
    }
    out
}

/// Face `face` (by persistent name) of body `body` of `session`'s design, as the board takes it.
fn outline(session: &solidcraft_engine::Session, body: &str, feature: Option<u64>, face: &str) -> Result<Outline, String> {
    let world = crate::open_meshing::session_world(session);
    let b = crate::cam_link::find(&world, body, feature).ok_or_else(|| tr!("ui.pcb_link.body_gone", body = body))?;
    let names = solidcraft_engine::doc::naming::face_names(b);
    let index = names.iter().position(|n| n == face).ok_or_else(|| tr!("ui.pcb_link.face_gone", face = face, body = &b.name))?;
    let plane = b.body.planar_face(index).ok_or_else(|| tr!("ui.pcb_link.face_not_flat", face = face, body = &b.name))?;
    let v = |p: &solidcore_record::Vec3| [p.x, p.y, p.z];
    let (origin, x, y) = frame(v(&plane.origin), v(&plane.x), v(&plane.y)).ok_or("the face's plane has no direction")?;
    let loops: Vec<Vec<[f64; 2]>> = solidcraft_engine::kernel::face_outline(&b.body, index)
        .iter()
        .map(|l| simplify(l.iter().map(|p| [dot(sub(v(p), origin), x), dot(sub(v(p), origin), y)]).collect()))
        .filter(|l| l.len() >= 3)
        .collect();
    if loops.is_empty() {
        return Err(tr!("ui.pcb_link.face_not_flat", face = face, body = &b.name));
    }
    let mut hash = Sha256::new();
    let round = |f: f64| format!("{:.4}", f + 0.0);
    for f in origin.iter().chain(&x).chain(&y) {
        hash.update(round(*f).as_bytes());
    }
    for l in &loops {
        hash.update(b"|");
        for p in l {
            hash.update(format!("{},{};", round(p[0]), round(p[1])).as_bytes());
        }
    }
    let hash = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Ok(Outline { loops, origin, x, y, hash, feature: b.feature })
}

/// The persistent name of face `index` of body `body` of the shown design.
fn face_name(app: &SolveApp, body: &str, index: usize) -> Result<String, String> {
    let world = crate::open_meshing::session_world(&app.session);
    let b = world.body(body).ok_or_else(|| tr!("ui.pcb_link.body_gone", body = body))?;
    solidcraft_engine::doc::naming::face_names(b).get(index).cloned().ok_or_else(|| format!("body `{body}` has no face {index}"))
}

/// The face of `body` that point `at` lies on (a flat face, within 1 µm of its plane and inside
/// its outer loop).
fn face_at(app: &SolveApp, body: &str, at: [f64; 3]) -> Result<usize, String> {
    let world = crate::open_meshing::session_world(&app.session);
    let b = world.body(body).ok_or_else(|| tr!("ui.pcb_link.body_gone", body = body))?;
    for index in 0..b.body.face_count() {
        let Some(plane) = b.body.planar_face(index) else { continue };
        let v = |p: &solidcore_record::Vec3| [p.x, p.y, p.z];
        let Some((o, x, y)) = frame(v(&plane.origin), v(&plane.x), v(&plane.y)) else { continue };
        if dot(sub(at, o), cross(x, y)).abs() > 1e-3 {
            continue;
        }
        let p = [dot(sub(at, o), x), dot(sub(at, o), y)];
        let loops = solidcraft_engine::kernel::face_outline(&b.body, index);
        let Some(outer) = loops.first() else { continue };
        let poly: Vec<[f64; 2]> = outer.iter().map(|q| [dot(sub(v(q), o), x), dot(sub(v(q), o), y)]).collect();
        let mut inside = false;
        for i in 0..poly.len() {
            let (a, c) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a[1] > p[1]) != (c[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) * (c[0] - a[0]) / (c[1] - a[1]) {
                inside = !inside;
            }
        }
        if inside {
            return Ok(index);
        }
    }
    Err(format!("no flat face of `{body}` at {at:?}"))
}

/// Make the board from face `index` of body `body` of the shown design, linked: Electronics
/// takes its outline and is shown.
pub(crate) fn board_from_face(app: &mut SolveApp, body: &str, index: usize) -> Result<Value, String> {
    let face = face_name(app, body, index)?;
    let design = crate::documents::tab_name(app, &app.session);
    let feature = crate::open_meshing::session_world(&app.session).body(body).map(|b| b.feature);
    // Read before the id is made: a face that can't be a board leaves the design as it was.
    outline(&app.session, body, feature, &face)?;
    let id = crate::craft_link::ensure_id(app)?;
    let out = outline(&app.session, body, feature, &face)?;
    let placed = app.craft_workspaces.pcb.link.as_ref().filter(|l| l.source_id == id).and_then(|l| l.placed.clone());
    let link = Link { source_id: id.clone(), design, path: app.session.path.clone(), body: body.to_owned(), feature: Some(out.feature), face: face.clone(), hash: out.hash, placed };
    let loops = out.loops.len();
    let state = &mut app.craft_workspaces.pcb;
    state.link = Some(link);
    state.pending = Some(out.loops);
    state.checked = None;
    state.changed = false;
    state.gone = None;
    state.last = None;
    crate::craft_keep::claim(app);
    crate::workspace::enter(app, crate::craft_workspaces::Craft::Electronics.id())?;
    Ok(json!({"body": body, "face": face, "loops": loops, "design_id": id}))
}

/// A board outline waits for Electronics (SolidCraft's start page then stands aside for it).
pub(crate) fn pending(app: &SolveApp) -> bool {
    app.craft_workspaces.pcb.pending.is_some()
}

/// The link as the design keeps it in its file (`crate::craft_keep`, key `electronics_link`).
pub(crate) fn kept(app: &SolveApp) -> Option<Value> {
    serde_json::to_value(app.craft_workspaces.pcb.link.as_ref()?).ok()
}

/// The link a design kept, linked again: compared with the design on Electronics' next frame.
pub(crate) fn restore(app: &mut SolveApp, value: &Value) {
    match serde_json::from_value::<Link>(value.clone()) {
        Ok(link) => {
            let state = &mut app.craft_workspaces.pcb;
            state.link = Some(link);
            state.checked = None;
        }
        Err(e) => log::warn!("the design's Electronics link does not read: {e}"),
    }
}

/// Hand the face's outline over again, as it is now; the board in Design follows once it was sent.
fn update(app: &mut SolveApp) -> Result<(), String> {
    let link = app.craft_workspaces.pcb.link.clone().ok_or_else(|| tr!("ui.pcb_link.no_link").to_owned())?;
    let tab = crate::cam_link::source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
    let session = crate::documents::open_sessions(app)[tab];
    let out = outline(session, &link.body, link.feature, &link.face)?;
    let state = &mut app.craft_workspaces.pcb;
    if let Some(l) = state.link.as_mut() {
        l.hash = out.hash;
        l.feature = Some(out.feature);
    }
    state.pending = Some(out.loops);
    state.resend = link.placed.is_some();
    state.changed = false;
    state.checked = None;
    Ok(())
}

/// Build the board in the design as a body, on the linked face, rebuilding the one sent before.
/// `show`: go to Design with the board selected.
fn send_to_design(app: &mut SolveApp, show: bool) -> Result<Value, String> {
    let link = app.craft_workspaces.pcb.link.clone().ok_or_else(|| tr!("ui.pcb_link.no_link").to_owned())?;
    if let Some(gone) = app.craft_workspaces.pcb.gone.clone() {
        return Err(tr!("ui.pcb_link.blocked", why = &gone));
    }
    let board = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?.host_board()?;
    if crate::craft_link::design_id(&app.session).as_deref() != Some(link.source_id.as_str()) {
        let tab = crate::cam_link::source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
        let document = crate::documents::open_sessions(app)[tab].document_id.clone();
        app.run("document.activate", json!({"document_id": document}))?;
    }
    let out = outline(&app.session, &link.body, link.feature, &link.face).map_err(|why| tr!("ui.pcb_link.blocked", why = &why))?;
    let plane = json!({"origin": out.origin, "x_dir": out.x, "y_dir": out.y});
    let t = board.thickness_mm;
    let mut cmds: Vec<(String, Value)> = Vec::new();
    if let Some(placed) = &link.placed {
        let here: Vec<Value> = placed
            .sketches
            .iter()
            .filter(|s| match s {
                Value::Number(n) => n.as_u64().is_some_and(|id| app.session.doc.feature(id).is_some()),
                Value::String(name) => app.session.doc.find_feature(name).is_some(),
                _ => false,
            })
            .cloned()
            .collect();
        if !here.is_empty() {
            cmds.push(("timeline.delete".into(), json!({"features": here})));
        }
    }
    cmds.push(("sketch.create".into(), json!({"plane": plane, "name": "Board outline"})));
    for l in &board.outline {
        cmds.push(("sketch.line".into(), json!({"points": l, "closed": true})));
    }
    cmds.push(("sketch.finish".into(), json!({})));
    cmds.push(("solid.extrude".into(), json!({"distance": t, "operation": "new", "name": "Board", "body_name": "Board"})));
    if !board.parts.is_empty() {
        cmds.push(("sketch.create".into(), json!({"plane": plane, "name": "Board parts"})));
        for p in &board.parts {
            let r = [[p.min[0], p.min[1]], [p.max[0], p.min[1]], [p.max[0], p.max[1]], [p.min[0], p.max[1]]];
            cmds.push(("sketch.line".into(), json!({"points": r, "closed": true})));
        }
        cmds.push(("sketch.finish".into(), json!({})));
    }
    for p in &board.parts {
        let centre = [(p.min[0] + p.max[0]) / 2.0, (p.min[1] + p.max[1]) / 2.0];
        let mut e = json!({"profiles": [{"point": centre}], "distance": p.height_mm, "operation": "join", "targets": ["Board"], "name": format!("Part {}", p.reference)});
        if p.bottom {
            e["direction"] = json!("negative");
        } else {
            e["start_offset"] = json!(t);
        }
        cmds.push(("solid.extrude".into(), e));
    }
    let mut prepared = app.session.scratch().compute_commands(&cmds, None).map_err(|e| e.to_string())?;
    prepared.coalesce_undo("Board from Electronics");
    let replies = app.session.accept_commands(prepared).map_err(|e| e.to_string())?;
    app.big_operation = true;
    let mut sketches = Vec::new();
    let mut body = "Board".to_owned();
    let mut first_extrude = true;
    for (id, reply) in replies {
        if id == "sketch.create" {
            sketches.push(reply.get("sketch").or_else(|| reply.get("id")).or_else(|| reply.get("feature")).cloned().unwrap_or(Value::Null));
        }
        // The board's own extrude names its body; the parts' join it.
        if id == "solid.extrude"
            && std::mem::take(&mut first_extrude)
            && let Some(name) = reply.get("created_bodies").and_then(|b| b.get(0)).and_then(Value::as_str)
        {
            body = name.to_owned();
        }
        app.command_completed(&id, Ok(reply))?;
    }
    sketches.retain(|s| !s.is_null());
    if let Some(l) = app.craft_workspaces.pcb.link.as_mut() {
        l.placed = Some(Placed { sketches, body: body.clone() });
    }
    let said = tr!("ui.pcb_link.sent", body = &body, parts = &board.parts.len().to_string());
    app.craft_workspaces.pcb.last = Some((said, false));
    if show {
        crate::workspace::enter(app, "design")?;
        app.run("select.set", json!({"items": [{"type": "body", "name": body}]}))?;
    }
    Ok(json!({"body": body, "thickness": t, "parts": board.parts.len()}))
}

/// Each Electronics frame, before PCBCraft draws: hand a pending outline over, compare the face
/// with the design, and update automatically.
pub(crate) fn tick(app: &mut SolveApp, ctx: &egui::Context) {
    if let Some(loops) = app.craft_workspaces.pcb.pending.clone()
        && let Some(pcb) = app.craft_workspaces.hosts.electronics_app()
    {
        let result = pcb.host_board_outline(ctx, &loops);
        let state = &mut app.craft_workspaces.pcb;
        state.pending = None;
        match result {
            Ok(said) => {
                state.last = Some((said, false));
                if std::mem::take(&mut state.resend)
                    && let Err(why) = send_to_design(app, false)
                {
                    app.craft_workspaces.pcb.last = Some((why, true));
                }
            }
            Err(why) => {
                state.resend = false;
                state.last = Some((why, true));
            }
        }
    }
    let Some(link) = app.craft_workspaces.pcb.link.clone() else { return };
    let tab = crate::cam_link::source(app, &link.source_id);
    app.craft_workspaces.pcb.source_open = tab.is_some();
    let Some(tab) = tab else { return };
    let session = crate::documents::open_sessions(app)[tab];
    // The design's name as its tab shows it now (it was saved under a name since, or renamed).
    let named = crate::documents::tab_name(app, session);
    let key = (session.document_id.clone(), session.revision);
    if app.craft_workspaces.pcb.checked.as_ref() != Some(&key) {
        let (changed, gone) = match outline(session, &link.body, link.feature, &link.face) {
            Ok(out) => (out.hash != link.hash, None),
            Err(why) => (true, Some(why)),
        };
        let state = &mut app.craft_workspaces.pcb;
        (state.changed, state.gone, state.checked) = (changed, gone, Some(key));
        if let Some(l) = state.link.as_mut() {
            l.design = named;
        }
    }
    let state = &app.craft_workspaces.pcb;
    if state.changed
        && state.gone.is_none()
        && state.auto
        && state.pending.is_none()
        && let Err(why) = update(app)
    {
        app.craft_workspaces.pcb.last = Some((why, true));
    }
}

/// The badge on body `body`'s browser row while Electronics is linked to one of its faces, or
/// on the board sent back (a warning badge once the design changed since).
pub(crate) fn badge(app: &SolveApp, body: &str) -> Option<crate::ui_kit::IconBadge<'static>> {
    let state = &app.craft_workspaces.pcb;
    let link = state.link.as_ref()?;
    if crate::craft_link::design_id(&app.session).as_deref() != Some(link.source_id.as_str()) {
        return None;
    }
    let board = link.placed.as_ref().is_some_and(|p| p.body == body);
    if link.body != body && !board {
        return None;
    }
    let t = solidcraft_theme::Tokens::get();
    let (fill, ink) = if state.changed || state.gone.is_some() { (t.warning, t.on_accent) } else { (t.selected_bg, t.accent) };
    Some(crate::ui_kit::IconBadge { glyph: crate::craft_workspaces::Craft::Electronics.icon(), fill, ink, outlined: false })
}

/// What the strip's buttons asked for.
enum Action {
    Update,
    Auto(bool),
    Send,
    ShowInDesign,
    OpenDesign(String),
}

/// The strip under Electronics: the link's state and its buttons. Returns the rest of `ui`'s
/// rect, for PCBCraft.
pub(crate) fn strip(app: &mut SolveApp, ui: &mut egui::Ui) -> egui::Rect {
    let full = ui.max_rect();
    let Some(link) = app.craft_workspaces.pcb.link.clone() else { return full };
    let state = &app.craft_workspaces.pcb;
    let t = solidcraft_theme::Tokens::get();
    let mut action = None;
    let kept = egui::Id::unique("pcb_link_strip_height");
    let before = ui.ctx().data(|d| d.get_temp::<f32>(kept)).unwrap_or(0.0).clamp(0.0, full.height());
    let place = egui::Rect::from_min_max(egui::pos2(full.left(), full.bottom() - before), egui::pos2(full.right(), full.bottom() + full.height()));
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("pcb_link_strip").max_rect(place));
    child.set_clip_rect(ui.clip_rect().intersect(full));
    let frame = egui::Frame::new().fill(t.panel).inner_margin(egui::Margin::symmetric(t.space_12 as i8, t.space_6 as i8));
    let shown = frame.show(&mut child, |ui| {
        ui.set_width(full.width() - 2.0 * t.space_12);
        ui.horizontal(|ui| {
            let (icon, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            crate::icons::paint_icon(ui.painter(), icon, "link", 1.0);
            ui.label(egui::RichText::new(tr!("ui.pcb_link.linked", body = &link.body, design = &link.design)).color(t.text));
            if !state.source_open {
                ui.label(egui::RichText::new(tr!("ui.craft_link.not_open", design = &link.design)).color(t.warning));
                if let Some(path) = &link.path
                    && crate::ui_kit::button(ui, tr!("ui.craft_link.open_design"), crate::ui_kit::Button::Normal).clicked()
                {
                    action = Some(Action::OpenDesign(path.clone()));
                }
            } else if state.gone.is_some() {
                ui.label(egui::RichText::new(tr!("ui.pcb_link.broken_title")).color(t.error).strong());
            } else if state.changed {
                ui.label(egui::RichText::new(tr!("ui.craft_link.changed")).color(t.warning).strong());
                if published(crate::ui_kit::button(ui, tr!("ui.craft_link.update"), crate::ui_kit::Button::Primary), "update").clicked() {
                    action = Some(Action::Update);
                }
            }
            let mut on = state.auto;
            let auto = crate::ui_kit::checkbox(ui, tr!("ui.craft_link.auto"), &mut on);
            crate::scenario::publish_target("pcb_link:auto", auto.rect);
            if auto.changed() {
                action = Some(Action::Auto(on));
            }
            if state.source_open {
                let send = ui.add_enabled_ui(state.gone.is_none(), |ui| crate::ui_kit::button(ui, tr!("ui.pcb_link.send"), crate::ui_kit::Button::Normal)).inner;
                if published(send, "send").clicked() {
                    action = Some(Action::Send);
                }
                if published(crate::ui_kit::button(ui, tr!("ui.craft_link.show_in_design"), crate::ui_kit::Button::Normal), "show_in_design").clicked() {
                    action = Some(Action::ShowInDesign);
                }
            }
        });
        // A broken link is said once, here: what is gone, and that it blocks Update and Send.
        if let Some(gone) = &state.gone {
            ui.label(egui::RichText::new(tr!("ui.pcb_link.blocked", why = gone)).color(t.error));
        } else if let Some((text, error)) = &state.last
            && !text.is_empty()
        {
            ui.label(egui::RichText::new(text).color(if *error { t.error } else { t.text_dim }));
        }
    });
    let used = shown.response.rect;
    if (used.height() - before).abs() > 0.5 {
        ui.ctx().data_mut(|d| d.insert_temp(kept, used.height()));
        ui.ctx().request_repaint();
    }
    crate::scenario::publish_rect("pcb_link:strip", used.intersect(full));
    if let Some(action) = action {
        let result = match action {
            Action::Update => update(app),
            Action::Auto(on) => {
                app.craft_workspaces.pcb.auto = on;
                Ok(())
            }
            Action::Send => send_to_design(app, true).map(drop),
            Action::ShowInDesign => show_in_design(app),
            Action::OpenDesign(path) => {
                app.open_path_async(&path);
                Ok(())
            }
        };
        if let Err(why) = result {
            app.craft_workspaces.pcb.last = Some((why, true));
        }
    }
    egui::Rect::from_min_max(full.min, egui::pos2(full.right(), (full.bottom() - used.height()).max(full.top())))
}

/// `response`, its rect published as `pcb_link:<name>` for scripts and agents to click.
fn published(response: egui::Response, name: &str) -> egui::Response {
    crate::scenario::publish_target(&format!("pcb_link:{name}"), response.rect);
    response
}

/// Show the linked body in Design (the board, once it was sent), selected.
fn show_in_design(app: &mut SolveApp) -> Result<(), String> {
    let link = app.craft_workspaces.pcb.link.clone().ok_or_else(|| tr!("ui.pcb_link.no_link").to_owned())?;
    let tab = crate::cam_link::source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
    let document = crate::documents::open_sessions(app)[tab].document_id.clone();
    crate::workspace::enter(app, "design")?;
    if app.session.document_id != document {
        app.run("document.activate", json!({"document_id": document}))?;
    }
    let world = crate::open_meshing::session_world(&app.session);
    let name = match link.placed.as_ref().filter(|p| world.body(&p.body).is_some()) {
        Some(p) => p.body.clone(),
        None => crate::cam_link::find(&world, &link.body, link.feature).map(|b| b.name.clone()).ok_or_else(|| tr!("ui.pcb_link.body_gone", body = &link.body))?,
    };
    app.run("select.set", json!({"items": [{"type": "body", "name": name}]}))?;
    Ok(())
}

/// The face menu's Make Board from Face, for a flat face of a body.
pub(crate) fn menu_item(body: &str, index: usize) -> crate::ui_kit::Item {
    crate::context_menu::act("ui.boardFromFace", "Make Board from Face", crate::craft_workspaces::Craft::Electronics.icon())
        .with(json!({"body": body, "index": index}))
}

/// The face menu's Make Board from Face, run: errors go to the status line.
pub(crate) fn board_from_face_interactive(app: &mut SolveApp, p: &Value) {
    let body = p.get("body").and_then(Value::as_str).unwrap_or_default().to_owned();
    let index = p.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
    if let Err(why) = board_from_face(app, &body, index) {
        app.set_status(why, true);
    }
}

/// `electronics.execute` (the control channel): `{command: "board_from_face", body, face?:
/// index, at?: [x,y,z]}` makes the board from a flat face, linked; `update`, `auto {on}`, `send`
/// (the board back to Design), `show_in_design` and `link.status` are the strip's; `{command:
/// "pcb", id, params}` runs a PCBCraft project command on the board (its `expected_revision`
/// filled in).
pub(crate) fn execute(app: &mut SolveApp, p: &Value) -> Result<Value, String> {
    match p.get("command").and_then(Value::as_str) {
        Some("board_from_face") => {
            let body = p.get("body").and_then(Value::as_str).ok_or("board_from_face takes body: a body of the open design")?.to_owned();
            let index = match (p.get("face").and_then(Value::as_u64), p.get("at")) {
                (Some(i), _) => i as usize,
                (None, Some(at)) => {
                    let at: [f64; 3] = serde_json::from_value(at.clone()).map_err(|e| format!("at: {e}"))?;
                    face_at(app, &body, at)?
                }
                (None, None) => return Err("board_from_face takes face (an index) or at ([x,y,z] on the face)".into()),
            };
            board_from_face(app, &body, index)
        }
        Some("update") => update(app).map(|()| json!({"updating": true})),
        Some("auto") => {
            app.craft_workspaces.pcb.auto = p.get("on").and_then(Value::as_bool).unwrap_or(true);
            Ok(json!({"auto": app.craft_workspaces.pcb.auto}))
        }
        Some("send") => send_to_design(app, p.get("show").and_then(Value::as_bool).unwrap_or(true)),
        Some("show_in_design") => show_in_design(app).map(|()| json!({"shown": true})),
        Some("pcb") => {
            let id = p.get("id").and_then(Value::as_str).ok_or("pcb takes id: a PCBCraft command")?.to_owned();
            let params = p.get("params").cloned().unwrap_or_else(|| json!({}));
            let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet: show the Electronics workspace first")?;
            pcb.host_apply(&id, params)?;
            Ok(json!({"ran": id}))
        }
        Some("place_part") => {
            let footprint = p.get("footprint").and_then(Value::as_str).ok_or("place_part takes footprint (a basic-components footprint)")?.to_owned();
            let revision = p.get("revision").and_then(Value::as_u64).unwrap_or(1);
            let at: [f64; 2] = serde_json::from_value(p.get("at").cloned().unwrap_or(json!([0, 0]))).map_err(|e| format!("at: {e}"))?;
            let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?;
            pcb.host_place_part(&footprint, revision, at).map(|r| json!({"reference": r}))
        }
        Some("board") => {
            let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?;
            let b = pcb.host_board()?;
            Ok(json!({
                "thickness": b.thickness_mm,
                "outline": b.outline,
                "parts": b.parts.iter().map(|p| json!({"reference": p.reference, "definition": p.definition, "min": p.min, "max": p.max, "height": p.height_mm, "bottom": p.bottom})).collect::<Vec<_>>(),
            }))
        }
        Some("link.status") => {
            let state = &app.craft_workspaces.pcb;
            Ok(json!({
                "link": state.link.as_ref().map(|l| json!({"design": l.design, "design_id": l.source_id, "body": l.body, "face": l.face, "hash": l.hash, "board": l.placed.as_ref().map(|p| &p.body)})),
                "changed": state.changed,
                "source_open": state.source_open,
                "gone": state.gone,
                "auto": state.auto,
                "pending": state.pending.is_some(),
                "last": state.last.as_ref().map(|l| &l.0),
                "buttons": crate::scenario::rects("pcb_link:")
                    .into_iter()
                    .map(|(name, r)| (name, json!([r.center().x, r.center().y])))
                    .collect::<serde_json::Map<_, _>>(),
            }))
        }
        Some(other) => Err(format!("electronics.execute: unknown command `{other}`")),
        None => Err("electronics.execute takes command".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{frame, simplify};

    #[test]
    fn a_level_face_puts_the_board_in_the_designs_own_x_and_y() {
        // A face at z = 8 whose plane has its own origin and turned axes.
        let (o, x, y) = frame([30.0, 20.0, 8.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]).unwrap();
        assert_eq!(o, [0.0, 0.0, 8.0]);
        assert_eq!(x, [1.0, 0.0, 0.0]);
        assert_eq!(y, [0.0, 1.0, 0.0]);
        // A wall facing +X takes the world's Y as its x.
        let (_, x, _) = frame([5.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
        assert_eq!(x, [0.0, 1.0, 0.0]);
    }

    #[test]
    fn straight_runs_and_repeats_leave_only_the_corners() {
        let sampled = vec![[0.0, 0.0], [5.0, 0.0], [10.0, 0.0], [10.0, 0.0], [10.0, 4.0], [10.0, 8.0], [0.0, 8.0], [0.0, 4.0], [0.0, 0.0]];
        assert_eq!(simplify(sampled), vec![[0.0, 0.0], [10.0, 0.0], [10.0, 8.0], [0.0, 8.0]]);
    }
}
