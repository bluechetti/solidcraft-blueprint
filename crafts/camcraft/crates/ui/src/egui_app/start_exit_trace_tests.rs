//! The Trace's Start point / Exit point groups (#3325), driven through
//! the real page code: both groups sit on the tab where the Trace said
//! "Not taken" before, typed in model X and Y; a switch seeds a point,
//! Clear puts the automatic choice back, and Apply commits through the
//! command history - undo included. The Engrave still says by name that
//! it takes no pick (`kinds_without_a_picked_start_say_so_by_name`).
//! Provenance: our own page law; no vendor material consulted.

use super::*;

use crate::egui_app::op_tabs::has_section;
use crate::egui_app::start_exit_rows::NOT_TAKEN;

#[test]
fn the_trace_states_and_clears_its_start_and_exit() {
    let params = crate::operations::retype(&face(), kind("Trace"));
    assert!(matches!(params, OpParams::Trace { .. }), "the fixture is a Trace");
    let ty = params.kind();
    let mut state = opened(params);
    state.op_tab = if has_section(ty, SEC_LEADS) { SEC_LEADS } else { SEC_GEO };
    let mut harness = page(state);
    harness.run();
    for label in [START_GROUP, EXIT_GROUP] {
        assert_eq!(harness.query_all_by_label(label).count(), 1, "the Trace has the {label} group one time");
    }
    for label in ["Start point stated", "Exit point stated"] {
        assert!(harness.query_by_label(label).is_some(), "the Trace has {label}");
    }
    assert_eq!(harness.query_all_by_label_contains(NOT_TAKEN).count(), 0, "the Trace takes both picks");
    for r in ["Start X", "Start Y", "Exit X", "Exit Y", "Clear start", "Clear exit"] {
        assert!(harness.query_by_label(r).is_none(), "{r} waits for its switch");
    }
    assert_eq!(draft(&harness), (None, None), "drawing the tab writes no point");

    harness.get_by_label("Start point stated").click();
    harness.run();
    harness.get_by_label("Exit point stated").click();
    harness.run();
    assert!(same(draft(&harness).0, 0.0, 0.0) && same(draft(&harness).1, 0.0, 0.0), "each switch seeds its point");
    for r in ["Start X", "Start Y", "Exit X", "Exit Y", "Clear start", "Clear exit"] {
        assert!(harness.query_by_label(r).is_some(), "{r} is on the page");
    }
    assert_eq!(live(harness.state()), (None, None), "the world waits for Apply");

    harness.get_by_label("Apply").click();
    harness.run();
    harness.state_mut().drain_actions();
    assert!(same(live(harness.state()).0, 0.0, 0.0) && same(live(harness.state()).1, 0.0, 0.0), "Apply stores both picks");
    harness.get_by_label("Clear exit").click();
    harness.run();
    assert_eq!(draft(&harness).1, None, "Clear exit restores the automatic exit");
    assert!(same(draft(&harness).0, 0.0, 0.0), "the start stays");
    let st = harness.state_mut();
    assert!(st.history.undo(&st.world));
    assert_eq!(live(harness.state()), (None, None), "undo restores the automatic start and exit");
}
