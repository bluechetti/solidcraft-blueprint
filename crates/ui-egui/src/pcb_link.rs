//! BluePrint Edition: the live link between Design and Electronics (docs/blueprint/shared-model.md).
//!
//! **Send to › Electronics (board from this face)** on a flat face of a design body hands the face's loops (its outer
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

use cad_geom::det::DetMath as _;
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
    /// The Board Outline drawings the face made (replaced on an update; holes drawn on the board
    /// stay).
    #[serde(default)]
    face_drawings: Vec<String>,
    /// The board's mounting holes linked with standoffs in the design, once made.
    #[serde(default)]
    mounts: Option<Mounts>,
}

/// The board as sent to Design: the sketches that make it (deleted to rebuild it), its body, the
/// parts' model components and the parts shown as estimated boxes.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Placed {
    sketches: Vec<Value>,
    body: String,
    #[serde(default)]
    components: Vec<u64>,
    #[serde(default)]
    estimated: Vec<String>,
}

/// The mounts: standoffs `height` mm tall on the face, the board on top of them, and each hole.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Mounts {
    height: f64,
    /// The design's sketch of the mounts (`Board mounts`), by id; `Null` before it is made.
    sketch: Value,
    items: Vec<Mount>,
}

/// One mount: its name in the design (M1…), the board hole (a Board Outline drawing's id), its
/// centre and diameter as last agreed, the standoff's outer diameter, and the standoff's circle in
/// the design's sketch.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Mount {
    name: String,
    id: String,
    center: [f64; 2],
    diameter: f64,
    boss: f64,
    curve: String,
}

/// How tall standoffs are made, mm.
const STANDOFF_MM: f64 = 5.0;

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
    /// Wait for Update when the design changes (*Update automatically* off), as the user set it.
    /// Unset, the board follows the design by itself (the update is quick) until it was sent back
    /// to Design: an update then rebuilds the board in the design, which waits for Update so the
    /// design never changes by itself (docs/blueprint/shared-model.md).
    manual: Option<bool>,
    /// An outline to hand to PCBCraft on Electronics' next frame.
    pending: Option<Vec<Vec<[f64; 2]>>>,
    /// Send the board to Design again once the pending outline is on the board.
    resend: bool,
    /// What the last action said, or why it failed (`true`: an error).
    last: Option<(String, bool)>,
    /// PCBCraft's revision the mounts were last compared at.
    pcb_checked: Option<u64>,
    /// The design's tab and revision the mounts were last compared at.
    mounts_checked: Option<(String, u64)>,
    /// Mounts whose hole moved (or holes added) on the board, by name.
    board_moved: Vec<String>,
    /// Mounts moved in the design, by name, with where they are now.
    design_moved: Vec<(String, [f64; 2])>,
    /// Broken mounts, each said in full: on the board's side and on the design's.
    board_broken: Vec<String>,
    design_broken: Vec<String>,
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
        if out.last().is_some_and(|q| (q[0] - p[0]).det_hypot(q[1] - p[1]) < 1e-6) {
            continue;
        }
        out.push(p);
    }
    while out.len() > 1 && (out[0][0] - out[out.len() - 1][0]).det_hypot(out[0][1] - out[out.len() - 1][1]) < 1e-6 {
        out.pop();
    }
    let mut changed = true;
    while changed && out.len() > 3 {
        changed = false;
        let n = out.len();
        for i in 0..n {
            let (a, b, c) = (out[(i + n - 1) % n], out[i], out[(i + 1) % n]);
            let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
            let span = (c[0] - a[0]).det_hypot(c[1] - a[1]);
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
    let v = |p: &cad_values::Vec3| [p.x, p.y, p.z];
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
        let v = |p: &cad_values::Vec3| [p.x, p.y, p.z];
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
    let before = app.craft_workspaces.pcb.link.clone().filter(|l| l.source_id == id);
    let link = Link {
        source_id: id.clone(),
        design,
        path: app.session.path.clone(),
        body: body.to_owned(),
        feature: Some(out.feature),
        face: face.clone(),
        hash: out.hash,
        placed: before.as_ref().and_then(|l| l.placed.clone()),
        face_drawings: before.as_ref().map(|l| l.face_drawings.clone()).unwrap_or_default(),
        mounts: before.and_then(|l| l.mounts),
    };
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

/// Build the board in the design as a body, on the linked face, rebuilding the one sent before:
/// each part as its 3D model where the model library has it, else as an estimated box; with
/// mounts, the standoffs under the board's holes and the board on them. `show`: go to Design with
/// the board selected.
fn send_to_design(app: &mut SolveApp, show: bool) -> Result<Value, String> {
    let link = app.craft_workspaces.pcb.link.clone().ok_or_else(|| tr!("ui.pcb_link.no_link").to_owned())?;
    if let Some(gone) = app.craft_workspaces.pcb.gone.clone() {
        return Err(tr!("ui.pcb_link.blocked", why = &gone));
    }
    if link.mounts.is_some()
        && let Some(why) = broken(&app.craft_workspaces.pcb)
    {
        return Err(tr!("ui.pcb_link.mounts_blocked", why = &why));
    }
    let library = crate::pcb_models::library(app);
    let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?;
    let board = pcb.host_board()?;
    let holes = if link.mounts.is_some() { pcb.host_board_mounts(&link.face_drawings) } else { Vec::new() };
    if crate::craft_link::design_id(&app.session).as_deref() != Some(link.source_id.as_str()) {
        let tab = crate::cam_link::source(app, &link.source_id).ok_or_else(|| tr!("ui.craft_link.not_open", design = &link.design))?;
        let document = crate::documents::open_sessions(app)[tab].document_id.clone();
        app.run("document.activate", json!({"document_id": document}))?;
    }
    let out = outline(&app.session, &link.body, link.feature, &link.face).map_err(|why| tr!("ui.pcb_link.blocked", why = &why))?;
    let t = board.thickness_mm;
    // With mounts the board stands on the standoffs: its underside `lift` above the face.
    let lift = link.mounts.as_ref().map_or(0.0, |m| m.height);
    let n = cross(out.x, out.y);
    let base = [out.origin[0] + n[0] * lift, out.origin[1] + n[1] * lift, out.origin[2] + n[2] * lift];
    let plane = json!({"origin": base, "x_dir": out.x, "y_dir": out.y});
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
        for c in &placed.components {
            if app.session.doc.find_component(&c.to_string()).is_some() {
                cmds.push(("component.delete".into(), json!({"component": c})));
            }
        }
    }
    // The standoffs: a ring per hole on the face, the hole's own diameter through it.
    let mut items: Vec<Mount> = Vec::new();
    let mut mount_sketch = None;
    let mut circle_at = Vec::new();
    if let Some(mounts) = &link.mounts {
        // New holes are named in reading order on the board: left to right, then up.
        let mut holes = holes.clone();
        holes.sort_by(|a, b| (a.center[0], a.center[1]).partial_cmp(&(b.center[0], b.center[1])).unwrap_or(std::cmp::Ordering::Equal));
        let mut next = mounts.items.iter().filter_map(|m| m.name.strip_prefix('M')?.parse::<u32>().ok()).max().unwrap_or(0);
        for h in &holes {
            let name = match mounts.items.iter().find(|m| m.id == h.id) {
                Some(m) => m.name.clone(),
                None => {
                    next += 1;
                    format!("M{next}")
                }
            };
            items.push(Mount { name, id: h.id.clone(), center: h.center, diameter: h.diameter, boss: h.diameter + 3.2, curve: String::new() });
        }
        if !items.is_empty() {
            mount_sketch = Some(cmds.len());
            let face_plane = json!({"origin": out.origin, "x_dir": out.x, "y_dir": out.y});
            cmds.push(("sketch.create".into(), json!({"plane": face_plane, "name": "Board mounts"})));
            for (k, m) in items.iter().enumerate() {
                circle_at.push(cmds.len());
                cmds.push(("sketch.circle.center".into(), json!({"center": m.center, "diameter": m.boss})));
                // The curves come c1, c2, … in a new sketch: the ring's outer circle is c(2k+1).
                cmds.push(("sketch.circle.center".into(), json!({"center": format!("c{}.center", 2 * k + 1), "diameter": m.diameter})));
            }
            cmds.push(("sketch.finish".into(), json!({})));
            let rings: Vec<Value> = items.iter().map(|m| json!({"point": [m.center[0] + (m.boss + m.diameter) / 4.0, m.center[1]]})).collect();
            cmds.push((
                "solid.extrude".into(),
                json!({"profiles": rings, "distance": mounts.height, "operation": "new", "name": "Board standoffs", "body_name": "Board standoffs"}),
            ));
        }
    }
    cmds.push(("sketch.create".into(), json!({"plane": plane, "name": "Board outline"})));
    for l in &board.outline {
        cmds.push(("sketch.line".into(), json!({"points": l, "closed": true})));
    }
    cmds.push(("sketch.finish".into(), json!({})));
    let board_extrude = cmds.len();
    let mut e = json!({"distance": t, "operation": "new", "name": "Board", "body_name": "Board"});
    // The region inside the edge and outside every hole: a point just inside the edge's first side.
    if let Some(edge) = board.outline.iter().max_by(|a, b| area(a).abs().total_cmp(&area(b).abs()))
        && edge.len() >= 3
    {
        let (p, q) = (edge[0], edge[1]);
        let (dx, dy) = (q[0] - p[0], q[1] - p[1]);
        let len = dx.det_hypot(dy).max(1e-9);
        let inward = if area(edge) > 0.0 { [-dy / len, dx / len] } else { [dy / len, -dx / len] };
        let at = [(p[0] + q[0]) / 2.0 + inward[0] * 0.05, (p[1] + q[1]) / 2.0 + inward[1] * 0.05];
        e["profiles"] = json!([{"point": at}]);
    }
    cmds.push(("solid.extrude".into(), e));
    // Each part: its model, placed as its footprint places it; else an estimated box.
    let mut estimated = Vec::new();
    let mut models = 0;
    for p in &board.parts {
        let placed = p.model.as_ref().ok_or_else(|| tr!("ui.pcb_models.none").to_owned()).and_then(|m| {
            let file = crate::pcb_models::resolve(library.as_deref(), &m.path)?;
            let matrix = crate::pcb_models::pose((base, out.x, out.y), t, p.position, p.rotation_deg, p.bottom, m.offset_mm, m.rotation_deg, m.scale)?;
            Ok((file, matrix))
        });
        match placed {
            Ok((file, matrix)) => {
                let stem = file.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                cmds.push((
                    "file.insert_step".into(),
                    json!({"path": file, "matrix": matrix, "name": format!("{} · {stem}", p.reference), "link": false}),
                ));
                models += 1;
            }
            Err(why) => estimated.push((p, why)),
        }
    }
    if !estimated.is_empty() {
        cmds.push(("sketch.create".into(), json!({"plane": plane, "name": "Board parts (estimated)"})));
        for (p, _) in &estimated {
            let r = [[p.min[0], p.min[1]], [p.max[0], p.min[1]], [p.max[0], p.max[1]], [p.min[0], p.max[1]]];
            cmds.push(("sketch.line".into(), json!({"points": r, "closed": true})));
        }
        cmds.push(("sketch.finish".into(), json!({})));
    }
    for (p, _) in &estimated {
        let centre = [(p.min[0] + p.max[0]) / 2.0, (p.min[1] + p.max[1]) / 2.0];
        let name = tr!("ui.pcb_link.estimated_part", reference = &p.reference);
        let mut e = json!({"profiles": [{"point": centre}], "distance": p.height_mm, "operation": "join", "targets": ["Board"], "name": name});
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
    let mut components = Vec::new();
    let mut body = "Board".to_owned();
    let mut mounts_sketch = Value::Null;
    for (i, (id, reply)) in replies.into_iter().enumerate() {
        if id == "sketch.create" {
            let sketch = reply.get("sketch").or_else(|| reply.get("id")).or_else(|| reply.get("feature")).cloned().unwrap_or(Value::Null);
            if mount_sketch == Some(i) {
                mounts_sketch = sketch.clone();
            }
            sketches.push(sketch);
        }
        if let Some(k) = circle_at.iter().position(|&at| at == i)
            && let Some(c) = reply.pointer("/created/curves/0").and_then(Value::as_str)
        {
            items[k].curve = c.to_owned();
        }
        if id == "file.insert_step"
            && let Some(c) = reply.get("component").and_then(Value::as_u64)
        {
            components.push(c);
        }
        if i == board_extrude
            && let Some(name) = reply.get("created_bodies").and_then(|b| b.get(0)).and_then(Value::as_str)
        {
            body = name.to_owned();
        }
        app.command_completed(&id, Ok(reply))?;
    }
    sketches.retain(|s| !s.is_null());
    let estimated_refs: Vec<String> = estimated.iter().map(|(p, _)| p.reference.clone()).collect();
    let was_auto = auto(&app.craft_workspaces.pcb);
    let state = &mut app.craft_workspaces.pcb;
    if let Some(l) = state.link.as_mut() {
        l.placed = Some(Placed { sketches, body: body.clone(), components, estimated: estimated_refs.clone() });
        if let Some(m) = l.mounts.as_mut() {
            (m.items, m.sketch) = (items.clone(), mounts_sketch);
        }
    }
    (state.board_moved, state.design_moved, state.pcb_checked, state.mounts_checked) = (Vec::new(), Vec::new(), None, None);
    let mut said = tr!("ui.pcb_link.sent_models", body = &body, models = &models.to_string(), estimated = &estimated.len().to_string());
    if let Some((p, why)) = estimated.first() {
        said = format!("{said} {}", tr!("ui.pcb_link.estimated_why", reference = &p.reference, why = why));
    }
    if !items.is_empty() {
        said = format!("{said} {}", tr!("ui.pcb_link.mounts_made", count = &items.len().to_string()));
    }
    state.last = Some((said, false));
    // Once in Design the board is placed there: it stops following the face by itself, which
    // unticks Update automatically. Said once, so the box doesn't seem to lose its setting.
    if was_auto && !auto(state) {
        app.set_status(tr!("ui.pcb_link.auto_off_after_send"), false);
    }
    if show {
        crate::workspace::enter(app, "design")?;
        app.run("select.set", json!({"items": [{"type": "body", "name": body}]}))?;
        // Shown, not just selected: turned to face the board's side of the face, then framed
        // with the part it is on, so the part is not cropped (P17). A board on the underside was
        // hidden behind the part (P15).
        face_the_board(app, n);
        match shown_bounds(app, &body) {
            Some(bounds) => app.frame_bounds(bounds),
            None => app.animate_view("fit"),
        }
    }
    Ok(json!({
        "body": body,
        "thickness": t,
        "parts": board.parts.len(),
        "models": models,
        "estimated": estimated.iter().map(|(p, why)| json!({"reference": p.reference, "why": why})).collect::<Vec<_>>(),
        "mounts": items.iter().map(|m| json!({"name": m.name, "hole": m.id, "center": m.center, "diameter": m.diameter})).collect::<Vec<_>>(),
    }))
}

/// What Send Board to Design frames: the board `body` and the part whose face it came from.
pub(crate) fn shown_bounds(app: &SolveApp, body: &str) -> Option<solidcraft_engine::geom::Aabb3> {
    let part = app.craft_workspaces.pcb.link.as_ref().map(|l| l.body.clone());
    crate::viewport::bodies_bounds(app, std::iter::once(body.to_owned()).chain(part))
}

/// Turn the camera, if the board's side of the face `n` points away from it, to look at that
/// side: from below or above for a face that points down or up, else from the face's side.
fn face_the_board(app: &mut SolveApp, n: [f64; 3]) {
    let world = cad_values::Vec3::new(n[0], n[1], n[2]);
    let back = app.cam.back();
    if back.x * world.x + back.y * world.y + back.z * world.z > 0.25 {
        return;
    }
    let f = app.cam.to_frame(world);
    if f.z.abs() >= 0.5 {
        app.cam.pitch = f.z.signum() * app.cam.pitch.abs().max(0.5);
    } else {
        app.cam.yaw = (-f.x).det_atan2(-f.y);
    }
}

/// A loop's signed area (positive counterclockwise).
fn area(l: &[[f64; 2]]) -> f64 {
    (0..l.len()).map(|i| l[i][0] * l[(i + 1) % l.len()][1] - l[(i + 1) % l.len()][0] * l[i][1]).sum::<f64>() / 2.0
}

/// Each Electronics frame, before PCBCraft draws: hand a pending outline over, compare the face
/// with the design, and update automatically.
pub(crate) fn tick(app: &mut SolveApp, ctx: &egui::Context) {
    if let Some(loops) = app.craft_workspaces.pcb.pending.clone()
        && let Some(pcb) = app.craft_workspaces.hosts.electronics_app()
    {
        let replace = app.craft_workspaces.pcb.link.as_ref().map(|l| l.face_drawings.clone()).filter(|ids| !ids.is_empty());
        let result = pcb.host_board_outline(ctx, &loops, replace.as_deref());
        // A board made from a face takes its design's name, not "Untitled".
        if result.is_ok()
            && let Some(design) = app.craft_workspaces.pcb.link.as_ref().map(|l| l.design.clone()).filter(|d| !d.is_empty())
            && pcb.host_document_name().as_deref() == Some("Untitled")
            && let Err(why) = pcb.host_apply("project.rename", json!({"name": design}))
        {
            log::warn!("the board kept its name: {why}");
        }
        let state = &mut app.craft_workspaces.pcb;
        state.pending = None;
        state.pcb_checked = None;
        match result {
            Ok(made) => {
                state.last = Some((tr!("ui.pcb_link.outline_sent", loops = &loops.len().to_string()), false));
                if let Some(l) = state.link.as_mut() {
                    l.face_drawings = made;
                }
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
    check_mounts(app);
    let state = &app.craft_workspaces.pcb;
    let ready = state.gone.is_none() && broken(state).is_none() && auto(state) && state.pending.is_none();
    if ready && state.changed {
        if let Err(why) = update(app) {
            app.craft_workspaces.pcb.last = Some((why, true));
        }
    } else if ready
        && mounts_changed(state)
        && let Err(why) = update_mounts(app)
    {
        app.craft_workspaces.pcb.last = Some((why, true));
    }
}

/// The broken mounts, said in one line; `None` when none is.
fn broken(state: &State) -> Option<String> {
    let all: Vec<&str> = state.board_broken.iter().chain(&state.design_broken).map(String::as_str).collect();
    (!all.is_empty()).then(|| all.join("; "))
}

/// Bring the mounts into agreement: those moved in the design move their holes on the board,
/// then the board (with every hole where it now is) is sent to Design again.
fn update_mounts(app: &mut SolveApp) -> Result<(), String> {
    if let Some(why) = broken(&app.craft_workspaces.pcb) {
        return Err(tr!("ui.pcb_link.mounts_blocked", why = &why));
    }
    push_design_mounts(app)?;
    send_to_design(app, false).map(drop)
}

/// The board follows the design by itself: as the user set *Update automatically*, else until
/// the board was sent back to Design.
fn auto(state: &State) -> bool {
    match state.manual {
        Some(manual) => !manual,
        None => state.link.as_ref().is_none_or(|l| l.placed.is_none()),
    }
}

/// The mounts moved on the board or in the design since they last agreed.
fn mounts_changed(state: &State) -> bool {
    !state.board_moved.is_empty() || !state.design_moved.is_empty()
}

/// The mounts' standoff circles in the design now, by curve id: their centres (sketch
/// coordinates); `None` when the sketch is gone. Read from the shown design (a scratch copy, so
/// reading changes nothing).
fn design_circles(app: &SolveApp, sketch: &Value) -> Option<std::collections::HashMap<String, [f64; 2]>> {
    let reply = app.session.scratch().execute("sketch.inspect", &json!({"sketch": sketch})).ok()?;
    let curves = reply.get("curves")?.as_array()?;
    Some(
        curves
            .iter()
            .filter(|c| c.get("type").and_then(Value::as_str) == Some("circle"))
            .filter_map(|c| {
                let id = c.get("id")?.as_str()?.to_owned();
                let at: [f64; 2] = serde_json::from_value(c.get("center_at")?.clone()).ok()?;
                Some((id, at))
            })
            .collect(),
    )
}

/// Compare the mounts with the board (when PCBCraft's revision moved) and with the design (when
/// the design's did): which moved where, and which are broken.
fn check_mounts(app: &mut SolveApp) {
    let Some(link) = app.craft_workspaces.pcb.link.clone() else { return };
    let Some(mounts) = link.mounts.clone() else {
        let state = &mut app.craft_workspaces.pcb;
        (state.board_moved, state.design_moved, state.board_broken, state.design_broken) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        return;
    };
    let near = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).det_hypot(a[1] - b[1]) < 1e-3;
    if let Some(pcb) = app.craft_workspaces.hosts.electronics_app() {
        let revision = pcb.host_revision();
        if app.craft_workspaces.pcb.pcb_checked != Some(revision) {
            let holes = pcb.host_board_mounts(&link.face_drawings);
            let mut moved = Vec::new();
            let mut broken = Vec::new();
            for m in &mounts.items {
                match holes.iter().find(|h| h.id == m.id) {
                    Some(h) if !near(h.center, m.center) || (h.diameter - m.diameter).abs() > 1e-3 => moved.push(m.name.clone()),
                    Some(_) => {}
                    None => broken.push(tr!("ui.pcb_link.mount_hole_gone", mount = &m.name)),
                }
            }
            for h in holes.iter().filter(|h| !mounts.items.iter().any(|m| m.id == h.id)) {
                moved.push(tr!("ui.pcb_link.mount_new", x = &format!("{:.1}", h.center[0]), y = &format!("{:.1}", h.center[1])));
            }
            let state = &mut app.craft_workspaces.pcb;
            state.pcb_checked = Some(revision);
            (state.board_moved, state.board_broken) = (moved, broken);
        }
    }
    if crate::craft_link::design_id(&app.session).as_deref() != Some(link.source_id.as_str()) || mounts.sketch.is_null() {
        return;
    }
    let key = (app.session.document_id.clone(), app.session.revision);
    if app.craft_workspaces.pcb.mounts_checked.as_ref() == Some(&key) {
        return;
    }
    let circles = design_circles(app, &mounts.sketch);
    let mut moved = Vec::new();
    let mut broken = Vec::new();
    match circles {
        None => broken.push(tr!("ui.pcb_link.mount_sketch_gone").to_owned()),
        Some(circles) => {
            for m in &mounts.items {
                match circles.get(&m.curve) {
                    Some(at) if !near(*at, m.center) => moved.push((m.name.clone(), *at)),
                    Some(_) => {}
                    None => broken.push(tr!("ui.pcb_link.mount_circle_gone", mount = &m.name)),
                }
            }
        }
    }
    let state = &mut app.craft_workspaces.pcb;
    state.mounts_checked = Some(key);
    (state.design_moved, state.design_broken) = (moved, broken);
}

/// Make Standoffs can work: the board has a round hole, or standoffs were made (Remake stays).
fn can_mount(app: &mut SolveApp) -> bool {
    let Some(link) = app.craft_workspaces.pcb.link.as_ref() else { return false };
    if link.mounts.is_some() {
        return true;
    }
    let skip = link.face_drawings.clone();
    app.craft_workspaces.hosts.electronics_app().is_some_and(|pcb| !pcb.host_board_mounts(&skip).is_empty())
}

/// Make standoffs `height` mm tall on the face at the board's round holes, the board on top of
/// them, linked both ways: then send the board to Design.
fn make_mounts(app: &mut SolveApp, height: f64) -> Result<Value, String> {
    let link = app.craft_workspaces.pcb.link.clone().ok_or_else(|| tr!("ui.pcb_link.no_link").to_owned())?;
    let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?;
    if pcb.host_board_mounts(&link.face_drawings).is_empty() {
        return Err(tr!("ui.pcb_link.no_mounts").to_owned());
    }
    if !(0.5..=100.0).contains(&height) {
        return Err("standoffs are 0.5 to 100 mm tall".into());
    }
    let state = &mut app.craft_workspaces.pcb;
    // Made again: whatever was broken is made from the board as it is now.
    (state.board_broken, state.design_broken, state.design_moved) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(l) = state.link.as_mut() {
        let items = l.mounts.take().map(|m| m.items).unwrap_or_default();
        let sketch = Value::Null;
        l.mounts = Some(Mounts { height, sketch, items });
    }
    send_to_design(app, true)
}

/// Move the board's holes to where their mounts were moved in the design.
fn push_design_mounts(app: &mut SolveApp) -> Result<(), String> {
    let moved = std::mem::take(&mut app.craft_workspaces.pcb.design_moved);
    if moved.is_empty() {
        return Ok(());
    }
    let items = app.craft_workspaces.pcb.link.as_ref().and_then(|l| l.mounts.as_ref()).map(|m| m.items.clone()).unwrap_or_default();
    let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?;
    for (name, at) in &moved {
        if let Some(m) = items.iter().find(|m| &m.name == name) {
            pcb.host_set_mount(&m.id, *at, m.diameter)?;
        }
    }
    app.craft_workspaces.pcb.pcb_checked = None;
    Ok(())
}

/// Electronics' board is linked to a face of the shown design, and the face or the mounts
/// changed since (not counting a face gone or a broken mount, which Update cannot mend).
pub(crate) fn stale(app: &SolveApp) -> bool {
    let state = &app.craft_workspaces.pcb;
    state.link.as_ref().is_some_and(|l| crate::craft_link::design_id(&app.session).as_deref() == Some(l.source_id.as_str()))
        && (state.changed || mounts_changed(state))
        && state.gone.is_none()
        && broken(state).is_none()
        && state.pending.is_none()
}

/// The linked body's name as the shown design has it now (it follows a rename), else as it was
/// linked; `None` without a link.
pub(crate) fn linked_body(app: &SolveApp) -> Option<String> {
    let link = app.craft_workspaces.pcb.link.as_ref()?;
    if crate::craft_link::design_id(&app.session).as_deref() == Some(link.source_id.as_str()) {
        let world = crate::open_meshing::session_world(&app.session);
        if let Some(b) = crate::cam_link::find(&world, &link.body, link.feature) {
            return Some(b.name.clone());
        }
    }
    Some(link.body.clone())
}

/// The permanent id of the design the link is to, if there is one.
pub(crate) fn linked_design(app: &SolveApp) -> Option<String> {
    app.craft_workspaces.pcb.link.as_ref().map(|l| l.source_id.clone())
}

/// Update Electronics' board from the design, from anywhere (Design's "out of date" notice).
pub(crate) fn update_stale(app: &mut SolveApp) -> Result<(), String> {
    if !stale(app) {
        return Ok(());
    }
    if app.craft_workspaces.pcb.changed { update(app) } else { update_mounts(app) }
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
    UpdateMounts,
    MakeMounts,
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
    let can_mount = can_mount(app);
    let state = &app.craft_workspaces.pcb;
    let t = solidcraft_theme::Tokens::get();
    let mut action = None;
    // At the bottom of the workspace, as Design's History strip.
    let (strip_rect, rest) = crate::craft_link::link_strip(ui, "pcb_link_strip", |ui| {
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
            } else if broken(state).is_some() {
                ui.label(egui::RichText::new(tr!("ui.pcb_link.mounts_broken_title")).color(t.error).strong());
            } else if mounts_changed(state) {
                let moved: Vec<&str> = state.board_moved.iter().map(String::as_str).chain(state.design_moved.iter().map(|(n, _)| n.as_str())).collect();
                let side = if state.design_moved.is_empty() { tr!("ui.pcb_link.mounts_moved_board") } else { tr!("ui.pcb_link.mounts_moved_design") };
                ui.label(egui::RichText::new(format!("{side}: {}", moved.join(", "))).color(t.warning).strong());
                if published(crate::ui_kit::button(ui, tr!("ui.craft_link.update"), crate::ui_kit::Button::Primary), "update_mounts").clicked() {
                    action = Some(Action::UpdateMounts);
                }
            }
            let mut on = auto(state);
            let auto = crate::ui_kit::checkbox(ui, tr!("ui.craft_link.auto"), &mut on);
            crate::scenario::publish_target("pcb_link:auto", auto.rect);
            if auto.changed() {
                action = Some(Action::Auto(on));
            }
            if state.source_open {
                let send = ui.add_enabled_ui(state.gone.is_none() && broken(state).is_none(), |ui| crate::ui_kit::button(ui, tr!("ui.pcb_link.send"), crate::ui_kit::Button::Normal)).inner;
                if published(send, "send").clicked() {
                    action = Some(Action::Send);
                }
                if published(crate::ui_kit::button(ui, tr!("ui.craft_link.show_in_design"), crate::ui_kit::Button::Normal), "show_in_design").clicked() {
                    action = Some(Action::ShowInDesign);
                }
                let label = if link.mounts.is_some() { tr!("ui.pcb_link.remake_standoffs") } else { tr!("ui.pcb_link.make_standoffs") };
                let make = ui.add_enabled_ui(state.gone.is_none() && can_mount, |ui| crate::ui_kit::button(ui, label, crate::ui_kit::Button::Normal)).inner;
                let make = make.on_hover_text(tr!("ui.pcb_link.make_standoffs_tip")).on_disabled_hover_text(if can_mount {
                    tr!("ui.pcb_link.make_standoffs_tip")
                } else {
                    tr!("ui.pcb_link.no_mounts")
                });
                if published(make, "make_standoffs").clicked() {
                    action = Some(Action::MakeMounts);
                }
            }
        });
        // A broken link is said once, here: what is gone, and that it blocks Update and Send.
        if let Some(gone) = &state.gone {
            ui.label(egui::RichText::new(tr!("ui.pcb_link.blocked", why = gone)).color(t.error));
        } else if let Some(why) = broken(state) {
            ui.label(egui::RichText::new(tr!("ui.pcb_link.mounts_blocked", why = &why)).color(t.error));
        } else if let Some((text, error)) = &state.last
            && !text.is_empty()
        {
            ui.label(egui::RichText::new(text).color(if *error { t.error } else { t.text_dim }));
        }
    });
    crate::scenario::publish_rect("pcb_link:strip", strip_rect);
    if let Some(action) = action {
        let result = match action {
            Action::Update => update(app),
            Action::UpdateMounts => update_mounts(app),
            Action::MakeMounts => make_mounts(app, link.mounts.as_ref().map_or(STANDOFF_MM, |m| m.height)).map(drop),
            Action::Auto(on) => {
                app.craft_workspaces.pcb.manual = Some(!on);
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
    rest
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

/// The menu action `ui.boardFromFace` (now Send to › Electronics, `crate::craft_send`), run:
/// errors go to the status line.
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
            app.craft_workspaces.pcb.manual = Some(!p.get("on").and_then(Value::as_bool).unwrap_or(true));
            Ok(json!({"auto": auto(&app.craft_workspaces.pcb)}))
        }
        Some("send") => send_to_design(app, p.get("show").and_then(Value::as_bool).unwrap_or(true)),
        Some("show_in_design") => show_in_design(app).map(|()| json!({"shown": true})),
        Some("mounts") => make_mounts(app, p.get("height").and_then(Value::as_f64).unwrap_or(STANDOFF_MM)),
        Some("mounts.update") => update_mounts(app).map(|()| json!({"updated": true})),
        Some("mount.add") => {
            let at: [f64; 2] = serde_json::from_value(p.get("at").cloned().ok_or("mount.add takes at: [x, y] mm")?).map_err(|e| format!("at: {e}"))?;
            let d = p.get("diameter").and_then(Value::as_f64).unwrap_or(3.2);
            let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?;
            pcb.host_add_mount(at, d).map(|id| json!({"hole": id}))
        }
        Some("mount.move") => {
            let at: [f64; 2] = serde_json::from_value(p.get("at").cloned().ok_or("mount.move takes at: [x, y] mm")?).map_err(|e| format!("at: {e}"))?;
            let name = p.get("mount").and_then(Value::as_str).ok_or("mount.move takes mount: its name (M1…)")?;
            let m = app
                .craft_workspaces
                .pcb
                .link
                .as_ref()
                .and_then(|l| l.mounts.as_ref())
                .and_then(|m| m.items.iter().find(|i| i.name == name))
                .cloned()
                .ok_or_else(|| format!("no mount {name}"))?;
            let pcb = app.craft_workspaces.hosts.electronics_app().ok_or("Electronics isn't made yet")?;
            pcb.host_set_mount(&m.id, at, m.diameter).map(|()| json!({"moved": name}))
        }
        Some("library") => {
            if let Some(folder) = p.get("set").and_then(Value::as_str) {
                crate::pcb_models::set_library(app, folder);
            }
            Ok(json!({"library": crate::pcb_models::library(app)}))
        }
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
                "parts": b.parts.iter().map(|p| json!({
                    "reference": p.reference, "definition": p.definition, "min": p.min, "max": p.max, "height": p.height_mm, "bottom": p.bottom,
                    "position": p.position, "rotation": p.rotation_deg, "model": p.model.as_ref().map(|m| &m.path),
                })).collect::<Vec<_>>(),
                "mounts": pcb.host_board_mounts(&[]).iter().map(|m| json!({"hole": m.id, "reference": m.reference, "center": m.center, "diameter": m.diameter})).collect::<Vec<_>>(),
            }))
        }
        Some("link.status") => {
            let can_mount = can_mount(app);
            let state = &app.craft_workspaces.pcb;
            Ok(json!({
                "link": state.link.as_ref().map(|l| json!({"design": l.design, "design_id": l.source_id, "body": l.body, "face": l.face, "hash": l.hash, "board": l.placed.as_ref().map(|p| &p.body)})),
                "changed": state.changed,
                "source_open": state.source_open,
                "gone": state.gone,
                "auto": auto(state),
                "pending": state.pending.is_some(),
                "last": state.last.as_ref().map(|l| &l.0),
                "models": state.link.as_ref().and_then(|l| l.placed.as_ref()).map(|p| json!({"components": p.components, "estimated": p.estimated})),
                "mounts": state.link.as_ref().and_then(|l| l.mounts.as_ref()).map(|m| json!({
                    "height": m.height, "sketch": m.sketch,
                    "items": m.items.iter().map(|i| json!({"name": i.name, "hole": i.id, "center": i.center, "diameter": i.diameter, "curve": i.curve})).collect::<Vec<_>>(),
                })),
                "mounts_moved_board": state.board_moved,
                "mounts_moved_design": state.design_moved.iter().map(|(n, at)| json!({"mount": n, "at": at})).collect::<Vec<_>>(),
                "mounts_broken": broken(state),
                "can_make_standoffs": can_mount,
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
