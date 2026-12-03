//! #4422: our microARC wrap fixture, posted through the document and a setup.
//! Provenance: our own commands, fixture, and built-in posts.

use super::wrap_world;
use camcraft_app::commands::{CreateSetup, GenerateOperation, History, SelectPost, SetSetupPost};
use camcraft_app::schema::PostRef;
use camcraft_app::{posting, setup};
use flecs_ecs::prelude::World;
use std::path::Path;

fn executable_lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .expect("posted NC")
        .lines()
        .filter(|line| !line.starts_with('('))
        .map(str::to_owned)
        .collect()
}

fn regenerate(world: &World, history: &mut History) {
    for (name, _) in setup::operation_order(world) {
        history.execute(world, GenerateOperation::new(world, &name).expect("regenerate for the selected post"));
    }
}

#[test]
fn wrapped_document_post_matches_the_setup_post() {
    let world = wrap_world();
    let dir = tempfile::tempdir().expect("post output directory");
    let document_nc = dir.path().join("document.nc");
    let setup_nc = dir.path().join("setup.nc");
    let default_nc = dir.path().join("default.nc");
    let pathpilot = PostRef::Named("Tormach PathPilot".into());
    assert!(setup::names(&world).is_empty(), "the document has no setup");

    posting::post_mounts(&world, &document_nc).expect("explicit document PathPilot posts");
    let mut h = History::default();
    h.execute(&world, SelectPost::new(&world, PostRef::Builtin).expect("select default Fanuc"));
    regenerate(&world, &mut h);
    let verify = posting::verification_report(&world);
    assert!(verify.problems.is_empty(), "{:?}", verify.problems);
    let refusal = posting::post_mounts(&world, &default_nc).expect_err("Fanuc refuses the wrap");
    assert!(!default_nc.exists(), "a refusal writes no program");

    h.execute(&world, CreateSetup::new(&world, Some("Wrap"), None).expect("create setup"));
    h.execute(&world, SetSetupPost::new(&world, "Wrap", Some(pathpilot)).expect("select setup PathPilot"));
    regenerate(&world, &mut h);
    posting::post_mounts(&world, &setup_nc).expect("explicit setup PathPilot posts");
    let document = executable_lines(&document_nc);
    assert_eq!(document, executable_lines(&setup_nc));
    assert!(document.iter().any(|line| line.starts_with("G93 G1")));
    assert!(document.iter().any(|line| line.split_whitespace().any(|word| word.starts_with('A'))));
    assert!(!document.iter().any(|line| line.split_whitespace().any(|word| word.starts_with('B'))));

    assert!(refusal.contains("tilted move commands B - the machine states no B rotary"), "{refusal}");
    assert!(refusal.contains("Fanuc") && refusal.contains("Tormach PathPilot"), "{refusal}");
}
