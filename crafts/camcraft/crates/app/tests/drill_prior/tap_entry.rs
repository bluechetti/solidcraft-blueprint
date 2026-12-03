//! A tap's way in (#5180): a tap cuts only the thread form, between the
//! hole's minor and major diameters, so the hole must be drilled to the
//! tap-drill size before it. A Drill operation that taps a hole the
//! program ahead has not opened - nothing drilled, a drill narrower than
//! the thread's minor diameter, or a Drill moved after it - is refused by
//! name at generate, as #992 refuses a thread mill; the same tap after a
//! tap drill generates, verifies clean and posts. A stock-source tap
//! reads its own material as the stock, and a setup with no stock is
//! never air: only the program ahead can open the hole there.
//!
//! Provenance: public handbook tapping (the tap-drill hole is made first,
//! at least to the minor diameter, deeper than the thread; the minor
//! cylinder is #266's, M8 x 1.25: minor 6.647 mm); our own fixtures.
//! It reads the prior grid this suite covers, so it joins it (#5180).

use flecs_ecs::prelude::World;

use camcraft_app::commands::{CreateOperation, GenerateOperation, History, ReorderOperation};
use camcraft_app::drilling::CycleChoice;
use camcraft_app::model;
use camcraft_app::operation::{self, OpParams, OpStatus, SrcRef};
use camcraft_app::posting;
use camcraft_app::tools::Tool;

use crate::thread_support::*;

const TAP: &str = "TAP-M8";

/// An M8 x 1.25 tap: the catalog's M6 tap at the M8 size.
fn tap_m8() -> Tool {
    Tool { diameter: 8.0, shank_d: 8.0, pitch: 1.25, flute_len: 25.0, ..catalog_tool("TAP-M6") }
}

fn tap_world() -> (World, History) {
    bare_world(R_M8, &[(TAP, tap_m8())])
}

/// The tap: a Drill operation with the tap cycle (`cycle`) into the M8
/// hole at the origin, down to the thread's floor.
fn tap_params(cycle: CycleChoice) -> OpParams {
    let mut p = drill(4.0, FLOOR);
    if let OpParams::Drill { cycle: c, .. } = &mut p {
        *c = cycle;
    }
    p
}

/// Create "Tap1" and generate it: the refusal's words, or empty when it generated.
fn try_tap(world: &World, history: &mut History, cycle: CycleChoice) -> String {
    try_tap_from(world, history, cycle, SrcRef::Entity("disc".into()))
}

/// [`try_tap`] with the operation's source `src`.
fn try_tap_from(world: &World, history: &mut History, cycle: CycleChoice, src: SrcRef) -> String {
    let op = CreateOperation::new(world, "Tap1", TAP, src, tap_params(cycle));
    history.execute(world, op.expect("an undrilled tap is a valid operation to make"));
    generate(world, history)
}

fn generate(world: &World, history: &mut History) -> String {
    match GenerateOperation::new(world, "Tap1") {
        Ok(cmd) => {
            history.execute(world, cmd);
            String::new()
        }
        Err(e) => e.to_string(),
    }
}

fn status(world: &World, name: &str) -> OpStatus {
    operation::status_of(world, &model::find_by_name(world, name).expect("op"))
}

#[test]
fn a_tap_with_nothing_drilled_ahead_is_refused_by_name() {
    for cycle in [CycleChoice::Tap, CycleChoice::FloatingTap, CycleChoice::Auto] {
        let (world, mut history) = tap_world();
        let msg = try_tap(&world, &mut history, cycle);
        assert!(msg.contains("Tap1") && msg.contains("the hole at (0.000, 0.000) is not drilled yet"), "{cycle:?}: {msg}");
        assert!(msg.contains("add a drilling operation of at least the 6.647 mm minor diameter"), "{cycle:?}: {msg}");
        assert_eq!(status(&world, "Tap1"), OpStatus::Never, "{cycle:?}: no path is cached for a refused tap");
        assert!(!posting::verification_gate(&world).is_empty(), "{cycle:?}: nothing posts");
    }
}

#[test]
fn a_tap_drill_ahead_opens_the_hole_and_the_tap_generates() {
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, tap_drill_for(R_M8), DRILL_FLOOR);
    assert_eq!(try_tap(&world, &mut history, CycleChoice::Tap), "", "the drilled tap generates");
    assert_eq!(status(&world, "Tap1"), OpStatus::Ok);
    assert_eq!(posting::verification_gate(&world), Vec::<String>::new(), "the post gate");
}

#[test]
fn a_drill_narrower_than_the_minor_diameter_or_too_shallow_is_refused() {
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, 5.0, DRILL_FLOOR);
    let msg = try_tap(&world, &mut history, CycleChoice::Tap);
    assert!(msg.contains("not drilled yet") && msg.contains("stands at z 20.000"), "{msg}");
    // The tap drill's point ends above the tap's own lowest point.
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, tap_drill_for(R_M8), FLOOR + 1.0);
    let msg = try_tap(&world, &mut history, CycleChoice::Tap);
    assert!(msg.contains("not drilled yet") && msg.contains("above the tap's lowest point"), "{msg}");
}

#[test]
fn moving_the_drill_after_the_tap_marks_it_stale_and_refuses_it() {
    let (world, mut history) = tap_world();
    drill_ahead(&world, &mut history, tap_drill_for(R_M8), DRILL_FLOOR);
    assert_eq!(try_tap(&world, &mut history, CycleChoice::Tap), "");
    assert_eq!(status(&world, "Tap1"), OpStatus::Ok);
    history.execute(&world, ReorderOperation::new(&world, "Drill1", "Tap1", true).expect("reorder"));
    assert_eq!(status(&world, "Tap1"), OpStatus::Stale, "the program ahead of the tap changed");
    assert!(!posting::verification_gate(&world).is_empty(), "a stale tap does not post");
    let msg = generate(&world, &mut history);
    assert!(msg.contains("not drilled yet"), "{msg}");
}

#[test]
fn a_tap_into_a_hole_the_stock_already_has_needs_no_drill_ahead() {
    // Stock made from the model: the M8 hole is in the raw stock at its
    // minor diameter, so the tap has air to enter with nothing cut ahead.
    use camcraft_app::commands::{AddTool, ImportModel, SetStock};
    use camcraft_app::schema::Location;
    use camcraft_app::stock::StockShape;
    let world = camcraft_app::world::new_world();
    let mut history = History::default();
    history.execute(&world, AddTool::new(&world, TAP, tap_m8()).expect("tool"));
    history.execute(&world, ImportModel::from_mesh("disc", disc_with_hole(R_M8)));
    let stock = SetStock::new(&world, StockShape::FromModel { source: "disc".into() }, Location::default());
    history.execute(&world, stock.expect("stock from the model"));
    assert_eq!(try_tap(&world, &mut history, CycleChoice::Tap), "", "the stock's own hole is open to the tap");
    assert_eq!(status(&world, "Tap1"), OpStatus::Ok);
}

/// #5180 review: a stock-source tap's material is the stock itself. With
/// nothing drilled it is refused; after a stock-source tap drill it
/// generates and posts.
#[test]
fn a_stock_source_tap_is_judged_on_its_own_material() {
    let (world, mut history) = tap_world();
    let msg = try_tap_from(&world, &mut history, CycleChoice::Tap, SrcRef::Stock);
    assert!(msg.contains("Tap1") && msg.contains("not drilled yet") && msg.contains("stands at z 20.000"), "{msg}");

    let (world, mut history) = tap_world();
    let d = tap_drill_for(R_M8);
    history.execute(&world, camcraft_app::commands::AddTool::new(&world, DRILL, tap_drill(d)).expect("drill"));
    let op = CreateOperation::new(&world, "Drill1", DRILL, SrcRef::Stock, drill(d * 0.5, DRILL_FLOOR));
    history.execute(&world, op.expect("create drill"));
    history.execute(&world, GenerateOperation::new(&world, "Drill1").expect("generate drill"));
    assert_eq!(try_tap_from(&world, &mut history, CycleChoice::Tap, SrcRef::Stock), "", "the drilled stock-source tap generates");
    assert_eq!(posting::verification_gate(&world), Vec::<String>::new(), "the post gate");
}

/// #5180 review: a setup with no stock is never air. The tap is refused
/// by name: nothing tells that the hole is drilled.
#[test]
fn a_tap_in_a_setup_with_no_stock_is_refused_by_name() {
    use camcraft_app::commands::{AddTool, ImportModel};
    let world = camcraft_app::world::new_world();
    let mut history = History::default();
    history.execute(&world, AddTool::new(&world, TAP, tap_m8()).expect("tool"));
    history.execute(&world, ImportModel::from_mesh("disc", disc_with_hole(R_M8)));
    let msg = try_tap(&world, &mut history, CycleChoice::Tap);
    assert!(msg.contains("Tap1") && msg.contains("not drilled yet") && msg.contains("no stock"), "{msg}");
}
