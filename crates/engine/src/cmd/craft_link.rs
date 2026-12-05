//! `craft.simulate` (SolidCraft: BluePrint Edition): send a body or a part to Simulate, where
//! FieldCraft takes its exact B-rep and face names in memory and keeps a live link to it
//! (docs/blueprint/shared-model.md). Simulate is the app's: it runs in the window
//! (`crates/ui-egui/src/craft_link.rs`), which takes the call before it reaches here; a session
//! without the app refuses it and changes nothing.

use serde_json::Value;

use super::CommandSpec;
use crate::schema::craft_link::{CraftSendToParams, CraftSimulateParams, CraftSimulateResult};
use crate::schema::{TypedContract, output_schema_for};
use crate::{EngineError, Result, Session};

const SIMULATE_CONTRACT: TypedContract<CraftSimulateParams> = TypedContract::new();
const SEND_TO_CONTRACT: TypedContract<CraftSendToParams> = TypedContract::new();

pub static COMMANDS: &[CommandSpec] = &[
    CommandSpec::new("craft.send_to", "Send To", crate::checked!("craft.send_to", send_to))
        .icon("export")
        .noundo()
        .doc_only()
        .contract(&SEND_TO_CONTRACT)
        .params(
            "to: simulate|manufacture|electronics, body?: a body's name, component?: a part's id, face?: a face index of body, \
             replace?: bool, join?: replace|model|setup (Manufacture, while it machines other bodies: they leave with \
             their operations, or the body is machined beside them, or in a new setup) (default: the selected body, part or \
             face) → what the workspace took. One way into the three linked \
             workspaces, as the body, part and face menus' Send to: Simulate and Manufacture take the body (a part: Simulate takes \
             all of its bodies, Manufacture one body), linked to this design; Electronics makes a board from a flat face (from a \
             body or part: its largest flat face), linked. craft.simulate is the same as to: simulate. Only the app has the \
             workspaces: headless calls are refused",
        ),
    CommandSpec::new("craft.simulate", "Send to Simulate", crate::checked!("craft.simulate", simulate))
    .icon("curvature_map")
    .noundo()
    .doc_only()
    .contract(&SIMULATE_CONTRACT)
    .output(output_schema_for::<CraftSimulateResult>)
    .params(
        "body?: a body's name, or component?: a part's id (default: the selected body or part) → body, bodies, faces, design_id, model: \
         new|kept. Sends the body (a part: its bodies) to the Simulate workspace: FieldCraft takes the exact B-rep with every face's \
         persistent name and links the study to this design by its permanent id (made on the first send and saved with the design). \
         A study FieldCraft has open on something else is replaced only with replace: true (the app asks first); the same body sent \
         again updates the study's geometry and re-resolves its picks. Only the app has Simulate: headless calls are refused",
        ),
];

fn send_to(_s: &mut Session, _p: &Value) -> Result<Value> {
    Err(EngineError::Other("craft.send_to sends to the app's Simulate, Manufacture and Electronics workspaces; there are none in a headless session".into()))
}

fn simulate(_s: &mut Session, _p: &Value) -> Result<Value> {
    Err(EngineError::Other("craft.simulate sends a body to the app's Simulate workspace; there is none in a headless session".into()))
}
