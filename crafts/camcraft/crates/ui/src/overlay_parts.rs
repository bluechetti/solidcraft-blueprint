//! The viewport overlay as shared parts (#2653): the cached path lines
//! and selection lines ride a frame as the caches' own allocations, so a
//! still frame copies none of them; a small producer's fresh lines move
//! in. One vertex order and one vertex budget, whatever the parts. The
//! parts are made flat only for an upload.
//! Provenance: our own code, split out of `interact` and `world`.

use std::sync::Arc;

use camcraft_app::geometry::{Point3, transform_point};

use crate::interact::{MAX_OVERLAY_VERTICES, WORLD_DIM, anchor_points, axes, ftoz, gizmo_len, gizmos};
use crate::state::State;

enum Lines {
    Vec(Arc<Vec<[f32; 6]>>),
    Slice(Arc<[[f32; 6]]>),
}

/// The drawn head of one shared line list.
struct Part {
    lines: Lines,
    used: usize,
}

impl Part {
    fn slice(&self) -> &[[f32; 6]] {
        let all: &[[f32; 6]] = match &self.lines {
            Lines::Vec(v) => v,
            Lines::Slice(s) => s,
        };
        all.get(..self.used).unwrap_or(all)
    }
}

/// Overlay vertices (`[x, y, z, r, g, b]`, two per line) in draw order.
#[derive(Default)]
pub struct Overlay {
    parts: Vec<Part>,
}

impl Overlay {
    /// Draw a small producer's own lines: moved, not copied.
    pub(crate) fn own(&mut self, lines: Vec<[f32; 6]>) {
        let used = lines.len();
        self.push(Lines::Vec(Arc::new(lines)), used);
    }

    /// Draw the first `used` vertices of a cache's lines.
    pub(crate) fn share(&mut self, lines: &Arc<Vec<[f32; 6]>>, used: usize) {
        self.push(Lines::Vec(Arc::clone(lines)), used.min(lines.len()));
    }

    /// [`Overlay::share`] for a cache that holds a slice: all of it.
    pub(crate) fn share_slice(&mut self, lines: Arc<[[f32; 6]]>) {
        let used = lines.len();
        self.push(Lines::Slice(lines), used);
    }

    /// Draw `other`'s parts after these.
    pub(crate) fn append(&mut self, other: Overlay) {
        self.parts.extend(other.parts);
    }

    fn push(&mut self, lines: Lines, used: usize) {
        if used > 0 {
            self.parts.push(Part { lines, used });
        }
    }

    /// Vertices in all parts.
    #[must_use]
    pub fn len(&self) -> usize {
        self.parts.iter().map(|p| p.used).sum()
    }

    /// True when no line is drawn.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// The parts' vertices in draw order.
    pub(crate) fn slices(&self) -> impl Iterator<Item = &[[f32; 6]]> {
        self.parts.iter().map(Part::slice)
    }

    /// One copy of every vertex in draw order, for an upload.
    #[must_use]
    pub fn flat(&self) -> Vec<[f32; 6]> {
        let mut out = Vec::with_capacity(self.len());
        self.slices().for_each(|s| out.extend_from_slice(s));
        out
    }

    /// The whole overlay's hard ceiling, enforced at the one place every line
    /// producer passes through: truncate on even pairs (never half a line)
    /// and say so in the log.
    pub(crate) fn capped(mut self) -> Self {
        let len = self.len();
        if len > MAX_OVERLAY_VERTICES {
            diag_warn!(
                "overlay: {len} vertices exceed the display budget; the rest of this frame's \
                 lines are dropped"
            );
            let mut room = MAX_OVERLAY_VERTICES & !1;
            for p in &mut self.parts {
                p.used = p.used.min(room);
                room -= p.used;
            }
            self.parts.retain(|p| p.used > 0);
        }
        self
    }
}

/// The overlay is the SHARED law since M-e: `crate::interact::overlay_parts`
/// — cached paths with chevrons, region outlines, draft height planes,
/// committed-pick outlines, and the gizmos, built by the same functions the
/// imgui shell uploads. (The pre-M-e mirror skipped the gizmos and the
/// `show_all_paths` dimming; this delegation closes both gaps for free.)
///
/// The Z=0 ground grid goes FIRST, so a path-heavy document that fills the
/// overlay buffer loses toolpath detail at the cap, never the floor: the
/// grid is what makes the empty viewport read as a machine table rather
/// than a void, and it is depth-tested against the part like the rest of
/// the buffer.
pub(crate) fn scene_overlay(state: &State) -> Overlay {
    use crate::frame_cost::time;
    let mut out = Overlay::default();
    out.own(time("scene/overlay.grid", || crate::interact::ground_grid_lines(state)));
    let lines = crate::interact::overlay_parts(state);
    time("scene/overlay.join", || {
        out.append(lines);
        out.capped()
    })
}

/// The overlay without the grid as one list, as the tests read it.
#[cfg(test)]
pub(crate) fn collect_overlay(state: &State) -> Vec<[f32; 6]> {
    crate::interact::overlay_parts(state).capped().flat()
}

/// The lines before the paths: the gizmos, then the anchor crosses.
pub(crate) fn furniture_lines(state: &State) -> Vec<[f32; 6]> {
    use crate::frame_cost::time;
    let len = time("scene/overlay.gizmo_len", || gizmo_len(state));
    let mut out: Vec<[f32; 6]> = Vec::new();
    let shown = crate::view_frame::axes_shown(state);
    for gizmo in time("scene/overlay.gizmos", || gizmos(state)) {
        let (px, py, pz) = (ftoz(gizmo.pos[0]), ftoz(gizmo.pos[1]), ftoz(gizmo.pos[2]));
        for (axis, (rgb, dir)) in axes().iter().enumerate() {
            if !shown[axis] {
                continue;
            }
            let dir = gizmo.axis_dir(axis, dir);
            let p = transform_point(
                Point3::new(dir[0] * len, dir[1] * len, dir[2] * len),
                Point3::new(gizmo.pos[0], gizmo.pos[1], gizmo.pos[2]),
                gizmo.rot,
            );
            let c = if gizmo.world_axes {
                [rgb[0] * WORLD_DIM, rgb[1] * WORLD_DIM, rgb[2] * WORLD_DIM]
            } else {
                *rgb
            };
            out.push([px, py, pz, c[0], c[1], c[2]]);
            out.push([ftoz(p.x), ftoz(p.y), ftoz(p.z), c[0], c[1], c[2]]);
        }
    }
    if state.wcs_ui.pick_anchor {
        // Virtual vertices (feedback): a small 3-axis cross per anchor of
        // the chosen level, so the box points can be picked where they
        // actually are; the pane-highlighted one is drawn brighter.
        let arm = (gizmo_len(state) * 0.09).max(0.5);
        for (k, (pt, _)) in anchor_points(state).iter().enumerate() {
            let c = if k == state.wcs_ui.anchor_xy.min(8) {
                [0.98, 0.98, 0.60]
            } else {
                [0.82, 0.68, 0.22]
            };
            for axis in 0..3 {
                let (mut a, mut b) = (*pt, *pt);
                a[axis] -= arm;
                b[axis] += arm;
                out.push([ftoz(a[0]), ftoz(a[1]), ftoz(a[2]), c[0], c[1], c[2]]);
                out.push([ftoz(b[0]), ftoz(b[1]), ftoz(b[2]), c[0], c[1], c[2]]);
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "overlay_parts_tests.rs"]
mod tests;
