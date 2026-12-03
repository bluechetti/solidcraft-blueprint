//! Validate saved spindle work before loading any entities (#3406).
//! Provenance: our own project grammar and command validation rules.

use super::*;

/// Select the version that can represent all records in the document.
pub(super) fn written_version(entities: &[EntityDto]) -> u32 {
    let holds_tip_form = entities
        .iter()
        .filter_map(|entity| entity.tool.as_ref())
        .any(|tool| !tool.tip_form.is_sharp());
    let ordinary = written_project_version(holds_tip_form);
    let holds_part_in_spindle = entities
        .iter()
        .filter_map(|entity| entity.setup.as_ref())
        .any(|setup| setup.part_in_spindle.is_some());
    let spindle = if holds_part_in_spindle {
        ordinary.max(PART_IN_SPINDLE_PROJECT_VERSION)
    } else {
        ordinary
    };
    // #3592: a setup that states its trunnion pivot or work datum.
    let holds_trunnion_mount = entities
        .iter()
        .filter_map(|entity| entity.setup.as_ref())
        .any(|setup| setup.trunnion_pivot.is_some() || setup.work_datum.is_some());
    let mounted = if holds_trunnion_mount { spindle.max(TRUNNION_MOUNT_PROJECT_VERSION) } else { spindle };
    // #4303: a Contour finish sequence or finish feed steps above every other step.
    let holds_contour_finish = entities.iter().filter_map(|entity| entity.operation.as_ref()).any(|op| {
        matches!(&op.params, ParamsDto::Contour { finish, finish_feed, .. } if finish.is_some() || finish_feed.is_some())
    });
    let finished = if holds_contour_finish { mounted.max(super::file::CONTOUR_FINISH_PROJECT_VERSION) } else { mounted };
    // #4596: a persistent model group steps above every other step.
    let holds_model_group = entities.iter().any(|entity| matches!(entity.kind, Some(EntityKind::ModelGroup)));
    if holds_model_group { finished.max(super::file::MODEL_GROUP_PROJECT_VERSION) } else { finished }
}

pub(super) fn check(file: &ProjectFile) -> Result<(), ProjectError> {
    for dto in &file.entities {
        let Some(setup) = &dto.setup else { continue };
        let Some(mode) = &setup.part_in_spindle else {
            continue;
        };
        if let Some(why) = crate::part_in_spindle::invalid(mode) {
            return Err(corrupt(format!("setup '{}': {why}", dto.name)));
        }
        let machine = match &setup.machine {
            Some(own) => own.machine.as_ref(),
            None => file.machine.as_ref().map(|m| &m.machine),
        };
        let kind = crate::machine::kind(machine);
        if kind != crate::machine::Kind::Mill {
            return Err(corrupt(format!(
                "setup '{}': part-in-spindle mode requires a mill; its machine is a {}",
                dto.name,
                kind.word()
            )));
        }
        for station in &mode.stations {
            if !file.entities.iter().any(|tool| {
                tool.name == station.tool
                    && tool.kind == Some(EntityKind::Tool)
                    && tool.tool.is_some()
            }) {
                return Err(corrupt(format!(
                    "setup '{}': table station '{}' does not name a tool",
                    dto.name, station.tool
                )));
            }
        }
    }
    Ok(())
}
