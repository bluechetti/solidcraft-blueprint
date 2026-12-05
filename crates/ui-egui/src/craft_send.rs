//! BluePrint Edition: one way into the three linked workspaces. The body, part and face menus
//! have a single **Send to ▸ Simulate / Manufacture / Electronics**; command search has a row
//! for each, and scripts and agents call `craft.send_to {to}`. The older ways in stay as
//! aliases: `craft.simulate`, `manufacture.execute {command: "link"}`, `electronics.execute
//! {command: "board_from_face"}` and the menu action `ui.boardFromFace`.
//!
//! Simulate takes the body (a part: all of its bodies), Manufacture one body, and Electronics
//! makes its board from a flat face: the face the menu was opened on, else the largest flat face
//! of the body.

use serde_json::{Value, json};
use solidcraft_engine::Sel;

use crate::SolveApp;
use crate::craft_workspaces::Craft;
use crate::ui_kit::Item;

/// The menu action every Send to row runs.
pub(crate) const ACTION: &str = "ui.sendTo";

/// The Crafts are in this build.
const fn available() -> bool {
    cfg!(all(feature = "crafts", not(target_arch = "wasm32")))
}

/// What a Send to menu is for.
pub(crate) enum Target<'a> {
    /// A body's row or the body in the view.
    Body(&'a str),
    /// A part's row: its bodies.
    Component(u64, &'a [String]),
    /// A face of a body in the view.
    Face(&'a str, usize),
}

/// The Send to submenu for `target`; `None` without the Crafts.
pub(crate) fn menu(app: &SolveApp, target: Target<'_>) -> Option<Item> {
    if !available() {
        return None;
    }
    let row = |craft: Craft, label: &str, params: Value| Item::action(ACTION, label, craft.icon()).with(params).alias(&format!("send_to:{}", craft.id()));
    let simulate = app.tr_label(Craft::Simulate.label()).to_owned();
    let manufacture = app.tr_label(Craft::Manufacture.label()).to_owned();
    let electronics = app.tr_label(Craft::Electronics.label()).to_owned();
    let mut rows = Vec::new();
    match target {
        Target::Body(body) => {
            rows.push(row(Craft::Simulate, &simulate, json!({"to": "simulate", "body": body})));
            rows.push(row(Craft::Manufacture, &manufacture, json!({"to": "manufacture", "body": body})));
            let flat = board_face(app, &[body.to_owned()]).is_some();
            rows.push(row(Craft::Electronics, &electronics, json!({"to": "electronics", "body": body})).off_because((!flat).then(|| tr!("ui.craft_send.no_flat_face").to_owned())));
        }
        Target::Component(id, bodies) => {
            rows.push(row(Craft::Simulate, &simulate, json!({"to": "simulate", "component": id})));
            // Manufacture machines one body: a part of several asks which.
            if let [one] = bodies {
                rows.push(row(Craft::Manufacture, &manufacture, json!({"to": "manufacture", "body": one})));
            } else {
                let each = bodies.iter().map(|b| row(Craft::Manufacture, b, json!({"to": "manufacture", "body": b}))).collect();
                rows.push(Item::submenu(ACTION, &manufacture, Craft::Manufacture.icon(), each).alias("send_to:manufacture"));
            }
            let flat = board_face(app, bodies).is_some();
            rows.push(row(Craft::Electronics, &electronics, json!({"to": "electronics", "component": id})).off_because((!flat).then(|| tr!("ui.craft_send.no_flat_face").to_owned())));
        }
        Target::Face(body, index) => {
            rows.push(row(Craft::Simulate, &simulate, json!({"to": "simulate", "body": body})));
            rows.push(row(Craft::Manufacture, &manufacture, json!({"to": "manufacture", "body": body})));
            if flat_face(app, body, index) {
                rows.push(row(Craft::Electronics, tr!("ui.craft_send.electronics_face"), json!({"to": "electronics", "body": body, "face": index})));
            } else {
                let flat = board_face(app, &[body.to_owned()]).is_some();
                rows.push(row(Craft::Electronics, &electronics, json!({"to": "electronics", "body": body})).off_because((!flat).then(|| tr!("ui.craft_send.no_flat_face").to_owned())));
            }
        }
    }
    Some(Item::submenu(ACTION, tr!("ui.craft_send.menu"), "link", rows).alias("send_to"))
}

/// Command search's rows (id, name, icon, place): Send to each workspace, for the selection.
pub(crate) fn rows() -> &'static [crate::shortcut_box::Row] {
    static ROWS: std::sync::OnceLock<Vec<crate::shortcut_box::Row>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        if !available() {
            return Vec::new();
        }
        fn keep(s: String) -> &'static str {
            Box::leak(s.into_boxed_str())
        }
        let design = solidcraft_ui_text::tr_label("Design");
        // Send to Simulate is the engine's `craft.simulate`, listed with the design's commands.
        [Craft::Manufacture, Craft::Electronics]
            .into_iter()
            .map(|craft| {
                let label = keep(tr!("ui.craft_send.row", workspace = solidcraft_ui_text::tr_label(craft.label())).to_string());
                (keep(format!("craft.send_to.{}", craft.id())), label, craft.icon(), Some((design, "")))
            })
            .collect()
    })
}

/// Run command search's row `id` if it is one of [`rows`]. Whether it was.
pub(crate) fn run_row(app: &mut SolveApp, id: &str) -> bool {
    let Some(to) = id.strip_prefix("craft.send_to.") else { return false };
    if !rows().iter().any(|row| row.0 == id) {
        return false;
    }
    interactive(app, &json!({"to": to}));
    true
}

/// A Send to from a menu or command search: errors go to the status line, and Simulate asks
/// before it replaces a study.
pub(crate) fn interactive(app: &mut SolveApp, params: &Value) {
    if let Err(why) = send(app, params, true) {
        app.set_status(why, true);
    }
}

/// `craft.send_to` (`ask`: a person sent it, so Simulate asks before replacing a study).
pub(crate) fn send(app: &mut SolveApp, params: &Value, ask: bool) -> Result<Value, String> {
    let p: solidcraft_engine::schema::craft_link::CraftSendToParams =
        serde_json::from_value(if params.is_null() { json!({}) } else { params.clone() }).map_err(|e| format!("craft.send_to: {e}"))?;
    let craft = Craft::from_id(&p.to).ok_or_else(|| format!("craft.send_to: `to` is simulate, manufacture or electronics, not `{}`", p.to))?;
    match craft {
        Craft::Simulate => {
            let mut q = serde_json::Map::new();
            if let Some(body) = &p.body {
                q.insert("body".into(), json!(body));
            } else if let Some(id) = p.component {
                q.insert("component".into(), json!(id));
            }
            if let Some(replace) = p.replace {
                q.insert("replace".into(), json!(replace));
            }
            crate::craft_link::send_to_simulate(app, &Value::Object(q), ask)
        }
        Craft::Manufacture => {
            let bodies = bodies(app, &p)?;
            let [body] = bodies.as_slice() else {
                return Err(tr!("ui.craft_send.one_body", bodies = &bodies.join(", ")).to_string());
            };
            let join = p.join.as_deref().or(if p.replace == Some(true) { Some("replace") } else { None });
            manufacture(app, body, join, ask)
        }
        Craft::Electronics => {
            let (body, face) = match (&p.body, p.face) {
                (Some(body), Some(face)) => (body.clone(), face),
                _ => match selected_face(app).filter(|_| p.body.is_none() && p.component.is_none()) {
                    Some((body, face)) if flat_face(app, &body, face) => (body, face),
                    _ => {
                        let bodies = bodies(app, &p)?;
                        board_face(app, &bodies).ok_or_else(|| tr!("ui.craft_send.no_flat_face").to_owned())?
                    }
                },
            };
            electronics(app, &body, face)
        }
    }
}

/// Take body `name` to Manufacture, linked, and show it there. While Manufacture machines other
/// bodies, `join` says how it joins them; without it, `ask` asks on Manufacture's strip.
pub(crate) fn manufacture(app: &mut SolveApp, name: &str, join: Option<&str>, ask: bool) -> Result<Value, String> {
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    {
        let join = match join {
            Some(text) => Some(crate::cam_link::Join::parse(text).ok_or_else(|| format!("craft.send_to: `join` is replace, model or setup, not `{text}`"))?),
            None => None,
        };
        let reply = crate::cam_link::send(app, name, join, ask)?;
        crate::craft_keep::claim(app);
        crate::workspace::enter(app, Craft::Manufacture.id())?;
        Ok(reply)
    }
    #[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
    {
        let _ = (app, name, join, ask);
        Err("Manufacture isn't in this build".into())
    }
}

/// Make Electronics' board from face `face` of body `body`, linked, and show it there.
pub(crate) fn electronics(app: &mut SolveApp, body: &str, face: usize) -> Result<Value, String> {
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    {
        crate::pcb_link::board_from_face(app, body, face)
    }
    #[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
    {
        let _ = (app, body, face);
        Err("Electronics isn't in this build".into())
    }
}

/// The bodies the parameters name: a body, a part's bodies, or the selection's.
fn bodies(app: &SolveApp, p: &solidcraft_engine::schema::craft_link::CraftSendToParams) -> Result<Vec<String>, String> {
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
        return Err(tr!("ui.craft_send.nothing").to_owned());
    }
    Ok(names)
}

/// The one face selected, if a single face is.
fn selected_face(app: &SolveApp) -> Option<(String, usize)> {
    match app.session.selected_items().unwrap_or_default().as_slice() {
        [Sel::Face { body, index, .. }] => Some((body.clone(), *index)),
        _ => None,
    }
}

/// Face `index` of body `body` is flat.
fn flat_face(app: &SolveApp, body: &str, index: usize) -> bool {
    let world = crate::open_meshing::session_world(&app.session);
    world.body(body).is_some_and(|b| index < b.body.face_count() && b.body.planar_face(index).is_some())
}

/// The face a board is made from when only bodies are named: the largest flat face of them (by
/// the area its outer loop encloses), an upward-facing one when two are about as large.
pub(crate) fn board_face(app: &SolveApp, bodies: &[String]) -> Option<(String, usize)> {
    let world = crate::open_meshing::session_world(&app.session);
    let mut best: Option<(f64, f64, String, usize)> = None;
    for name in bodies {
        let Some(b) = world.body(name) else { continue };
        for index in 0..b.body.face_count() {
            let Some(plane) = b.body.planar_face(index) else { continue };
            let (o, x, y) = (plane.origin, plane.x, plane.y);
            let loops = solidcraft_engine::kernel::face_outline(&b.body, index);
            let Some(outer) = loops.first() else { continue };
            let pts: Vec<[f64; 2]> = outer.iter().map(|p| [(p.x - o.x) * x.x + (p.y - o.y) * x.y + (p.z - o.z) * x.z, (p.x - o.x) * y.x + (p.y - o.y) * y.y + (p.z - o.z) * y.z]).collect();
            let area = (0..pts.len()).map(|i| pts[i][0] * pts[(i + 1) % pts.len()][1] - pts[(i + 1) % pts.len()][0] * pts[i][1]).sum::<f64>().abs() / 2.0;
            let up = x.x * y.y - x.y * y.x;
            let better = match &best {
                None => true,
                Some((a, u, ..)) => area > a * 1.01 || (area > a * 0.99 && up > *u),
            };
            if area > 0.0 && better {
                best = Some((area, up, name.clone(), index));
            }
        }
    }
    best.map(|(_, _, name, index)| (name, index))
}

#[cfg(all(test, feature = "crafts", not(target_arch = "wasm32")))]
mod tests {
    use serde_json::json;

    use crate::craft_workspaces::Craft;
    use crate::scenario::Harness;

    /// A plate 60 (the parameter `L`) by 40 by 8, named `Plate`.
    fn plate() -> Harness {
        let mut h = Harness::new();
        let made = h.app.run("parameters.add", json!({"name": "L", "expression": "60 mm"}));
        assert!(made.is_ok(), "parameter L: {made:?}");
        let made = h.app.run("solid.box", json!({"length": "L", "width": 40, "height": 8, "corner": [0, 0, 0], "body_name": "Plate"}));
        assert!(made.is_ok(), "the plate: {made:?}");
        h.frames(2);
        h
    }

    #[test]
    fn send_to_offers_the_three_workspaces_and_a_flat_face_makes_the_board() {
        let mut h = plate();
        let item = super::menu(&h.app, super::Target::Body("Plate")).expect("Send to");
        let to: Vec<&str> = item.children.iter().map(|c| c.params.as_ref().and_then(|p| p["to"].as_str()).unwrap_or_default()).collect();
        assert_eq!(to, ["simulate", "manufacture", "electronics"]);
        assert!(item.children.iter().all(|c| c.enabled), "a plate can go to each");
        // The board comes from the largest flat face, the top rather than the bottom.
        let (body, face) = super::board_face(&h.app, &["Plate".to_owned()]).expect("a flat face");
        assert_eq!(body, "Plate");
        let world = crate::open_meshing::session_world(&h.app.session);
        let plane = world.body("Plate").unwrap().body.planar_face(face).unwrap();
        assert!((plane.x.x * plane.y.y - plane.x.y * plane.y.x) > 0.5, "the top face");
        let item = super::menu(&h.app, super::Target::Face("Plate", face)).expect("Send to");
        assert_eq!(item.children[2].label, tr!("ui.craft_send.electronics_face"));
        let reply = h.call("engine.execute", json!({"command": "craft.send_to", "params": {"to": "electronics", "body": "Plate", "face": face}}));
        assert_eq!(reply["ok"], true, "{reply}");
        assert_eq!(crate::craft_workspaces::active(&h.app), Some(Craft::Electronics));
        let bad = h.call("engine.execute", json!({"command": "craft.send_to", "params": {"to": "render", "body": "Plate"}}));
        assert_eq!(bad["ok"], false, "{bad}");
    }

    #[test]
    fn a_stale_study_shows_in_design_and_update_all_takes_the_change() {
        let mut h = plate();
        let reply = h.call("engine.execute", json!({"command": "craft.send_to", "params": {"to": "simulate", "body": "Plate"}}));
        assert_eq!(reply["ok"], true, "{reply}");
        h.frames(3);
        crate::workspace::enter(&mut h.app, "design").unwrap();
        h.frames(2);
        assert!(crate::craft_stale::stale(&h.app).is_empty(), "just sent");
        h.app.run("parameters.change", json!({"name": "L", "expression": "75 mm"})).unwrap();
        h.frames(2);
        assert_eq!(crate::craft_stale::stale(&h.app), [Craft::Simulate], "seen from Design");
        assert_eq!(crate::craft_stale::notice_text(&h.app).as_deref(), Some("Simulate is out of date"));
        crate::craft_stale::update_all(&mut h.app).unwrap();
        h.frames(3);
        assert!(crate::craft_stale::stale(&h.app).is_empty(), "updated from Design");
    }

    /// A board from the plate's underside: Make Standoffs is off without a round hole, and the
    /// board sent to Design is selected, turned to and framed, with a word on why Update
    /// automatically went off (P16).
    #[test]
    fn a_board_sent_to_design_is_shown_and_says_why_it_stops_following() {
        let mut h = plate();
        let made = h.call("electronics.execute", json!({"command": "board_from_face", "body": "Plate", "at": [30, 20, 0]}));
        assert_eq!(made["ok"], true, "{made}");
        h.frames(4);
        let status = h.call("electronics.execute", json!({"command": "link.status"}));
        assert_eq!(status["result"]["can_make_standoffs"], false, "a plain plate has no round hole: {status}");
        assert_eq!(status["result"]["auto"], true, "{status}");
        let refused = h.call("electronics.execute", json!({"command": "mounts"}));
        assert_eq!(refused["ok"], false, "{refused}");
        let sent = h.call("electronics.execute", json!({"command": "send"}));
        assert_eq!(sent["ok"], true, "{sent}");
        h.frames(2);
        assert_eq!(crate::craft_workspaces::active(&h.app), None, "in Design");
        let board = sent["result"]["body"].as_str().unwrap_or("Board").to_owned();
        assert!(h.app.session.selection.iter().any(|s| matches!(s, solidcraft_engine::Sel::Body { name } if *name == board)), "the board is selected");
        assert!(h.app.cam.back().z < 0.0, "turned to look from below, at the board: {:?}", h.app.cam.back());
        // Framed with the plate it is on, so the plate is not cropped (P17).
        let framed = crate::pcb_link::shown_bounds(&h.app, &board).expect("the board and the plate");
        let plate = crate::viewport::bodies_bounds(&h.app, ["Plate".to_owned()]).expect("the plate");
        assert_eq!(framed.union(&plate), framed, "the plate is in the frame");
        let said = h.app.status.as_ref().map(|s| s.0.clone()).unwrap_or_default();
        assert_eq!(said, tr!("ui.pcb_link.auto_off_after_send"));
        let status = h.call("electronics.execute", json!({"command": "link.status"}));
        assert_eq!(status["result"]["auto"], false, "{status}");
    }

    /// The stale notice doesn't wait for the usage statistics notice: it shows above it, and
    /// Update all is there to press (P16).
    #[cfg(feature = "usage-stats")]
    #[test]
    fn the_stale_notice_shows_above_the_usage_notice() {
        let mut h = plate();
        let reply = h.call("engine.execute", json!({"command": "craft.send_to", "params": {"to": "simulate", "body": "Plate"}}));
        assert_eq!(reply["ok"], true, "{reply}");
        h.frames(3);
        crate::workspace::enter(&mut h.app, "design").unwrap();
        h.app.usage.hosted = true;
        h.app.usage.env_off = false;
        h.app.usage.store.notice_ok = false;
        h.app.preferences.usage_statistics = true;
        h.app.run("parameters.change", json!({"name": "L", "expression": "75 mm"})).unwrap();
        h.frames(4);
        assert!(crate::usage_stats::notice_pending(&h.app), "the usage notice is up");
        let shown = h.call("crafts.stale", json!({}));
        assert_eq!(shown["result"]["usage_notice_up"], true, "{shown}");
        assert!(shown["result"]["buttons"]["craft_stale:update_all"].is_array(), "Update all shows: {shown}");
        let (Some(stale), Some(usage)) = (crate::scenario::rect_of("craft_stale:notice"), crate::scenario::rect_of("toast:usage_stats")) else {
            panic!("both notices are drawn: {shown}");
        };
        assert!(!stale.intersects(usage), "{stale:?} clear of {usage:?}");
    }

    #[test]
    fn a_part_of_two_bodies_goes_to_simulate_whole_and_manufacture_asks_which() {
        let mut h = plate();
        h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 30, "corner": [25, 15, 8], "body_name": "Post", "operation": "new"})).unwrap();
        let made = h.app.run("component.from_bodies", json!({"bodies": ["Plate"]})).unwrap();
        let part = made["components"][0]["component"].as_u64().unwrap();
        h.app.run("component.move_bodies", json!({"bodies": ["Post"], "component": part})).unwrap();
        h.frames(2);
        let bodies = crate::context_menu::component_bodies(&h.app, part);
        assert_eq!(bodies.len(), 2, "{bodies:?}");
        let item = super::menu(&h.app, super::Target::Component(part, &bodies)).expect("Send to");
        assert_eq!(item.children[1].children.len(), 2, "Manufacture lists the part's bodies");
        let one = h.call("engine.execute", json!({"command": "craft.send_to", "params": {"to": "manufacture", "component": part}}));
        assert_eq!(one["ok"], false, "{one}");
        let reply = h.call("engine.execute", json!({"command": "craft.send_to", "params": {"to": "simulate", "component": part}}));
        assert_eq!(reply["ok"], true, "{reply}");
        assert_eq!(reply["result"]["bodies"].as_array().map(Vec::len), Some(2), "{reply}");
        // The board comes from the part's largest flat face: the plate's top.
        assert_eq!(super::board_face(&h.app, &bodies).map(|(b, _)| b).as_deref(), Some("Plate"));
    }

    /// Plate and a Post standing on it.
    fn plate_and_post() -> Harness {
        let mut h = plate();
        let made = h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 30, "corner": [25, 15, 8], "body_name": "Post", "operation": "new"}));
        assert!(made.is_ok(), "the post: {made:?}");
        h.frames(2);
        h
    }

    fn send_to(h: &mut Harness, params: serde_json::Value) -> serde_json::Value {
        h.call("engine.execute", json!({"command": "craft.send_to", "params": params}))
    }

    #[test]
    fn a_second_body_for_manufacture_is_a_choice_and_replace_takes_the_others_out() {
        let mut h = plate_and_post();
        let first = send_to(&mut h, json!({"to": "manufacture", "body": "Plate"}));
        assert_eq!(first["ok"], true, "{first}");
        // A script must say how; a menu asks on Manufacture's strip.
        let refused = send_to(&mut h, json!({"to": "manufacture", "body": "Post"}));
        assert_eq!(refused["ok"], false, "{refused}");
        assert!(refused.to_string().contains("join"), "{refused}");
        super::interactive(&mut h.app, &json!({"to": "manufacture", "body": "Post"}));
        let status = h.call("manufacture.execute", json!({"command": "link.status"}));
        assert_eq!(status["result"]["asking"]["others"], json!(["Plate"]), "{status}");
        let added = h.call("manufacture.execute", json!({"command": "answer", "join": "setup"}));
        assert_eq!(added["result"]["bodies"], json!(["Plate", "Post"]), "{added}");
        assert_eq!(added["result"]["setup"], true, "{added}");
        assert_eq!(crate::cam_link::linked_body(&h.app).as_deref(), Some("Plate, Post"));
        // Replace: the other body leaves.
        let replaced = send_to(&mut h, json!({"to": "manufacture", "body": "Plate", "join": "replace"}));
        assert_eq!(replaced["result"]["removed"], json!(["Post"]), "{replaced}");
        assert_eq!(replaced["result"]["bodies"], json!(["Plate"]), "{replaced}");
    }

    #[test]
    fn a_closed_stale_notice_stays_closed_until_another_workspace_goes_stale() {
        let mut h = plate_and_post();
        let sent = send_to(&mut h, json!({"to": "simulate", "body": "Plate"}));
        assert_eq!(sent["ok"], true, "{sent}");
        h.frames(3);
        let sent = send_to(&mut h, json!({"to": "manufacture", "body": "Post"}));
        assert_eq!(sent["ok"], true, "{sent}");
        h.call("manufacture.execute", json!({"command": "auto", "on": false}));
        crate::workspace::enter(&mut h.app, "design").unwrap();
        h.frames(2);
        h.app.run("parameters.change", json!({"name": "L", "expression": "75 mm"})).unwrap();
        h.frames(2);
        assert_eq!(crate::craft_stale::stale(&h.app), [Craft::Simulate]);
        // Closed, as its × does.
        h.app.craft_workspaces.stale_closed = crate::craft_stale::stale(&h.app);
        let shown = h.call("crafts.stale", json!({}));
        assert_eq!(shown["result"]["closed"], true, "{shown}");
        // The post changes: Manufacture goes stale too, and the notice is back.
        h.app.run("solid.box", json!({"length": 4, "width": 4, "height": 10, "corner": [28, 18, 30], "operation": "cut", "targets": ["Post"]})).unwrap();
        h.frames(2);
        let shown = h.call("crafts.stale", json!({}));
        assert_eq!(shown["result"]["closed"], false, "{shown}");
        assert_eq!(shown["result"]["stale"], json!(["manufacture", "simulate"]), "{shown}");
        crate::craft_stale::update_all(&mut h.app).unwrap();
        h.frames(2);
        assert!(crate::craft_stale::stale(&h.app).is_empty());
        assert!(h.app.craft_workspaces.stale_closed.is_empty(), "up to date: the next change shows it again");
    }

    /// The links are kept with their hash in the design's file: a reopened design knows
    /// Manufacture is out of date before Manufacture opens its setups (P17). CamCraft is not
    /// made in unit tests, so the design's file is given the link as a save keeps it.
    #[test]
    fn a_reopened_design_knows_manufacture_is_stale_before_manufacture_opens() {
        let mut h = plate_and_post();
        let sent = send_to(&mut h, json!({"to": "manufacture", "body": "Post"}));
        assert_eq!(sent["ok"], true, "{sent}");
        let link = crate::cam_link::kept(&h.app).expect("the link");
        h.app.session.doc_mut().metadata.0.insert(crate::craft_keep::KEY.to_owned(), json!({crate::craft_keep::CAM_LINK: link}));
        // As opened again: Manufacture has not opened the work.
        h.app.craft_workspaces.cam = crate::cam_link::State::default();
        crate::workspace::enter(&mut h.app, "design").unwrap();
        h.frames(2);
        assert!(crate::craft_stale::stale(&h.app).is_empty(), "as saved");
        assert!(crate::cam_link::badge(&h.app, "Post").is_some_and(|b| b.fill != solidcraft_theme::Tokens::get().warning));
        h.app.run("solid.box", json!({"length": 4, "width": 4, "height": 10, "corner": [28, 18, 30], "operation": "cut", "targets": ["Post"]})).unwrap();
        h.frames(2);
        assert!(crate::cam_link::linked_body(&h.app).is_none(), "Manufacture has not opened the setups");
        assert_eq!(crate::craft_stale::stale(&h.app), [Craft::Manufacture]);
        assert!(crate::cam_link::badge(&h.app, "Post").is_some_and(|b| b.fill == solidcraft_theme::Tokens::get().warning), "the body's badge warns");
        assert!(crate::cam_link::badge(&h.app, "Plate").is_none());
        // Update all: taken when Manufacture opens them.
        crate::craft_stale::update_all(&mut h.app).unwrap();
        h.frames(1);
        assert!(crate::craft_stale::stale(&h.app).is_empty());
    }
}
