//! The 3D Pocket and a face selection (#5184): the picked floor limits
//! where the pocket clears - the tool keeps inside the footprint of the
//! picked face - and a pick that cannot limit the clearing (a wall seen
//! edge-on) is refused by name, never read as the whole model. A 3D
//! Pocket on the whole entity still clears every pocket. The fixture is
//! a 100 x 60 x 20 block centred on the origin in XY, with two blind
//! pockets 5 mm deep: the left at X -40..-20, the right at X 10..40,
//! both Y -10..10.
//! Gate map: covers app::operation (finish_picks, generate: the 3D
//! Pocket arm).
//! Provenance: this suite's original fixture; the law is the Prime
//! Directive's "correct, or visibly refused".

use super::*;
use camcraft_app::geometry::{Mesh, Triangle};
use camcraft_app::links::Links;

const FLOOR: f64 = 15.0;
const TOP: f64 = 20.0;

/// Solid cells of the grid, meshed by their boundary faces (outward wound).
fn voxel_mesh(xs: &[f64], ys: &[f64], zs: &[f64], solid: impl Fn(usize, usize, usize) -> bool) -> Mesh {
    let (nx, ny, nz) = (xs.len() - 1, ys.len() - 1, zs.len() - 1);
    let at = |i: isize, j: isize, k: isize| {
        let inside = |v: isize, n: usize| v >= 0 && (v as usize) < n;
        inside(i, nx) && inside(j, ny) && inside(k, nz) && solid(i as usize, j as usize, k as usize)
    };
    let mut f = Vec::new();
    let mut quad = |c: [Point3; 4], n: [f64; 3]| {
        let (u, v) = ([c[1].x - c[0].x, c[1].y - c[0].y, c[1].z - c[0].z], [c[2].x - c[0].x, c[2].y - c[0].y, c[2].z - c[0].z]);
        let cr = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let c = if cr[0] * n[0] + cr[1] * n[1] + cr[2] * n[2] > 0.0 { c } else { [c[3], c[2], c[1], c[0]] };
        f.push(Triangle::new(c[0], c[1], c[2]));
        f.push(Triangle::new(c[0], c[2], c[3]));
    };
    let p = Point3::new;
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                if !solid(i, j, k) {
                    continue;
                }
                let (x0, x1, y0, y1, z0, z1) = (xs[i], xs[i + 1], ys[j], ys[j + 1], zs[k], zs[k + 1]);
                let (ii, jj, kk) = (i as isize, j as isize, k as isize);
                if !at(ii - 1, jj, kk) {
                    quad([p(x0, y0, z0), p(x0, y1, z0), p(x0, y1, z1), p(x0, y0, z1)], [-1.0, 0.0, 0.0]);
                }
                if !at(ii + 1, jj, kk) {
                    quad([p(x1, y0, z0), p(x1, y1, z0), p(x1, y1, z1), p(x1, y0, z1)], [1.0, 0.0, 0.0]);
                }
                if !at(ii, jj - 1, kk) {
                    quad([p(x0, y0, z0), p(x1, y0, z0), p(x1, y0, z1), p(x0, y0, z1)], [0.0, -1.0, 0.0]);
                }
                if !at(ii, jj + 1, kk) {
                    quad([p(x0, y1, z0), p(x1, y1, z0), p(x1, y1, z1), p(x0, y1, z1)], [0.0, 1.0, 0.0]);
                }
                if !at(ii, jj, kk - 1) {
                    quad([p(x0, y0, z0), p(x1, y0, z0), p(x1, y1, z0), p(x0, y1, z0)], [0.0, 0.0, -1.0]);
                }
                if !at(ii, jj, kk + 1) {
                    quad([p(x0, y0, z1), p(x1, y0, z1), p(x1, y1, z1), p(x0, y1, z1)], [0.0, 0.0, 1.0]);
                }
            }
        }
    }
    Mesh::from_facets(f)
}

/// The block with its two blind pockets (cells 1 and 3 of the X grid, row 1 of Y).
fn two_pockets() -> World {
    let xs = [-50.0, -40.0, -20.0, 10.0, 40.0, 50.0];
    let ys = [-30.0, -10.0, 10.0, 30.0];
    let mesh = voxel_mesh(&xs, &ys, &[0.0, FLOOR, TOP], |i, j, k| !(k == 1 && j == 1 && (i == 1 || i == 3)));
    let world = new_world();
    let mut h = History::default();
    h.execute(&world, ImportModel::from_mesh("part", mesh));
    let stock = StockShape::Box { dx: 100.0, dy: 60.0, dz: TOP };
    h.execute(&world, SetStock::new(&world, stock, Location::default()).expect("stock"));
    let tool = catalog().into_iter().find(|(n, _)| *n == TOOL).map(|(_, t)| t).expect("catalog");
    h.execute(&world, AddTool::new(&world, TOOL, tool).expect("tool"));
    world
}

/// The face of the part whose facets all satisfy `on`.
fn face_where(world: &World, on: impl Fn(&Point3) -> bool) -> GeoSel {
    let e = model::find_by_name(world, "part").expect("part");
    let fs = model::features_of(world, &e).expect("features");
    let tris = model::facets_of(world, &e).expect("facets");
    let face = fs
        .faces
        .iter()
        .find(|face| !face.facets.is_empty() && face.facets.iter().all(|&i| [tris[i as usize].a, tris[i as usize].b, tris[i as usize].c].iter().all(&on)))
        .expect("the face is in the model");
    GeoSel { entity: "part".into(), feature: FeatureSel::Face(face.id) }
}

fn pocket3d() -> OpParams {
    OpParams::Pocket3D {
        pass_start: Default::default(),
        links: Links::ROUGH3D,
        stepover: 2.0,
        stock_to_leave: 0.0,
        clearance_z: Height::fixed(40.0),
        retract_z: None,
        top_z: Height::fixed(TOP),
        bottom_z: Height::fixed(FLOOR),
        stepdown: 5.0,
        feed: 1200.0,
        plunge_feed: 300.0,
        climb: true,
        strategy: PocketStrategy::OffsetRings,
        entry: Entry3D::Plunge,
        helix_radius: 2.0,
        rest_rough: false,
        optimal_load: camcraft_app::load::DEFAULT_OPTIMAL_LOAD,
        feed_opt: false,
        shell: true,
        method: camcraft_app::machining2d::AdaptiveMethod::Spiral,
        picks: Default::default(),
    }
}

/// The X span of the cutting moves' tool centres.
fn x_span(t: &Toolpath) -> (f64, f64) {
    let xs: Vec<f64> = feeds(t).iter().map(|p| p.x).collect();
    (xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max))
}

/// The issue's reading: the left floor picked, the cut stays in the left
/// pocket (tool centres X -35..-25 for the 10 mm tool); it ran X -35..35.
#[test]
fn a_picked_pocket_floor_limits_the_clearing_to_that_pocket() {
    let world = two_pockets();
    let floor = face_where(&world, |p| (p.z - FLOOR).abs() < 1e-9 && p.x < -19.0);
    let o = op(SrcRef::Selection(vec![floor]), pocket3d(), AreaControls::default());
    let (path, _) = run(&world, &o).unwrap_or_else(|e| panic!("the picked pocket generates: {e}"));
    let (lo, hi) = x_span(&path);
    assert!(hi <= -20.0 - R + 0.05, "the cut leaves the left pocket: max X {hi}");
    assert!((-40.0 + R - 0.05..-30.0).contains(&lo), "the left pocket is cleared: min X {lo}");
}

/// No pick: the whole model is cleared as before - both pockets.
#[test]
fn a_3d_pocket_with_no_picks_still_clears_every_pocket() {
    let world = two_pockets();
    let o = op(SrcRef::Entity("part".into()), pocket3d(), AreaControls::default());
    let (path, _) = run(&world, &o).unwrap_or_else(|e| panic!("the whole model generates: {e}"));
    let (lo, hi) = x_span(&path);
    assert!(lo < -30.0 && hi > 30.0, "both pockets are cleared: X {lo}..{hi}");
}

/// A wall stands along the tool axis: it cannot limit the clearing, so
/// the pick is refused by name - never the whole model.
#[test]
fn a_pick_that_cannot_limit_the_pocket_is_refused_by_name() {
    let world = two_pockets();
    let wall = face_where(&world, |p| (p.x + 20.0).abs() < 1e-9 && p.z >= FLOOR - 1e-9 && p.y.abs() <= 10.0 + 1e-9);
    let o = op(SrcRef::Selection(vec![wall]), pocket3d(), AreaControls::default());
    let e = run(&world, &o).expect_err("a wall cannot limit the pocket");
    assert!(e.contains("3D Pocket") && e.contains("selection"), "the refusal names the operation: {e}");
}
