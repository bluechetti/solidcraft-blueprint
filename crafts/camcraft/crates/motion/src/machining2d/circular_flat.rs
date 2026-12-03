//! The flat Circular's level-major walk (#3755): all rings of one level
//! are one walk at depth, linked ring to ring in the cut plane by the
//! ring law of `ring_links`. Provenance: our own law (the maintainer's
//! rule in #3741: a ring stays at depth, the tool does not lift between
//! the rings of a level); no vendor material consulted.

use crate::cl::PathBuilder;
use crate::geo2d::Region;

use super::super::face::GenError;
use super::super::levels::{Cert, Motion, run_level_walks};
use super::super::ring_links::RingLinks;
use super::super::{PASS_START_NOTE, PassStart};
use super::{CircularParams, ring_levels, ring_loop, ring_walk};

/// Walk the rings `0..=last` of the flat disk level by level. Each level
/// has one entry, on the first ring of the order; each next ring is
/// reached by a feed in the plane (a radial step of one stepover, which
/// the reach law keeps within the cutter radius). A link that the ring
/// law cannot prove lifts, and the tally names the reason on the path.
pub(super) fn walk(
    b: &mut PathBuilder,
    p: &CircularParams,
    rc: f64,
    last: usize,
    room: Option<&Region>,
    motion: Motion,
) -> Result<(), GenError> {
    let forced = p.pass_start != PassStart::Auto;
    // A flat ring's ladder reads neither its index nor its radius.
    let zs = ring_levels(p, 0, rc).map_err(|e| e.with_ghost_moves(b.moves()))?;
    let (mut passes, mut runs) = (Vec::new(), Vec::new());
    for index in 0..=last {
        let k = if p.pass_start == PassStart::Inside { last - index } else { index };
        let rho = rc - p.stepover * k as f64;
        if rho <= 0.0 {
            continue;
        }
        // One phase for all rings: each ring starts on the +X ray, so
        // the link to the next ring is the radial step.
        let ring = ring_loop(p.center, rho, p.climb, 0);
        runs.push(ring_walk(p.center, &ring, p.climb));
        passes.push(ring);
    }
    if zs.is_empty() || passes.is_empty() {
        return Ok(());
    }
    let cert = room.map(Cert::Region);
    if forced {
        if cert.is_none() {
            return Err(GenError::Invalid("cannot certify the circular entry region".into()).with_ghost_moves(b.moves()));
        }
        b.note_once(&format!("{PASS_START_NOTE} {}: the first ring can cut the full tool width in solid stock", p.pass_start.label()));
    }
    let links = RingLinks::new(None, p.tool_diameter * 0.5, None).map_err(|e| e.with_ghost_moves(b.moves()))?;
    let motion = motion.with_ring_links(Some(links));
    run_level_walks(b, &passes, &zs, &motion, Some(&runs), cert.as_ref(), cert.as_ref());
    Ok(())
}
