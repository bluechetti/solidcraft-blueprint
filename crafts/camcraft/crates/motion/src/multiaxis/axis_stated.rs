//! The stated-axis law of #2772 (parts 1 and 2): a rotary kind's
//! axis taken from a STATEMENT - the machine's stated rotary line
//! anchored through the work offset's origin, or the operation's own
//! stated direction - never a free fit alone. The fit (`axis.rs`)
//! reads the axis off the model's normals; a helical rotor or a
//! carving shares no such axis, while a machine's rotary line is a
//! fact about the steel, not a reading of the mesh. But a stated
//! line is JUDGED, never trusted: the model's normal lines must meet
//! it the way a surface of revolution's do - the same concurrency
//! share, coarseness gate and bearing law `axis::judge` runs on a
//! fitted line - because the radial kinds plan contact for a turned
//! surface. A line the faces disagree with would pose the radial
//! where the work is not, and on helical lobes that pose gouges (the
//! decision doc `2772-rotary-4axis-refusal` records why a looser fit
//! alone was dropped). So a disagreement refuses by name: with the
//! part's own fitted axis in the message when the model is a revolve
//! merely placed off the stated line (align the part, or move the
//! work offset), and with the freeform's 4-axis wording when no axis
//! fits at all - the radial drop, a later slice of the same issue, is
//! the answer for that work. A stated line never silently falls back
//! to a free fit: the statement is the machine's, and the refusal is
//! the honest output until a kernel can hold it.
//!
//! #5273: the stated gate learned the lathe fit's minority-face
//! tolerance. A miter-cut cylinder's angled end plane is an END
//! FEATURE - the round wall and the square end agree with the stated
//! line, and the band machines the wall - yet the plain gate (90 % of
//! the answering surface) refused the part, while the same part off
//! any stated line earns the fit's tolerant consensus gate (75 %,
//! `axis_consensus.rs`). So when the plain gate fails, the stated line
//! re-judges at the fit's consensus share, with `axis_robust.rs`'s
//! minimum-keeps backstop, on the SAME line - never a refit: the
//! statement is about the machine, not the mesh. This makes the
//! stated path agree with the fitted path, which already behaves this
//! way. The tolerance relaxes only the axis-resolution gate: the
//! swept-ball guard (`rotary_flow_guard::prove_path`) still proves
//! every emitted move against every facet, so a band that would gouge
//! the angled face is refused by name. A shape whose own band
//! disagrees - helical lobes, a prism - has no agreeing majority and
//! keeps #2772's refusal.
//!
//! Provenance: the judging law is `axis.rs`'s own (its published
//! sources); a stated rotary line through the work offset's origin is
//! the indexed-post setup law of machine-tool practice. Our own
//! design notes; nothing of any vendor's consulted.

use crate::geometry::{Point3, Triangle};
use crate::machining2d::GenError;

use super::axis::{self, data_of, judge, judge_admitting, signed, Axis, Datum, REL_TOL};
use super::axis_robust::MIN_KEPT;
use super::axis_consensus::CONSENSUS_SHARE;

/// One stated line as the caller names it (the machine's rotary
/// letter, or "the operation's stated axis") - the refusal names what
/// the model's faces disagreed with.
pub type Stated = (String, Axis);

/// A stated line, canonical: the direction unit and determinately
/// signed (`axis::signed`'s law, so a stated line and the line the
/// fit reads agree bit for bit), the origin pinned to the axis's
/// canonical foot `o . u = 0` through `anchor` (the work offset's
/// world position - the fit's own pin, so a part truly on the line
/// keeps its path). `None` when `dir` is zero or not finite; the
/// caller refuses that by name, never reads it as unstated.
#[must_use]
pub fn canonical(dir: [f64; 3], anchor: Point3) -> Option<Axis> {
    let u = signed(Point3::new(dir[0], dir[1], dir[2]))?;
    let t = anchor.dot(u);
    Some(Axis {
        origin: Point3::new(anchor.x - u.x * t, anchor.y - u.y * t, anchor.z - u.z * t),
        dir: u,
    })
}

/// Whether `facets` read as a surface of revolution about `line`, and
/// the canonical line they read about: the fit's own gate (`judge`)
/// with none of its candidate search. `None` when they do not.
#[must_use]
pub fn holds(facets: &[Triangle], line: Axis) -> Option<Axis> {
    let (data, verts, a_total) = data_of(facets);
    holds_data(&data, &verts, a_total, line)
}

/// The first of `lines` the model's faces hold as their axis of
/// revolution, in the caller's order (a trunnion's work-turning pair
/// read in chain order); `None` when none does. The silent form of
/// [`judged_any`] for a consumer that only wants the axis (the verify
/// pass: the generator has refused the op by name already).
#[must_use]
pub fn holds_any(facets: &[Triangle], lines: &[Axis]) -> Option<Axis> {
    let (data, verts, a_total) = data_of(facets);
    lines.iter().find_map(|l| holds_data(&data, &verts, a_total, *l))
}

/// [`holds_any`] that refuses by name when no stated line holds: the
/// disagreement refusal of #2772, worded by what the free fit says
/// about the model (its own axis when one fits, the freeform's 4-axis
/// wording when none does - the fit is ASKED here for the message
/// only, never adopted as the axis).
pub fn judged_any(facets: &[Triangle], lines: &[Stated]) -> Result<Axis, GenError> {
    let (data, verts, a_total) = data_of(facets);
    if data.is_empty() || a_total <= 0.0 {
        return Err(GenError::Invalid(
            "rotary has no surface to read a rotation axis from".into(),
        ));
    }
    lines
        .iter()
        .find_map(|(_, l)| holds_data(&data, &verts, a_total, *l))
        .ok_or_else(|| refused(facets, lines))
}

/// One line's judgement over data already read.
fn holds_data(data: &[Datum], verts: &[[Point3; 3]], a_total: f64, line: Axis) -> Option<Axis> {
    if data.is_empty() || a_total <= 0.0 {
        return None;
    }
    let u = signed(line.dir)?;
    let t = line.origin.dot(u);
    let ax = Axis {
        origin: Point3::new(line.origin.x - u.x * t, line.origin.y - u.y * t, line.origin.z - u.z * t),
        dir: u,
    };
    // The sagitta budget's scale: the area-weighted mean radius about
    // the line, over the facets that answer it (the fit's own `line`
    // accumulation, about the stated line instead).
    let (mut area_ans, mut r_wsum) = (0.0, 0.0);
    for d in data {
        let k = d.n.cross(u);
        if k.dot(k) <= 1e-8 {
            continue;
        }
        // The radius is the facet's distance FROM THE STATED LINE, not
        // from the world origin: a common model or WCS translation
        // moves the part and its line together, and a radius read off
        // the origin would scale the sagitta budget with the
        // translation, letting a wrong line pass far from home (the
        // review of PR #3674 - a 1 mm error defeated by +10000 mm).
        // The radius is the facet's distance FROM THE STATED LINE, not
        // from the world origin: a common model or WCS translation
        // moves the part and its line together, and a radius read off
        // the origin would scale the sagitta budget with the
        // translation, letting a wrong line pass far from home (the
        // review of PR #3674 - a 1 mm error defeated by +10000 mm).
        let rel = Point3::new(d.p.x - ax.origin.x, d.p.y - ax.origin.y, d.p.z - ax.origin.z);
        let s = rel.dot(u);
        let cp = Point3::new(rel.x - u.x * s, rel.y - u.y * s, rel.z - u.z * s);
        let rr = cp.dot(cp).sqrt();
        if rr.is_finite() {
            r_wsum += rr * d.a;
        }
        area_ans += d.a;
    }
    if area_ans <= 0.0 || r_wsum <= 0.0 {
        return None;
    }
    let rho = r_wsum / area_ans;
    if judge(data, ax, rho, a_total).is_some() {
        return Some(ax);
    }
    end_features(data, verts, ax, rho, a_total).then_some(ax)
}

/// #5273's tolerant re-judgement: the stated line that failed the
/// plain gate still holds when the disagreeing facets are a MINORITY
/// whose disagreement is already explained, judged the way the lathe
/// fit judges an earned-but-dragged line - the consensus share of
/// `axis_consensus.rs` (#113), with `axis_robust.rs`'s minimum-keeps
/// backstop. Two classes are set aside:
///
/// * END FEATURES - the miter-cut cylinder's angled end plane: a face
///   the band never machines, dissenting the way a keyway or a flat
///   dissent from the fit's own line.
/// * SKEW-ANCHOR FACETS - a wall facet whose two edges span a CUT (the
///   wall's rings stop being co-circular at a mitered end): its
///   vertices keep the cylinder's radius, its normal stays square to
///   the axis, and only the circumcenter anchor leaves the facet's own
///   meridian plane. The miss is then the anchor's own tangential
///   excursion past the facet's footprint, not the surface's: the
///   facet counts as agreeing when its whole miss is inside that
///   excursion plus the sagitta budget. The excursion is read off the
///   facet's own vertices, so the law rides a translation of the part
///   and its line together (the review of PR #3674).
///
/// The LINE is never refitted - the statement is the machine's - so a
/// part that agrees is judged on the stated line itself, and a shape
/// whose own surface disagrees (helical lobes: normals that leave the
/// axis, a prism: bearings folded onto its flats) has no agreeing
/// majority and stays refused. The swept-ball guard of the radial
/// kinds stays the collision backstop: this relaxes only the
/// axis-resolution gate.
fn end_features(data: &[Datum], verts: &[[Point3; 3]], ax: Axis, rho: f64, a_total: f64) -> bool {
    let tol = (REL_TOL * rho).max(1e-9);
    let (u, o) = (ax.dir, ax.origin);
    let mut admit = vec![false; data.len()];
    let mut rows_ok = 0usize;
    for (i, d) in data.iter().enumerate() {
        let k = d.n.cross(u);
        let kn = k.dot(k).sqrt();
        if kn <= 1e-8 {
            continue; // a pole facet bears no azimuth and no excursion
        }
        let miss = (k.x * (o.x - d.p.x) + k.y * (o.y - d.p.y) + k.z * (o.z - d.p.z)).abs() / kn;
        let meets = miss <= tol;
        if meets {
            rows_ok += 1;
            continue; // a true meeting needs no admission
        }
        // The skew-anchor class: square to the axis, and the whole
        // miss explained by the anchor's tangential excursion past the
        // facet's own footprint.
        if d.n.dot(u).abs() > super::axis_point::FLAT_SQUARE {
            continue;
        }
        let t = Point3::new(k.x / kn, k.y / kn, k.z / kn); // the tangent at the normal's own bearing
        let Some(w) = verts.get(i) else { continue };
        let mut lo = t.dot(w[0]);
        let mut hi = lo;
        for v in &w[1..] {
            let t = t.dot(*v);
            lo = lo.min(t);
            hi = hi.max(t);
        }
        let mid = 0.5 * (lo + hi);
        let excursion = (t.dot(d.p) - mid).abs();
        if miss <= excursion + tol {
            admit[i] = true;
            rows_ok += 1;
        }
    }
    rows_ok >= MIN_KEPT
        && judge_admitting(data, ax, rho, a_total, CONSENSUS_SHARE, &admit).is_some()
}

/// The refusal when the model's faces disagree with every stated
/// line: named, and worded by the free fit's own reading of the
/// model - never a silent fall back to that fit.
fn refused(facets: &[Triangle], lines: &[Stated]) -> GenError {
    let names: Vec<String> = lines.iter().map(|(n, _)| n.clone()).collect();
    let named = if names.len() == 1 {
        format!("the stated rotary line ({})", names[0])
    } else {
        format!("the stated rotary lines ({})", names.join(", "))
    };
    match axis::fit_report(facets) {
        // A revolve placed off the stated line: say where the part
        // turns, and the two acts that fix it.
        Ok(f) => GenError::Invalid(format!(
            "the model's faces disagree with {named} - they turn about their own axis through \
             ({:.3}, {:.3}, {:.3}) along ({:.3}, {:.3}, {:.3}). Align the part on the stated \
             line, or move the work offset onto the part's axis",
            f.axis.origin.x,
            f.axis.origin.y,
            f.axis.origin.z,
            f.axis.dir.x,
            f.axis.dir.y,
            f.axis.dir.z
        )),
        // No axis of revolution at all: the freeform's wording, with
        // the 4-axis case named (the radial drop is the coming slice).
        Err(_) => GenError::Invalid(format!(
            "the model's faces disagree with {named}, and they share no rotation axis - the \
             model is not a shape of revolution, and the rotary kinds plan contact for a turned \
             surface. 4-axis work on a part clamped on A that is not turned (helical lobes, a \
             carving) is not supported yet (#2772); on a 5-axis machine, finish a freeform with \
             the 5-Axis kinds"
        )),
    }
}

#[cfg(test)]
#[path = "axis_stated_tests.rs"]
mod tests;
