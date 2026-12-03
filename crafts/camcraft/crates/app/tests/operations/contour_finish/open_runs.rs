//! #4308: the finish sequence on picked open runs (model-edge chains):
//! each radial band cuts every run fresh at its own allowance, in band
//! order, with the floor held at the operation's; rings and runs in one
//! pick list stay refused by name.
//! Provenance: the public issue contract and the synthetic block of the
//! parent suite.
//! Gate map: covers app::operation (generate), motion::machining2d
//! (contour_finish, contour_run_side), sim::verify.

use super::*;

/// The open model-edge chains on the block's top face, as picks. Only
/// the runs that the plain contour cuts alone are taken: the clearance
/// check refuses a run whose tool side reaches a wall, and that refusal
/// is not the subject of this suite.
fn top_runs(world: &World, count: usize) -> Vec<GeoSel> {
    let entity = model::find_by_name(world, "part").expect("part");
    let features = model::features_of(world, &entity).expect("features");
    feature::chains(&features)
        .into_iter()
        .filter(|chain| {
            !chain.closed && feature::chain_points(&features, chain).iter().all(|p| (p[2] - 20.0).abs() < 1e-6)
        })
        .map(|chain| GeoSel { entity: "part".into(), feature: FeatureSel::Chain(chain.id) })
        .filter(|sel| generate(world, SrcRef::Selection(vec![sel.clone()]), contour(None, None, 0)).is_ok())
        .take(count)
        .collect()
}

fn with_leave(mut params: OpParams, leave: f64) -> OpParams {
    if let OpParams::Contour { stock_to_leave, .. } = &mut params {
        *stock_to_leave = leave;
    }
    params
}

/// The cutting feed moves of a path, as (from, to) pairs.
fn cuts(path: &Toolpath) -> Vec<(Point3, Point3)> {
    path.moves.iter().filter(|m| m.kind == MoveKind::Feed).map(|m| (m.from, m.to)).collect()
}

fn near(a: &[(Point3, Point3)], b: &[(Point3, Point3)]) -> bool {
    let close = |p: Point3, q: Point3| (p.x - q.x).abs() + (p.y - q.y).abs() + (p.z - q.z).abs() < 1e-9;
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| close(x.0, y.0) && close(x.1, y.1))
}

#[test]
fn picked_open_runs_take_every_radial_band_in_order() {
    let (world, _h) = world();
    let runs = top_runs(&world, 2);
    assert_eq!(runs.len(), 2, "the fixture has two open top edges that the plain contour cuts");
    let src = SrcRef::Selection(runs);
    let f = ContourFinish { allowance: 0.3, passes: 1, spring_passes: 0 };
    let banded = generate(&world, src.clone(), contour(Some(f), Some(650.0), 0)).expect("open runs take the bands");
    // Each band is the plain contour generated again at its allowance.
    let rough = generate(&world, src.clone(), with_leave(contour(None, None, 0), 0.3)).expect("rough alone");
    let last = generate(&world, src.clone(), contour(None, None, 0)).expect("final alone");
    let all = cuts(&banded);
    let first_finish = banded
        .moves
        .iter()
        .filter(|m| m.kind == MoveKind::Feed)
        .position(|m| m.feed == Some(650.0))
        .expect("a finishing move");
    assert!(near(&all[..first_finish], &cuts(&rough)), "the rough band is the run set at S + A");
    assert!(near(&all[first_finish..], &cuts(&last)), "the finishing band is the run set at S");
    assert!(
        banded.moves.iter().filter(|m| m.kind == MoveKind::Feed).skip(first_finish).all(|m| m.feed == Some(650.0)),
        "every finishing cut rides the finish feed"
    );
    // The tool reaches clearance between the two bands.
    let feeds: Vec<usize> =
        banded.moves.iter().enumerate().filter(|(_, m)| m.kind == MoveKind::Feed).map(|(i, _)| i).collect();
    let (a, b) = (feeds[first_finish - 1], feeds[first_finish]);
    assert!(banded.moves[a..b].iter().any(|m| (m.to.z - 40.0).abs() < 1e-9), "no keep-down link across bands");
}

#[test]
fn the_finish_allowance_never_moves_the_floor_of_an_open_run() {
    let (world, _h) = world();
    let src = SrcRef::Selection(top_runs(&world, 1));
    let floor = |allowance: f64| {
        let f = ContourFinish { allowance, passes: 2, spring_passes: 1 };
        let path = generate(&world, src.clone(), contour(Some(f), None, 0)).expect("bands");
        path.moves.iter().filter(|m| m.kind == MoveKind::Feed).map(|m| m.to.z).fold(f64::INFINITY, f64::min)
    };
    let plain = generate(&world, src.clone(), contour(None, None, 0)).expect("plain");
    let base = plain.moves.iter().filter(|m| m.kind == MoveKind::Feed).map(|m| m.to.z).fold(f64::INFINITY, f64::min);
    assert!((base - FLOOR).abs() < 1e-9, "the fixture cuts down to the floor: {base}");
    for a in [0.0, 0.3, 1.2] {
        assert!((floor(a) - base).abs() < 1e-9, "allowance {a} moved the floor");
    }
}

#[test]
fn rings_and_runs_in_one_pick_list_stay_refused_by_name() {
    let (world, _h) = world();
    let SrcRef::Selection(mut picks) = hole(&world) else { panic!("picked hole") };
    picks.extend(top_runs(&world, 1));
    let err = generate(&world, SrcRef::Selection(picks), contour(Some(ContourFinish::DEFAULT), None, 0))
        .expect_err("rings and runs together");
    assert!(err.contains("finish sequence") && err.contains("not the two in one operation"), "{err}");
}

#[test]
fn open_runs_without_a_finish_sequence_keep_their_moves() {
    let (world, _h) = world();
    let src = SrcRef::Selection(top_runs(&world, 2));
    let plain = generate(&world, src.clone(), contour(None, None, 0)).expect("plain");
    let fed = generate(&world, src, contour(None, Some(650.0), 0)).expect("finish feed alone");
    assert_eq!(plain.moves, fed.moves, "a disabled finish sequence leaves the run path unchanged");
}
