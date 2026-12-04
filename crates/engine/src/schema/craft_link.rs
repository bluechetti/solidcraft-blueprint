//! Contracts and result types for `cmd/craft_link.rs` (SolidCraft: BluePrint Edition).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What to send to Simulate: a body or a part; the selection when neither is given.
#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(deny_unknown_fields)]
pub struct CraftSimulateParams {
    /// A body of the design, by name.
    #[serde(default)]
    pub body: Option<String>,
    /// A part (component) of the design, by id: its bodies are sent.
    #[serde(default)]
    pub component: Option<u64>,
    /// Replace a study FieldCraft has open on something else (without it, the call is refused and
    /// the app asks).
    #[serde(default)]
    pub replace: Option<bool>,
}

/// What was sent.
#[derive(Debug, Serialize, JsonSchema)]
pub struct CraftSimulateResult {
    /// The first body sent.
    pub body: String,
    /// Every body sent.
    pub bodies: Vec<String>,
    /// How many faces, with their persistent names, went with them.
    pub faces: usize,
    /// The design's permanent id, which the study's link keeps.
    pub design_id: String,
    /// `new`: a new study; `kept`: the study linked to these bodies took the new geometry.
    pub model: String,
}
