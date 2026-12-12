//! #4444: a staged generation run with `finish_watched` counts its steps
//! into a shared progress counter while it works. A result marks the
//! counter complete (100 %); a cancel stops the job at its next cancel
//! point with a refusal and no path, and its counter stays below 100 %.
//! The counter only counts: the watched path equals the plain one.
//!
//! Provenance: our own fixtures (pocket_support's block with a pocket).
//!
//! Gate map (#4444): covers app::commands (operation generate),
//! app::operation (run_job), motion::progress, motion::cancel,
//! motion::machining3d (ladder).

mod pocket_support;

use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use camcraft_app::commands::{AddTool, CreateOperation, GenerateOperation, GenerationProgress, History, ImportModel, SetStock, StagedGeneration};
use camcraft_app::links::Links;
use camcraft_app::machining2d::{AdaptiveMethod, PocketStrategy};
use camcraft_app::machining3d::Entry3D;
use camcraft_app::operation::{Height, OpParams, SrcRef};
use camcraft_app::stock::StockShape;
use camcraft_app::tools::catalog;
use camcraft_app::world::new_world;
use flecs_ecs::prelude::World;
use pocket_support::{block_with_pocket, rounded_rect};

const TOOL: &str = "EM-0600-4FL";

/// A 60 x 40 x 20 block with a 34 x 16 pocket to z 14, roughed by a 3D
/// Adaptive "R1" in two 3 mm levels with the 6 mm end mill.
fn job() -> World {
    let world = new_world();
    let mut h = History::default();
    let part = block_with_pocket(30.0, 20.0, &rounded_rect(17.0, 8.0, 0.0, 1), 14.0, 20.0);
    h.execute(&world, ImportModel::from_mesh("part", part));
    h.execute(&world, SetStock::new(&world, StockShape::Box { dx: 60.0, dy: 40.0, dz: 20.0 }, Default::default()).expect("stock"));
    let t = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("catalog");
    h.execute(&world, AddTool::new(&world, TOOL, t).expect("tool"));
    let params = OpParams::Pocket3D {
        pass_start: Default::default(),
        links: Links::ROUGH3D,
        stepover: 2.0,
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(30.0),
        retract_z: Some(Height::fixed(25.0)),
        top_z: Height::fixed(20.0),
        bottom_z: Height::fixed(14.0),
        stepdown: 3.0,
        feed: 800.0,
        plunge_feed: 200.0,
        climb: true,
        strategy: PocketStrategy::Adaptive,
        entry: Entry3D::Helix,
        helix_radius: 1.0,
        rest_rough: false,
        optimal_load: camcraft_app::load::DEFAULT_OPTIMAL_LOAD,
        feed_opt: false,
        shell: false,
        method: AdaptiveMethod::Spiral,
        picks: Default::default(),
    };
    h.execute(&world, CreateOperation::new(&world, "R1", TOOL, SrcRef::Entity("part".into()), params).expect("create"));
    world
}

#[test]
fn a_watched_generation_counts_its_levels_and_ends_complete_with_the_same_path() {
    let world = job();
    let plain = GenerateOperation::new(&world, "R1").expect("generates");
    let progress = Arc::new(GenerationProgress::new());
    let watched = StagedGeneration::new(&world, "R1")
        .expect("stages")
        .finish_watched(Arc::new(AtomicBool::new(false)), Arc::clone(&progress))
        .expect("generates");
    let r = progress.reading();
    assert!(r.complete, "a result marks the counter complete");
    assert_eq!(r.percent, Some(100));
    // The job's two own steps and one per level (two levels at least).
    assert!(r.steps >= 4, "steps counted while it worked: {r:?}");
    assert!(r.total >= 4, "the level count was announced: {r:?}");
    let mut h = History::default();
    h.execute(&world, plain);
    let e = camcraft_app::model::find_by_name(&world, "R1").expect("op");
    let first = camcraft_app::model::toolpath_of(&world, &e).expect("path");
    h.undo(&world);
    h.execute(&world, watched);
    let second = camcraft_app::model::toolpath_of(&world, &e).expect("path");
    assert_eq!(first, second, "a progress report never changes the output");
}

#[test]
fn a_cancelled_generation_refuses_with_no_path_and_never_reads_complete() {
    let world = job();
    let progress = Arc::new(GenerationProgress::new());
    let result = StagedGeneration::new(&world, "R1")
        .expect("stages")
        .finish_watched(Arc::new(AtomicBool::new(true)), Arc::clone(&progress));
    let Err(err) = result else { panic!("a cancelled job must refuse") };
    assert!(err.to_string().contains("cancelled"), "{err}");
    let r = progress.reading();
    assert!(!r.complete, "a cancel is never a complete result");
    assert_eq!(r.steps, 1, "it stopped at its first cancel point: {r:?}");
    // Stopped before the generator announced a count: no percentage at all.
    assert!(r.percent.is_none_or(|p| p < 100), "{r:?}");
}
