//! Typed parameter-patch fields and omitted defaults on the MCP surface.
//! Provenance: existing CamCraft JSON merge-patch handling; explicit override clearing for #4717.

use crate::operation::{ChainSide, OpParams};
use crate::project;
use serde_json::{Map, Value, json};

pub(super) fn restore_override_defaults(next: &OpParams, back: &mut Map<String, Value>) {
    // Typed rows keep explicit clearing patches known without hiding unknown keys.
    if let OpParams::Contour { chain_overrides, .. } = next {
        back.insert("chain_overrides".into(), json!(chain_overrides.iter().map(|row| json!({
            "entity": row.entity, "chain": row.chain.to_string(),
            "side": row.side.map(ChainSide::word), "reverse": row.reverse,
        })).collect::<Vec<_>>()));
    }
}

/// Context for a failed enum parse: merge patch can retain a former tag.
/// These are merged keys, not a claim that every singleton object is an enum.
pub(super) fn merged_key_context(base: &Value, merged: &Value, path: &str, out: &mut Vec<String>) {
    let (Some(base), Some(merged)) = (base.as_object(), merged.as_object()) else {
        return;
    };
    for (key, value) in merged {
        if let Some(old) = base.get(key) {
            let child = if path.is_empty() { key.clone() } else { format!("{path}.{key}") };
            merged_key_context(old, value, &child, out);
        }
    }
    if !path.is_empty() && base.len() == 1 && merged.len() > 1 && base.keys().all(|k| merged.contains_key(k)) {
        out.push(format!("{path}: {}", merged.keys().cloned().collect::<Vec<_>>().join(", ")));
    }
}

/// The kind's field object of `p`, without its tag.
pub(super) fn fields_of(p: &OpParams) -> Map<String, Value> {
    match project::params_to_json(p) {
        Value::Object(tagged) => tagged.into_iter().next().and_then(|(_, v)| match v {
            Value::Object(m) => Some(m),
            _ => None,
        }),
        _ => None,
    }
    .unwrap_or_default()
}
