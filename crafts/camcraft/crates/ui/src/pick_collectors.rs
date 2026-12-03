//! One active viewport collector across setup, model and operation actions.
//! Provenance: our own UI draft ownership rule (#4565 review).

use crate::state::State;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Collector {
    Axis,
    Plane,
    Wcs,
    Points,
    Cylinder,
    Origin,
    Locate,
    ModelAlign,
    StartExit,
    WireSync,
    WcsAnchor,
    WcsCircle,
    Boundary,
}

/// Retire incompatible drafts before an action starts collecting. Keep the
/// chosen draft so actions that support resuming keep their previous picks.
pub(crate) fn activate(state: &mut State, next: Collector) {
    if next != Collector::Axis {
        crate::axis_pick::disarm(state);
    }
    if next != Collector::Plane {
        crate::plane_pick::disarm(state);
    }
    if next != Collector::Wcs {
        crate::wcs_pick::disarm(state);
    }
    if next != Collector::Points {
        state.points_pick = None;
    }
    if next != Collector::Cylinder {
        state.cylinder_pick = None;
    }
    if next != Collector::Origin {
        state.origin_pick = None;
    }
    if next != Collector::Locate {
        crate::locate_pick::disarm(state);
    }
    if next != Collector::ModelAlign {
        state.model_align = None;
    }
    if next != Collector::StartExit {
        crate::start_exit_pick::disarm(state);
    }
    if next != Collector::WireSync {
        crate::wire_sync_pick::disarm(state);
    }
    if next != Collector::WcsAnchor {
        state.wcs_ui.pick_anchor = false;
    }
    if next != Collector::WcsCircle {
        state.wcs_ui.pick_circle = false;
    }
    if next != Collector::Boundary {
        state.boundary_pick = None;
    }
}

/// Start collecting an operation boundary through the same ownership guard.
pub(crate) fn arm_boundary(state: &mut State, target: crate::state::BoundaryPick) {
    activate(state, Collector::Boundary);
    state.boundary_pick = Some(target);
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Collector; 13] = [
        Collector::Axis,
        Collector::Plane,
        Collector::Wcs,
        Collector::Points,
        Collector::Cylinder,
        Collector::Origin,
        Collector::Locate,
        Collector::ModelAlign,
        Collector::StartExit,
        Collector::WireSync,
        Collector::WcsAnchor,
        Collector::WcsCircle,
        Collector::Boundary,
    ];

    fn arm(state: &mut State, collector: Collector) {
        match collector {
            Collector::Axis => {
                crate::axis_pick::arm(state, "Setup1", camcraft_app::pick::InPlaneAxis::X)
            }
            Collector::Plane => crate::plane_pick::arm(state, "Setup1"),
            Collector::Wcs => crate::wcs_pick::arm(state, "Setup1"),
            Collector::Points => crate::points_pick::arm(state, "Setup1"),
            Collector::Cylinder => crate::cylinder_pick::arm(state, "Setup1"),
            Collector::Origin => crate::origin_pick::arm(state, "Setup1"),
            Collector::Locate => crate::locate_pick::arm(state, "vise", Some("Block")),
            Collector::ModelAlign => crate::model_align_pick::arm(state, "Block"),
            Collector::StartExit => {
                crate::start_exit_pick::arm(state, crate::start_exit_pick::StartExitRole::Start)
            }
            Collector::WireSync => crate::wire_sync_pick::arm(state),
            Collector::WcsAnchor => crate::wcs_circle_pick::arm_anchor(state),
            Collector::WcsCircle => crate::wcs_circle_pick::arm_circle(state),
            Collector::Boundary => arm_boundary(state, crate::state::BoundaryPick::Include),
        }
    }

    fn active(state: &State, collector: Collector) -> bool {
        match collector {
            Collector::Axis => state
                .axis_pick
                .as_ref()
                .is_some_and(|d| d.picking.is_some()),
            Collector::Plane => state.plane_pick.as_ref().is_some_and(|d| d.picking),
            Collector::Wcs => state.wcs_pick.as_ref().is_some_and(|d| d.picking),
            Collector::Points => state.points_pick.is_some(),
            Collector::Cylinder => state.cylinder_pick.as_ref().is_some_and(|d| d.picking),
            Collector::Origin => state.origin_pick.as_ref().is_some_and(|d| d.picking),
            Collector::Locate => state.locate_pick.is_some(),
            Collector::ModelAlign => state.model_align.as_ref().is_some_and(|d| d.picking),
            Collector::StartExit => state.op_ui.start_exit_pick.is_some(),
            Collector::WireSync => state.wire_sync.armed,
            Collector::WcsAnchor => state.wcs_ui.pick_anchor,
            Collector::WcsCircle => state.wcs_ui.pick_circle,
            Collector::Boundary => state.boundary_pick.is_some(),
        }
    }

    #[test]
    fn each_pick_action_retires_every_other_collector() {
        let mut state = State::new();
        for previous in ALL {
            for next in ALL {
                arm(&mut state, previous);
                arm(&mut state, next);
                for candidate in ALL {
                    assert_eq!(
                        active(&state, candidate),
                        candidate == next,
                        "only the newly armed action collects"
                    );
                }
            }
        }
    }
}
