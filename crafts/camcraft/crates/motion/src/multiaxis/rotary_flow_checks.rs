//! The Rotary Flow refusals that name their input (#2824): the tool,
//! the numbers, the stated axis and the model facets, each refused at
//! the command's door - before a pass is generated, never inside one
//! (the "Validate early" law of AGENTS.md's Prime Directive).
//!
//! Provenance: general CAM validation practice - a malformed setup is
//! refused by name, with the input it names. No vendor material
//! consulted.

use crate::geometry::Triangle;
use crate::machining2d::GenError;
use crate::tools::ToolKind;

use super::axis::Axis;
use super::rotary_flow::RotaryFlowParams;

/// The model, or the refusal that names its first non-finite facet:
/// the bounds and the distance oracle would read past a NaN.
pub(super) fn validate_facets(facets: &[Triangle]) -> Result<(), GenError> {
    match facets
        .iter()
        .position(|f| !(f.a.is_finite() && f.b.is_finite() && f.c.is_finite()))
    {
        Some(i) => Err(GenError::Invalid(format!(
            "Rotary Flow: model facet {} carries a non-finite vertex - repair the model before \
             it is machined",
            i + 1
        ))),
        None => Ok(()),
    }
}

/// The tool and the numbers, or the refusal that names them.
pub(super) fn validate_numbers(p: &RotaryFlowParams) -> Result<f64, GenError> {
    if p.tool.kind != ToolKind::BallNose {
        return Err(GenError::Invalid(format!(
            "Rotary Flow cuts with a ball-nose tool; the setup's tool is a {} - mount a \
             ball-nose tool, or finish the band with a kind that takes it",
            p.tool.kind
        )));
    }
    let r = p.tool.diameter * 0.5;
    if !(r.is_finite() && r > 0.0) {
        return Err(GenError::Invalid(format!(
            "Rotary Flow needs a finite positive ball diameter; the tool states {} mm",
            p.tool.diameter
        )));
    }
    for (name, v) in [("feed", p.feed), ("plunge feed", p.plunge_feed)] {
        if !v.is_finite() {
            return Err(GenError::Invalid(format!(
                "Rotary Flow needs a finite {name}, not {v}"
            )));
        }
    }
    if !(p.clearance.is_finite() && p.retract.is_none_or(f64::is_finite)) {
        return Err(GenError::Invalid(
            "Rotary Flow needs finite clearance and retract radii".into(),
        ));
    }
    if let Some(s) = p.stepover
        && !(s.is_finite() && s > 0.0)
    {
        return Err(GenError::Invalid(format!(
            "Rotary Flow needs a positive finite stepover, not {s} mm"
        )));
    }
    if !(p.tolerance.is_finite() && p.tolerance > 0.0) {
        return Err(GenError::Invalid(format!(
            "Rotary Flow needs a positive finite tolerance, not {} mm",
            p.tolerance
        )));
    }
    // The scallop ceiling, the finishing kinds' own law (params.rs): a
    // stepover a ball diameter apart leaves uncut ground, and the auto
    // law reaches a full diameter at half the ball radius.
    if let Some(s) = p.stepover
        && s >= p.tool.diameter
    {
        return Err(GenError::Invalid(format!(
            "Rotary Flow stepover {s} mm reaches the scallop ceiling: passes a ball diameter \
             ({} mm) apart leave uncut ground, not a cusp",
            p.tool.diameter
        )));
    }
    if p.tolerance >= r / 2.0 {
        return Err(GenError::Invalid(format!(
            "Rotary Flow tolerance {} mm reaches the scallop ceiling: at half the ball radius \
             ({:.3} mm) the scallop stepover is a full ball diameter",
            p.tolerance,
            r / 2.0
        )));
    }
    Ok(r)
}

/// The stated axis, or the refusal that names what is wrong with it.
pub(super) fn validate_axis(ax: &Axis) -> Result<(), GenError> {
    if !ax.origin.is_finite() || !ax.dir.is_finite() {
        return Err(GenError::Invalid(
            "the stated rotation axis carries a non-finite point or direction".into(),
        ));
    }
    let l = ax.dir.dot(ax.dir).sqrt();
    if (l - 1.0).abs() > 1e-6 {
        return Err(GenError::Invalid(format!(
            "the stated rotation axis direction is not unit length ({l:.6}) - the stated-axis \
             resolver or the caller must normalize it"
        )));
    }
    Ok(())
}
