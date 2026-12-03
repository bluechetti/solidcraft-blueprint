//! The open edges of a picked 2D Pocket (#5185): where no part material
//! stands beyond an edge of the picked area, the edge is open and the
//! cutter passes it; an edge with material beyond it is a wall.
//!
//! Provenance: the open pocket of general 2.5D machining practice (walls
//! bound the cut, an open side is passed by the tool), read with this
//! module's parent's own island law; our own design, no vendor material
//! consulted.
//!
//! The planner erodes its region by the radius plus the stock to leave,
//! so a region that IS the floor keeps the cutter's edge inside the
//! floor on every side: along an open edge it leaves a skin as thick as
//! the stock to leave, and the material in the corners where a wall
//! meets the open edge. The law here grows the picked region past its
//! outer edges by `1.5 r + stock to leave`, and takes ALL the part material
//! standing above the cut planes out of the growth (the setup's other
//! parts included). Along a wall the growth is all material, and
//! nothing is added. Along an open edge the growth is air (or stock),
//! so the tool centre passes the edge by half a radius (the cutter by
//! one and a half), and the stock to leave holds on the walls only. The
//! erosion keeps the cutter the radius plus the stock to leave away from
//! the end of each wall, as it does along the wall. The pass is under a
//! radius on purpose: a centre a full radius past the edge could ride
//! round the end of a wall and along the part's outer face.
//!
//! A pocket has a wall: the law runs only where part material stands on
//! some of the picked outline. A picked face with no wall at all (the
//! top of a slab or of a boss) is a boundary the user drew, not an open
//! pocket, and stays as picked - so does every law that reads its
//! corners (corner relief against the stock outline).
//!
//! A region with no open edge is returned as it is, byte for byte. The
//! law stands down where the operation's Boundary settings are edited
//! (they say where the tool goes), for an open-edge band (#1735, its
//! lane law), and for every source but picks on a part.

use super::boundary::connected_to;
use super::*;

/// Below this (mm^2) the growth is tessellation noise along a wall.
const BAND_AREA_MIN: f64 = 1e-4;
/// Half the width (mm) under which a strip of growth along a wall is
/// noise between the picked ring and the part's section, not an open
/// edge: the growth is opened by this much.
const WALL_NOISE: f64 = 0.02;
/// How far (mm) the growth laps over the region, so the two unite with
/// no hairline between them.
const LAP: f64 = 1e-3;
/// How far the tool centre passes an open edge, in tool radii. Under 1:
/// see the module text.
pub(super) const OPEN_PASS_PER_R: f64 = 0.5;
/// The growth keeps this far (mm) off the part material: the planner
/// erodes with chorded arcs, and a chord about the sharp end of a wall
/// would cut inside the arc by its sagitta.
const WALL_END_GUARD: f64 = 0.01;
/// The width (mm) of the rim just outside the picked outline where part
/// material is a wall of the pocket.
const WALL_RIM: f64 = 0.1;

/// `picked` (the selection region of `op`) grown past its open edges
/// for a tool of radius `tool_r`; `picked` itself where the law stands
/// down or finds no open edge. An error of the reads is the region's.
pub(super) fn past_open_edges(
    world: &World,
    op: &Operation,
    tool_r: f64,
    picked: Option<Result<Region, GenError>>,
) -> Option<Result<Region, GenError>> {
    let Some(Ok(region)) = picked else {
        return picked;
    };
    Some(grown(world, op, tool_r, &region).map(|g| g.unwrap_or(region)))
}

/// The grown region, or `None` for "as picked".
fn grown(world: &World, op: &Operation, tool_r: f64, region: &Region) -> Result<Option<Region>, GenError> {
    let (OpParams::Pocket { stock_to_leave, .. }, SrcRef::Selection(items)) = (&op.params, &op.src) else {
        return Ok(None);
    };
    if op.area.has_boundary_edits() || op.params.tilt().is_some() {
        return Ok(None);
    }
    let reach = (1.0 + OPEN_PASS_PER_R) * tool_r + stock_to_leave.max(0.0);
    if !(tool_r.is_finite() && tool_r > 0.0 && reach.is_finite()) {
        // The generator refuses the tool or the leave by name.
        return Ok(None);
    }
    let setup = op.setup.as_deref();
    let Some((part, planes)) = pocket_ladder(world, setup, items, &op.params)? else {
        return Ok(None);
    };
    if super::open_band::lane(world, op)?.is_some() {
        return Ok(None);
    }
    let mut blocked = standing(&part, &planes)?;
    let others = crate::setup_align::parts_facets_in(world, setup);
    if !others.is_empty() {
        blocked = blocked.union(&standing(&others, &planes)?)?;
    }
    grow_past_open(region, &blocked, reach)
}

/// All the part material of `facets` standing above each of `planes`.
fn standing(facets: &[Triangle], planes: &[f64]) -> Result<Region, GenError> {
    let mut all = Region::empty();
    for &z in planes {
        all = all.union(&slice::material_overhead(facets, z).map_err(from_slice)?)?;
    }
    Ok(all)
}

/// The law itself, world-free: `region` united with its growth by
/// `reach` past its outer edges, `blocked` taken out of the growth.
/// `None` when no growth is left (every outer edge is a wall, or the
/// growth lies beyond one) and when no part material stands on the
/// outline (a face with no wall).
pub(super) fn grow_past_open(region: &Region, blocked: &Region, reach: f64) -> Result<Option<Region>, GenError> {
    let shells: Vec<Loop> = region.loops().iter().filter(|l| l.is_ccw()).cloned().collect();
    if shells.is_empty() || !(reach.is_finite() && reach > 2.0 * WALL_NOISE) {
        return Ok(None);
    }
    let filled = Region::union_all(shells)?;
    // No wall on the outline: a face, not a pocket.
    let rim = filled.offset(WALL_RIM)?.difference(&filled)?;
    if rim.intersect(blocked)?.area().abs() < BAND_AREA_MIN {
        return Ok(None);
    }
    let band = filled.offset(reach)?.difference(&filled)?.difference(blocked)?;
    // Opened: a strip thinner than the noise goes, an open edge's band
    // (as wide as the reach) stays.
    let band = band.offset(-WALL_NOISE)?.offset(WALL_NOISE)?.difference(blocked)?;
    if band.area().abs() < BAND_AREA_MIN {
        return Ok(None);
    }
    let lapped = band.offset(LAP)?.difference(&blocked.offset(WALL_END_GUARD)?)?;
    // A piece of growth beyond a thin wall touches no picked area: it is
    // not this pocket's to cut.
    let all = connected_to(&region.union(&lapped)?, region)?;
    Ok(((all.area().abs() - region.area().abs()).abs() >= BAND_AREA_MIN).then_some(all))
}

#[cfg(test)]
#[path = "open_edge_tests.rs"]
mod tests;
