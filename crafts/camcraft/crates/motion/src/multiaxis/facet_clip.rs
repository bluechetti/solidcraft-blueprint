//! Clip a facet against convex support planes. Provenance: Sutherland-Hodgman
//! polygon clipping, shared by the posed-tool collision checks.

use crate::geometry::{Point3, Triangle};

#[derive(Clone, Copy)]
pub(super) struct Plane {
    pub(super) n: Point3,
    pub(super) d: f64,
}

/// Clip a triangle to all halfspaces. None means arithmetic could not
/// prove clearance. The vertices of the result stay in boundary order.
pub(super) fn intersection(f: &Triangle, planes: &[Plane]) -> Option<Vec<Point3>> {
    let mut poly = vec![f.a, f.b, f.c];
    for plane in planes {
        if !plane.n.is_finite() || !plane.d.is_finite() {
            return None;
        }
        if poly.is_empty() {
            break;
        }
        let mut next = Vec::new();
        let mut prev = *poly.last()?;
        let mut dp = plane.n.dot(prev) - plane.d;
        for &cur in &poly {
            let dc = plane.n.dot(cur) - plane.d;
            if !dp.is_finite() || !dc.is_finite() {
                return None;
            }
            if (dp <= 0.0) != (dc <= 0.0) {
                let denom = dp - dc;
                if !denom.is_finite() || denom == 0.0 {
                    return None;
                }
                let delta = cur - prev;
                let t = dp / denom;
                let q = Point3::new(
                    prev.x + t * delta.x,
                    prev.y + t * delta.y,
                    prev.z + t * delta.z,
                );
                if !q.is_finite() {
                    return None;
                }
                next.push(q);
            }
            if dc <= 0.0 {
                next.push(cur);
            }
            prev = cur;
            dp = dc;
        }
        poly = next;
    }
    Some(poly)
}
