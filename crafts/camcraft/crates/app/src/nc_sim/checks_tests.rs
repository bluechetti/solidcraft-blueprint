//! #4824: the NC verify fixture laws size a tool's stack with
//! `tools::undercut::fixture_geom`, the stack the post gate reads
//! (`fixture_struck`), so a sinker electrode reaches its farthest corner
//! and not half its X size. Provenance: CamCraft's own fixture laws
//! (`sim::verify::laws`); SYNTHETIC fixtures, no vendor material consulted.
//!
//! The tool map refuses an electrode today (`tools::geometry_problem`),
//! so these tests call `verify_sections` directly: they pin the stack
//! for the day a kind with a wider fixture stack is mapped.

use camcraft_sim::fixture::FixtureBox;

use crate::cl::{Move, MoveKind, Toolpath};
use crate::geometry::Point3;

use super::checks::{verify_sections, Resolved};
use super::{NcFinding, NcFindingKind, NcTool, NcToolSource};

/// A 10 x 30 electrode pushed down the Z axis at the origin to Z 22,
/// against one box of steel that stands at Z 20..24.
fn burn_against(lo: [f64; 2], hi: [f64; 2]) -> Vec<NcFinding> {
    move_against(MoveKind::Feed, lo, hi)
}

/// The same electrode and steel, with the move down of the given kind.
fn move_against(kind: MoveKind, lo: [f64; 2], hi: [f64; 2]) -> Vec<NcFinding> {
    let tool = NcTool {
        number: 1,
        name: "E-10x30".into(),
        tool: camcraft_tools::electrode::electrode_tool(10.0, 30.0, 30.0, 15.0),
        source: NcToolSource::Explicit,
    };
    let down = Move::new(kind, Point3::new(0.0, 0.0, 40.0), Point3::new(0.0, 0.0, 22.0), Some(50.0));
    let lines = [3usize];
    let section = Resolved {
        index: 0,
        path: Toolpath::new(vec![down]),
        tool: &tool,
        lines: &lines,
        rpm: None,
        origin: [0.0; 3],
        flip: [false; 3],
    };
    let clamp = FixtureBox { min: Point3::new(lo[0], lo[1], 20.0), max: Point3::new(hi[0], hi[1], 24.0) };
    verify_sections(&[section], &[], &[clamp], None, 0.01)
}

#[test]
fn nc_verify_reports_steel_under_the_long_side_of_an_electrode() {
    // X -2..2, Y 9..13: 9 mm from the axis at its nearest - outside X/2
    // (5 mm), inside the 10 x 30 face that the electrode pushes down.
    let found = burn_against([-2.0, 9.0], [2.0, 13.0]);
    assert!(found.iter().any(|f| f.kind == NcFindingKind::Fixture && f.line == 3), "{found:?}");
}

#[test]
fn nc_verify_leaves_steel_past_the_corner_reach_clear() {
    // The farthest corner is hypot(5, 15) = 15.81 mm from the axis.
    let found = burn_against([-2.0, 17.0], [2.0, 21.0]);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
fn nc_verify_reports_a_rapid_into_steel_under_the_long_side_of_an_electrode() {
    // The rapid law reads the same stack as the feed law: the same clamp
    // as above, struck by a G0 move, is a fixture finding on line 3.
    let found = move_against(MoveKind::Rapid, [-2.0, 9.0], [2.0, 13.0]);
    assert!(found.iter().any(|f| f.kind == NcFindingKind::Fixture && f.line == 3), "{found:?}");
}
