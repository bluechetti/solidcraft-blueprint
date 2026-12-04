//! A study's link to a design open in the SolidCraft FieldCraft runs inside (SolidCraft:
//! BluePrint Edition, docs/blueprint/shared-model.md there): which design and body the geometry
//! came from, in memory rather than from a file, and what it looked like then.
//!
//! Saved in the manifest's `geometry` beside the design file a standalone model names; a model
//! with a link names no design file, since its geometry lives in the design. Only the embedded
//! app writes one; a FieldCraft that runs alone keeps it as it is and opens the model's mesh and
//! definitions without the geometry.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Result, invalid};

/// Longest text a link keeps (an id, a name, a hash, a path).
pub const MAX_LINK_TEXT: usize = 4096;

/// Most face places a link keeps.
pub const MAX_LINK_PLACES: usize = 100_000;

/// Where the study's geometry comes from: a body of a design open in SolidCraft.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, try_from = "DesignLinkRepr", into = "DesignLinkRepr")]
pub struct DesignLink {
    /// The app the design is open in (`solidcraft`).
    pub app: String,
    /// The design's permanent id: kept in the design file, the same whatever its path.
    pub source_id: String,
    /// The design's name when the body was last taken, for messages.
    pub design: String,
    /// The bodies taken, by name in the design, with the feature that made each (a body
    /// renamed in the design is found again by it).
    pub bodies: Vec<LinkedBody>,
    /// The design's revision when the bodies were last taken, as the design's app counts them
    /// (opaque; only compared for equality).
    pub revision: String,
    /// The SHA-256 of what was taken (the bodies' exact geometry and face names), hex: the bodies
    /// changed when the design's no longer hashes the same.
    pub hash: String,
    /// Where the design was saved when the bodies were taken; only a hint to find it.
    pub path: Option<String>,
    /// Where each face the model names was when the bodies were last taken (its area centroid,
    /// in millimetres), by `body` then face name: what a missing face's message says.
    pub places: BTreeMap<String, BTreeMap<String, [f64; 3]>>,
}

// Places are finite (checked when read), so equality is an equivalence.
impl Eq for DesignLink {}

/// A body of the design the study takes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LinkedBody {
    pub name: String,
    /// The feature that made it (`F<id>` in face names).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub feature: Option<u64>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DesignLinkRepr {
    app: String,
    source_id: String,
    #[serde(default)]
    design: String,
    bodies: Vec<LinkedBody>,
    #[serde(default)]
    revision: String,
    #[serde(default)]
    hash: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    path: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    places: BTreeMap<String, BTreeMap<String, [f64; 3]>>,
}

impl DesignLink {
    /// Check a link read from a file (hostile) or made by a host.
    pub fn checked(self) -> Result<DesignLink> {
        let text = |what: &str, s: &str| -> Result<()> {
            if s.len() > MAX_LINK_TEXT || s.chars().any(char::is_control) {
                return invalid(format!("a design link's {what} is text of at most {MAX_LINK_TEXT} bytes without control characters"));
            }
            Ok(())
        };
        text("app", &self.app)?;
        text("source id", &self.source_id)?;
        if self.source_id.is_empty() {
            return invalid("a design link names the design it comes from");
        }
        text("design", &self.design)?;
        text("revision", &self.revision)?;
        text("hash", &self.hash)?;
        if let Some(p) = &self.path {
            text("path", p)?;
        }
        if self.bodies.is_empty() || self.bodies.len() > MAX_LINK_PLACES {
            return invalid("a design link takes 1 or more bodies");
        }
        for b in &self.bodies {
            text("body", &b.name)?;
        }
        let places: usize = self.places.values().map(BTreeMap::len).sum();
        if places > MAX_LINK_PLACES {
            return invalid(format!("a design link keeps at most {MAX_LINK_PLACES} face places"));
        }
        for (body, faces) in &self.places {
            text("body", body)?;
            for (face, at) in faces {
                if face.len() > fieldcraft_model::geometry::MAX_GEOMETRY_NAME_LEN || !at.iter().all(|v| v.is_finite()) {
                    return invalid("a design link's face places are named faces at finite points");
                }
            }
        }
        Ok(self)
    }

    /// Where face `face` of `body` was when the bodies were last taken.
    pub fn place(&self, body: &str, face: &str) -> Option<[f64; 3]> {
        self.places.get(body).and_then(|faces| faces.get(face)).copied()
    }
}

impl TryFrom<DesignLinkRepr> for DesignLink {
    type Error = crate::Error;
    fn try_from(r: DesignLinkRepr) -> Result<DesignLink> {
        DesignLink {
            app: r.app,
            source_id: r.source_id,
            design: r.design,
            bodies: r.bodies,
            revision: r.revision,
            hash: r.hash,
            path: r.path,
            places: r.places,
        }
        .checked()
    }
}

impl From<DesignLink> for DesignLinkRepr {
    fn from(l: DesignLink) -> Self {
        DesignLinkRepr {
            app: l.app,
            source_id: l.source_id,
            design: l.design,
            bodies: l.bodies,
            revision: l.revision,
            hash: l.hash,
            path: l.path,
            places: l.places,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link() -> DesignLink {
        DesignLink {
            app: "solidcraft".into(),
            source_id: "a1b2".into(),
            design: "Bracket".into(),
            bodies: vec![LinkedBody { name: "Bracket".into(), feature: Some(2) }],
            revision: "7".into(),
            hash: "00".into(),
            path: Some("/tmp/bracket.solidcraft".into()),
            places: BTreeMap::from([("Bracket".into(), BTreeMap::from([("F2:top".into(), [1.0, 2.0, 3.0])]))]),
        }
    }

    #[test]
    fn a_link_reads_back_and_hostile_ones_are_refused() {
        let text = serde_json::to_string(&link()).unwrap();
        assert_eq!(serde_json::from_str::<DesignLink>(&text).unwrap(), link());
        assert_eq!(link().place("Bracket", "F2:top"), Some([1.0, 2.0, 3.0]));
        for bad in [
            text.replace("\"a1b2\"", "\"\""),
            text.replace("\"Bracket\",\"feature\"", "\"Bra\\u0000\",\"feature\""),
            text.replace("[1.0,2.0,3.0]", "[1.0,2.0,1e999]"),
            text.replace("\"app\"", "\"extra\":1,\"app\""),
        ] {
            assert!(serde_json::from_str::<DesignLink>(&bad).is_err(), "{bad}");
        }
    }
}
