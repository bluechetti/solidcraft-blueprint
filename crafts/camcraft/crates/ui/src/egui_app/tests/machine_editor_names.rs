//! #1119: the machine editor window and the machines pane's file editor
//! carry an accessible name on each input, over every shipped machine and
//! each blank kind, with the axis chain's new-axis form filled.
//! Provenance: our own tests; the sweep helper is `unnamed_inputs`.
//! Structural only: no golden PNG.

use super::machines_edit::{pick_kind, press, type_into};
use super::machines_pane::{harness_with_user_dir, open_machines};
use super::*;

/// The editor window over each shipped machine: every input has a name.
#[test]
fn the_machine_editor_window_names_every_input_of_each_shipped_machine() {
    let mut checked = 0;
    for entry in camcraft_app::machine::library::builtins() {
        let mut state = crate::state::State::new();
        state.pending.push_back(CommandKind::LoadBuiltinMachine(entry.name.clone()));
        state.drain_actions();
        let Some(m) = camcraft_app::machine::of(&state.world).1 else { continue };
        let h = super::machine_wire_edm::editor_harness(m, "sweep.mch");
        let (bad, seen) = super::super::fixture_plate_tests::unnamed_inputs(&h);
        assert!(seen >= 1, "{}: only {seen} inputs found", entry.name);
        assert!(bad.is_empty(), "{}: unnamed inputs {bad:?}", entry.name);
        checked += 1;
    }
    assert!(checked >= 3, "only {checked} shipped machines were swept");
}

/// The file editor over a new blank of each kind, with an A axis added.
#[test]
fn the_machine_file_editor_names_every_input_of_each_blank_kind() {
    for kind in ["mill", "lathe", "plasma", "waterjet", "laser"] {
        let dir = super::machines_edit::user_dir(&format!("names-{kind}"));
        let mut h = harness_with_user_dir(Some(dir));
        h.run();
        open_machines(&mut h);
        pick_kind(&mut h, "All", kind);
        press(&mut h, "New blank");
        if kind == "mill" {
            type_into(&mut h, "New axis", "a");
            press(&mut h, "Add axis");
        }
        let (bad, seen) = super::super::fixture_plate_tests::unnamed_inputs(&h);
        assert!(seen >= 3, "{kind}: only {seen} inputs found");
        assert!(bad.is_empty(), "{kind}: unnamed inputs {bad:?}");
    }
}
