//! BluePrint Edition's live link from Design: the picks a design's update broke, which block
//! Generate until they are picked again, and the model a host hands in.

use camcraft_app::commands::ImportModel;
use camcraft_app::commands::update_model_follow::PickNote;
use camcraft_app::model;

use super::{CommandKind, ErrorScope, State};

/// How a refusal names the picks a design's update broke ([`State::link_refusal`]).
pub(crate) const LINK_GONE: &str = "the design changed and these picks are gone";

impl State {
    /// The picks a host's update left broken that still are (`host_link_broken`): their
    /// operations as the update left them.
    pub fn link_broken(&mut self) -> Vec<PickNote> {
        let world = &self.world;
        self.host_link_broken.retain(|(note, op)| {
            model::find_by_name(world, &note.operation).and_then(|e| model::operation_of(world, &e)).is_some_and(|now| now == *op)
        });
        self.host_link_broken.iter().map(|(n, _)| n.clone()).collect()
    }

    /// Why generating `op` (every operation: `None`) is refused while the link has broken
    /// picks: each one named. `None` when nothing in the way is broken.
    pub fn link_refusal(&mut self, op: Option<&str>) -> Option<String> {
        let broken: Vec<_> = self.link_broken().into_iter().filter(|n| op.is_none_or(|o| n.operation == o)).collect();
        if broken.is_empty() {
            return None;
        }
        let each: Vec<String> = broken.iter().map(|n| format!("{} '{}' in {}", n.kind, n.names.join(", "), n.label)).collect();
        Some(format!("{LINK_GONE}: {} - pick them again", each.join("; ")))
    }

    /// An update landed: the picks it could not follow (`lost`) replace any older note of the
    /// same picks, each with its operation as the update left it.
    pub(super) fn note_link_lost(&mut self, lost: Vec<PickNote>) {
        self.host_link_broken.retain(|(n, _)| !lost.iter().any(|l| l.operation == n.operation && l.names == n.names));
        for note in lost {
            if let Some(op) = model::find_by_name(&self.world, &note.operation).and_then(|e| model::operation_of(&self.world, &e)) {
                self.host_link_broken.push((note, op));
            }
        }
    }

    /// A model handed in by a host app (BluePrint Edition: a SolidCraft body, meshed in memory
    /// from the live B-rep), landed as a file import does: one history step.
    pub(crate) fn host_import(&mut self, file_name: &str, bytes: &[u8]) -> Result<(), String> {
        let command = ImportModel::from_bytes(file_name, bytes, None).map_err(|e| e.to_string())?;
        self.finish_import(Ok(command));
        // Straight onto a setup: the first one, with box stock 2 mm round the model.
        if camcraft_app::setup::names(&self.world).is_empty() {
            self.pending.push_back(CommandKind::CreateSetup { name: None, datum_from: None });
            if let Some((shape, pos)) = model::solid_world_aabb(&self.world).and_then(|b| camcraft_app::stock::fit_box(&b, 2.0)) {
                self.pending.push_back(CommandKind::SetStock { shape, pos: [pos.x, pos.y, pos.z], yaw_deg: 0.0 });
            }
        }
        Ok(())
    }
}
