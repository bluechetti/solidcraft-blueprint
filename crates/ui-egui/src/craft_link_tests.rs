//! The live link from Design to Simulate, on a bracket made by commands: what FieldCraft takes,
//! how its picks follow the design's edits, and what it refuses.

use blueprint_crafts::sim::ModelApp;
use blueprint_crafts::sim_core::engine::cmd::link::broken;
use blueprint_crafts::sim_core::geometry::linked::face_centres;
use serde_json::{Value, json};

use crate::scenario::Harness;

/// An L bracket: a base `L` long (a parameter, 60 mm), 40 wide and 8 thick, with an upright 8
/// thick and 40 tall at x = 0. Named `Bracket`.
fn bracket() -> Harness {
    let mut h = Harness::new();
    h.app.run("parameters.add", json!({"name": "L", "expression": "60 mm"})).unwrap();
    h.app.run("solid.box", json!({"length": "L", "width": 40, "height": 8, "corner": [0, 0, 0], "body_name": "Bracket"})).unwrap();
    h.app.run("solid.box", json!({"length": 8, "width": 40, "height": 40, "corner": [0, 0, 0], "operation": "join", "targets": ["Bracket"]})).unwrap();
    h.frames(2);
    h
}

fn execute(h: &mut Harness, command: &str, params: Value) -> Value {
    h.call("engine.execute", json!({"command": command, "params": params}))
}

fn sim(h: &mut Harness) -> &mut ModelApp {
    h.app.craft_workspaces.hosts.simulate_app().expect("Simulate is made")
}

/// Send the bracket to Simulate and let FieldCraft take it.
fn send(h: &mut Harness) -> Value {
    let reply = execute(h, "craft.simulate", json!({"body": "Bracket"}));
    assert_eq!(reply["ok"], true, "{reply}");
    h.frames(3);
    reply["result"].clone()
}

/// The name of the bracket's face in FieldCraft whose centre scores highest by `score`.
fn face_by(h: &mut Harness, score: impl Fn([f64; 3]) -> f64) -> String {
    let design = sim(h).session.design.clone().expect("FieldCraft has the bracket");
    let shape = design.body("Bracket").expect("the bracket");
    let centres = face_centres(shape).unwrap();
    let best = shape
        .faces()
        .iter()
        .zip(centres)
        .filter_map(|(f, c)| c.map(|c| (score(c), f.name.clone())))
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap();
    best.1
}

/// Sets `end` (the base's far end) and `back` (the upright's back), a fixed support on `back` and
/// a pressure on `end`.
fn loads(h: &mut Harness) -> (String, String) {
    let end = face_by(h, |c| c[0]);
    let back = face_by(h, |c| -c[0] - (c[2] - 20.0).abs());
    let sim = sim(h);
    sim.run("model.set.create", json!({"name": "end", "geometry": [{"body": "Bracket", "face": end}]})).unwrap();
    sim.run("model.set.create", json!({"name": "back", "geometry": [{"body": "Bracket", "face": back}]})).unwrap();
    sim.run("model.boundary_condition.create", json!({"name": "clamp", "type": "fixed", "target": {"set": "back"}})).unwrap();
    sim.run("model.load.create", json!({"name": "push", "type": "pressure", "set": "end", "magnitude": 1.0})).unwrap();
    (end, back)
}

/// The outcomes FieldCraft gave each set's face at the last update, by set.
fn outcomes(h: &mut Harness) -> Vec<(String, String, String)> {
    let last = h.app.craft_workspaces.link.last_reply().cloned().unwrap_or(Value::Null);
    last["outcomes"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|o| (o["owner"].as_str().unwrap_or_default().to_owned(), o["face"].as_str().unwrap_or_default().to_owned(), o["outcome"].as_str().unwrap_or_default().to_owned()))
        .collect()
}

/// Edit the design back in Design, then come back to Simulate and take the change.
fn edit_and_update(h: &mut Harness, edit: impl FnOnce(&mut Harness)) {
    h.call("ui.workspace", json!({"workspace": "design"}));
    edit(h);
    h.frames(2);
    h.call("ui.workspace", json!({"workspace": "simulate"}));
    h.frames(2);
    assert!(h.app.craft_workspaces.link.changed(), "Simulate says the design changed");
    crate::craft_link::update_now(&mut h.app).unwrap();
    h.frames(3);
    assert!(!h.app.craft_workspaces.link.changed(), "the change is taken");
}

#[test]
fn a_sent_body_arrives_with_every_face_and_its_persistent_name() {
    let mut h = bracket();
    let reply = send(&mut h);
    assert_eq!(reply["bodies"], json!(["Bracket"]));
    assert_eq!(reply["model"], "new");
    assert_eq!(crate::craft_workspaces::active(&h.app), Some(crate::craft_workspaces::Craft::Simulate), "Simulate is shown");
    let id = crate::craft_link::design_id(&h.app.session).expect("the design has its permanent id");
    assert_eq!(reply["design_id"], json!(id));
    let world = crate::open_meshing::session_world(&h.app.session);
    let source = world.body("Bracket").unwrap();
    let names = solidcraft_engine::doc::naming::face_names(source);
    let design = sim(&mut h).session.design.clone().expect("FieldCraft has geometry");
    let shape = design.body("Bracket").expect("the bracket, by its name");
    let taken: Vec<&str> = shape.faces().iter().map(|f| f.name.as_str()).collect();
    assert_eq!(taken.len(), source.body.face_count(), "a face for each B-rep face");
    assert_eq!(taken, names.iter().map(String::as_str).collect::<Vec<_>>(), "with SolidCraft's names, in its order");
    assert_eq!(reply["faces"], json!(taken.len()));
    for (i, f) in shape.faces().iter().enumerate() {
        assert_eq!(f.exact, solidcraft_engine::doc::naming::face_name_exact(source, i), "{}", f.name);
    }
    let link = sim(&mut h).session.sources.link.clone().expect("the study keeps its link");
    assert_eq!((link.source_id.as_str(), link.app.as_str()), (id.as_str(), "solidcraft"));
    assert_eq!(link.bodies.len(), 1);
    assert_eq!(link.bodies[0].feature, Some(source.feature));
    assert!(sim(&mut h).session.sources.design.is_none(), "no design file: the geometry is the link's");
    // The browser badges the body that has a live study.
    assert!(crate::craft_link::badge(&h.app, "Bracket").is_some());
    assert!(crate::craft_link::badge(&h.app, "Other").is_none());
    // Sending it again is the same study: nothing to ask.
    let again = execute(&mut h, "craft.simulate", json!({"body": "Bracket"}));
    assert_eq!(again["result"]["model"], "kept", "{again}");
}

#[test]
fn a_load_on_a_named_face_stays_exact_through_a_hole_and_a_longer_base() {
    let mut h = bracket();
    send(&mut h);
    let (end, back) = loads(&mut h);
    edit_and_update(&mut h, |h| {
        h.app.run("solid.hole", json!({"position": [40, 20, 8], "diameter": 6})).unwrap();
        h.app.run("parameters.change", json!({"name": "L", "expression": "75 mm"})).unwrap();
    });
    let got = outcomes(&mut h);
    assert!(got.contains(&("set `end`".into(), end.clone(), "exact".into())), "{got:?}");
    assert!(got.contains(&("set `back`".into(), back.clone(), "exact".into())), "{got:?}");
    assert!(broken(&sim(&mut h).session).is_empty());
    // The end face moved with the longer base, and FieldCraft has the new one.
    let now = face_by(&mut h, |c| c[0]);
    assert_eq!(now, end, "the far end is still the face the load is on");
    let design = sim(&mut h).session.design.clone().unwrap();
    let shape = design.body("Bracket").unwrap();
    let at = face_centres(shape).unwrap()[shape.face_index(&end).unwrap() as usize].unwrap();
    assert!((at[0] - 75.0).abs() < 1e-6, "at the new length: {at:?}");
    assert!(shape.faces().len() > 8, "the hole's faces came too: {}", shape.faces().len());
}

/// A longer base moves the meshed end face: its old mesh lies on no face of the design there,
/// which remeshing takes. No face was renamed, so nothing says one was.
#[test]
fn a_meshed_face_that_moved_is_not_reported_renamed() {
    let mut h = bracket();
    send(&mut h);
    let meshed = sim(&mut h).run("mesh.tet.generate", json!({"size": 4.0, "order": "linear"}));
    assert!(meshed.is_ok(), "{meshed:?}");
    edit_and_update(&mut h, |h| {
        h.app.run("parameters.change", json!({"name": "L", "expression": "80 mm"})).unwrap();
    });
    let status = h.call("simulate.execute", json!({"command": "link.status", "params": {}}));
    let warnings = status["result"]["last"]["warnings"].to_string();
    assert!(!warnings.contains("renamed") && !warnings.contains("another face"), "{status}");
}

#[test]
fn a_cut_away_face_breaks_its_load_by_name_and_solving_is_refused() {
    let mut h = bracket();
    send(&mut h);
    let (end, _) = loads(&mut h);
    edit_and_update(&mut h, |h| {
        // The far end is cut off: the base now ends at a face of the cut.
        h.app.run("solid.box", json!({"length": 20, "width": 50, "height": 20, "corner": [50, -5, -5], "operation": "cut", "targets": ["Bracket"]})).unwrap();
    });
    let got = outcomes(&mut h);
    assert!(got.contains(&("set `end`".into(), end.clone(), "missing".into())), "{got:?}");
    let gone = broken(&sim(&mut h).session);
    assert_eq!(gone.len(), 1, "{gone:?}");
    assert_eq!(gone[0].users, ["load `push`"]);
    assert!(gone[0].message().contains(&end), "names the face: {}", gone[0].message());
    let was = gone[0].was_at.expect("where it was");
    assert!((was[0] - 60.0).abs() < 1e-6, "{was:?}");
    // The set keeps the face: nothing is dropped.
    let set = sim(&mut h).session.model.sets().get("end").cloned().unwrap();
    assert!(set.geometry.iter().any(|g| g.entity.name() == Some(end.as_str())));
    let refused = sim(&mut h).run("solve.static", json!({"step": "any"})).unwrap_err();
    assert!(refused.contains(&end) && refused.contains("push") && refused.contains("pick the face again or remove it"), "{refused}");
    // Re-picking the new end face clears it.
    let new_end = face_by(&mut h, |c| c[0]);
    let item = blueprint_crafts::sim::selection::Item::Geometry(blueprint_crafts::sim_core::model::GeometryRef::face("Bracket", new_end.clone()).unwrap());
    sim(&mut h).select([item], blueprint_crafts::sim::selection::Mode::Replace);
    crate::craft_link::repick_first(&mut h.app).unwrap();
    assert!(broken(&sim(&mut h).session).is_empty());
    let set = sim(&mut h).session.model.sets().get("end").cloned().unwrap();
    assert_eq!(set.geometry.iter().filter_map(|g| g.entity.name()).collect::<Vec<_>>(), [new_end.as_str()]);
    let refused = sim(&mut h).run("solve.static", json!({"step": "any"})).unwrap_err();
    assert!(!refused.contains("no longer has"), "refused for its own reasons now: {refused}");
}

#[test]
fn a_removed_broken_pick_takes_its_load_with_it() {
    let mut h = bracket();
    send(&mut h);
    loads(&mut h);
    edit_and_update(&mut h, |h| {
        h.app.run("solid.box", json!({"length": 20, "width": 50, "height": 20, "corner": [50, -5, -5], "operation": "cut", "targets": ["Bracket"]})).unwrap();
    });
    assert_eq!(broken(&sim(&mut h).session).len(), 1);
    crate::craft_link::remove_first(&mut h.app).unwrap();
    assert!(broken(&sim(&mut h).session).is_empty());
    let model = &sim(&mut h).session.model;
    assert!(model.sets().get("end").is_none() && model.loads().get("push").is_none(), "the set and its load are gone");
    assert!(model.boundary_conditions().get("clamp").is_some(), "the rest stays");
}

#[test]
fn a_face_a_groove_splits_takes_every_piece_and_whole_again_is_merged() {
    let mut h = bracket();
    send(&mut h);
    let top = face_by(&mut h, |c| -(c[2] - 8.0).abs() + c[0] * 1e-3);
    sim(&mut h).run("model.set.create", json!({"name": "top", "geometry": [{"body": "Bracket", "face": top}]})).unwrap();
    let mut groove = 0;
    edit_and_update(&mut h, |h| {
        let made = h.app.run("solid.box", json!({"length": 4, "width": 50, "height": 3, "corner": [30, -5, 6], "operation": "cut", "targets": ["Bracket"]})).unwrap();
        groove = made["feature"].as_u64().unwrap();
    });
    let got = outcomes(&mut h);
    assert!(got.contains(&("set `top`".into(), top.clone(), "split".into())), "{got:?}");
    let set = sim(&mut h).session.model.sets().get("top").cloned().unwrap();
    let pieces: Vec<&str> = set.geometry.iter().filter_map(|g| g.entity.name()).collect();
    assert!(pieces.len() >= 2, "every piece: {pieces:?}");
    let piece = pieces[0].to_owned();
    // Picking one piece, then filling the groove: the piece is the whole face again.
    sim(&mut h).run("model.set.create", json!({"name": "piece", "geometry": [{"body": "Bracket", "face": piece}]})).unwrap();
    edit_and_update(&mut h, |h| {
        h.app.run("timeline.suppress", json!({"feature": groove})).unwrap();
    });
    let got = outcomes(&mut h);
    assert!(got.iter().any(|(owner, face, outcome)| owner == "set `piece`" && *face == piece && outcome == "merged"), "{got:?}");
    assert!(broken(&sim(&mut h).session).is_empty());
}

#[test]
fn a_study_saved_and_opened_again_links_to_the_open_design() {
    let mut h = bracket();
    send(&mut h);
    let (end, _) = loads(&mut h);
    let dir = std::env::temp_dir().join(format!("solidcraft-craft-link-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bracket.fieldcraft");
    sim(&mut h).run("file.save", json!({"path": path})).unwrap();
    sim(&mut h).run("file.new", json!({})).unwrap();
    assert!(sim(&mut h).session.sources.link.is_none());
    sim(&mut h).run("file.open", json!({"path": path})).unwrap();
    let link = sim(&mut h).session.sources.link.clone().expect("the link came back with the study");
    assert_eq!(Some(link.source_id), crate::craft_link::design_id(&h.app.session));
    h.frames(4);
    assert!(sim(&mut h).session.design.is_some(), "linked again: the design is open");
    let got = outcomes(&mut h);
    assert!(got.contains(&("set `end`".into(), end, "exact".into())), "{got:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// The study's link is kept beside it in the design's file: a reopened design knows the study is
/// out of date before Simulate opens it.
#[test]
fn a_reopened_design_knows_its_study_is_stale_before_simulate_opens_it() {
    let mut h = bracket();
    send(&mut h);
    h.call("ui.workspace", json!({"workspace": "design"}));
    h.frames(2);
    let dir = std::env::temp_dir().join(format!("solidcraft-craft-reopen-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("bracket.sc");
    let saved = execute(&mut h, "file.save_as", json!({"path": path}));
    assert_eq!(saved["ok"], true, "{saved}");
    h.app.run("parameters.change", json!({"name": "L", "expression": "75 mm"})).unwrap();
    h.frames(2);
    let saved = execute(&mut h, "file.save", json!({}));
    assert_eq!(saved["ok"], true, "{saved}");
    let mut again = Harness::new();
    let opened = execute(&mut again, "doc.open", json!({"path": path}));
    assert_eq!(opened["ok"], true, "{opened}");
    again.frames(3);
    assert!(again.app.craft_workspaces.hosts.simulate_ref().is_none(), "Simulate has not opened the study");
    assert_eq!(crate::craft_stale::stale(&again.app), [crate::craft_workspaces::Craft::Simulate]);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_study_on_something_else_is_replaced_only_when_asked() {
    let mut h = bracket();
    h.app.run("solid.box", json!({"length": 10, "width": 10, "height": 10, "corner": [100, 0, 0], "body_name": "Other"})).unwrap();
    send(&mut h);
    loads(&mut h);
    let refused = execute(&mut h, "craft.simulate", json!({"body": "Other"}));
    assert_eq!(refused["ok"], false, "{refused}");
    assert!(sim(&mut h).session.model.loads().get("push").is_some(), "the study is as it was");
    // From the menu it asks in Simulate, and Replace takes the other body.
    crate::craft_link::simulate_interactive(&mut h.app, json!({"body": "Other"}));
    assert!(h.app.craft_workspaces.link.asking());
    crate::craft_link::answer_replace(&mut h.app, true);
    h.frames(3);
    let link = sim(&mut h).session.sources.link.clone().unwrap();
    assert_eq!(link.bodies[0].name, "Other");
    assert!(sim(&mut h).session.model.loads().is_empty(), "a new study");
}

#[test]
fn headless_craft_simulate_is_refused() {
    let mut s = solidcraft_engine::Session::default();
    let e = s.execute("craft.simulate", &json!({"body": "x"})).unwrap_err();
    assert!(e.to_string().contains("headless"), "{e}");
}
