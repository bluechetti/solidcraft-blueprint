//! `geometry.link`: SolidCraft: BluePrint Edition's live link from Design to Simulate.
//!
//! The host (SolidCraft, with FieldCraft drawn in its window) hands FieldCraft the bodies of a
//! design in memory ([`Session::link_inbox`]: the design's own evaluated B-rep and its persistent
//! face names, [`fieldcraft_geometry::linked`]); this command makes them the geometry, as
//! `geometry.open` makes a design file's, and keeps a [`DesignLink`] in place of the file. Taken
//! again after the design changed, it re-resolves every face the model names, by the outcomes of
//! SolidCraft's RFC 0001 (§4): exact, merged, split, by geometry or missing. A missing face is
//! never dropped: its definition keeps naming it, [`broken`] lists it with where it was, and
//! [`refusal`] keeps the solvers from running until it is picked again or removed.
//!
//! Nothing here runs without a host: a session nobody handed bodies to refuses the command, and a
//! model without a link is never refused a solve.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use fieldcraft_geometry::Design;
use fieldcraft_geometry::linked::{face_centres, piece_of};
use fieldcraft_io::link::DesignLink;
use fieldcraft_model::{Entity, GeometryRef, Model};
use serde_json::{Value, json};

use crate::{CommandKind, CommandSpec, EngineError, Result, Session};

/// What the host hands over for `geometry.link`.
#[derive(Debug, Clone)]
pub struct Delivery {
    /// The bodies ([`fieldcraft_geometry::linked::linked_design`]).
    pub design: Design,
    /// Per body: the names of faces merged into another face, and the face each is part of now.
    pub aliases: BTreeMap<String, BTreeMap<String, String>>,
    /// The link the study keeps: where the bodies come from. Its places are filled in here.
    pub link: DesignLink,
}

pub const LINK: CommandSpec = CommandSpec {
    id: "geometry.link",
    label: "Link Design",
    params: r#"{"model"?: "keep"} — takes the bodies the SolidCraft FieldCraft runs inside handed over in memory (SolidCraft: BluePrint Edition's Simulate; only that host has them, and each hand-over is taken once) as the geometry, with their persistent face names, in place of a design file; the model keeps a link to the design (its permanent id, the bodies, the revision and hash taken, a path hint) and saves it. `model`: "keep" (default) keeps the mesh and every definition and re-resolves each face they name: `exact` (the face is there), `merged` (another face now answers to its name: the name moves to it), `split` (pieces carry its name: sets take every piece), `geometry` (found by geometry only, from where the mesh lies or a name SolidCraft worked out from geometry: check it) or `missing` (gone: the definition keeps it, and solving is refused until it is picked again or removed); "new" starts a new model with the bodies. Replies `outcomes` (one per use of a face: {owner, body, face, outcome, now, users, was_at}), `broken` (the missing ones, with the loads and boundary conditions on them), and `warnings` and `stale` as geometry.open does. One undo step"#,
    form: Some(super::forms::LINK_DESIGN),
    kind: CommandKind::Model,
    requires: &[],
    run: link,
};

/// What became of a face a definition names, when the linked bodies were taken again.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    /// The face is there by its name.
    Exact,
    /// Another face answers to the name (faces merged, or the pieces of a face joined again):
    /// the name moved to it.
    Merged,
    /// Pieces of the face carry its name: the sets that named it take every piece.
    Split,
    /// Found by geometry only: where the mesh on it lies, or a name SolidCraft worked out from
    /// geometry. Kept; check it.
    Geometry,
    /// Gone.
    Missing,
}

impl Outcome {
    pub fn id(self) -> &'static str {
        match self {
            Outcome::Exact => "exact",
            Outcome::Merged => "merged",
            Outcome::Split => "split",
            Outcome::Geometry => "geometry",
            Outcome::Missing => "missing",
        }
    }
}

/// A face reference and what it resolved to.
#[derive(Clone, Debug)]
struct Found {
    outcome: Outcome,
    /// The face names it names now.
    now: Vec<String>,
}

/// What `r` (a face of a linked body) is in `design`.
fn classify(design: &Design, aliases: &BTreeMap<String, BTreeMap<String, String>>, r: &GeometryRef) -> Option<Found> {
    let Entity::Face(name) = &r.entity else { return None };
    let shape = design.body(&r.body)?;
    if let Some(face) = shape.faces().iter().find(|f| &f.name == name) {
        let outcome = if face.exact { Outcome::Exact } else { Outcome::Geometry };
        return Some(Found { outcome, now: vec![name.clone()] });
    }
    // The pieces of a face a cut split carry its name with their qualifiers.
    let pieces: Vec<String> = shape.faces().iter().filter(|f| piece_of(&f.name) == name.as_str()).map(|f| f.name.clone()).collect();
    if !pieces.is_empty() {
        return Some(Found { outcome: Outcome::Split, now: pieces });
    }
    // A face merged into another answers to that one's name; a piece whose face is whole
    // again is that face.
    let merged = aliases.get(&r.body).and_then(|a| a.get(name)).cloned().or_else(|| {
        let stem = piece_of(name);
        (stem != name.as_str()).then(|| stem.to_string())
    });
    if let Some(now) = merged.filter(|n| shape.face_index(n).is_some()) {
        return Some(Found { outcome: Outcome::Merged, now: vec![now] });
    }
    Some(Found { outcome: Outcome::Missing, now: Vec::new() })
}

/// Name `to` in place of `from` in every set that names `from`.
fn replace_in_sets(model: &mut Model, from: &GeometryRef, to: &[GeometryRef]) -> Result<()> {
    let named: Vec<(String, fieldcraft_model::sets::Set)> =
        model.sets().iter().filter(|(_, set)| set.geometry.contains(from)).map(|(n, s)| (n.clone(), s.clone())).collect();
    for (name, mut set) in named {
        set.geometry.retain(|g| g != from);
        set.geometry.extend(to.iter().cloned());
        model.replace_set(&name, set)?;
    }
    Ok(())
}

/// The bodies a session's link takes, by name.
fn linked_bodies(s: &Session) -> BTreeSet<String> {
    s.sources.link.iter().flat_map(|l| l.bodies.iter().map(|b| b.name.clone())).collect()
}

/// The set an owner string (``set `top` ``) names, if it is one of the model's.
fn set_of<'a>(model: &'a Model, owner: &str) -> Option<&'a str> {
    model.sets().keys().map(String::as_str).find(|n| owner == format!("set `{n}`"))
}

/// A face a definition names that the linked design no longer has.
#[derive(Clone, Debug, PartialEq)]
pub struct Broken {
    /// What names it (``set `top` ``, ``edge seed``, …).
    pub owner: String,
    /// The set, when a set names it.
    pub set: Option<String>,
    /// The definitions acting through that set (``load `push` ``, ``boundary condition `clamp` ``).
    pub users: Vec<String>,
    pub reference: GeometryRef,
    /// Where the face was when the bodies were taken before (mm), when known.
    pub was_at: Option<[f64; 3]>,
}

impl Broken {
    /// One line naming what is broken, the face and where it was, and what to do.
    pub fn message(&self) -> String {
        let face = self.reference.entity.name().unwrap_or_default();
        let what = if self.users.is_empty() { self.owner.clone() } else { format!("{} (on {})", self.users.join(", "), self.owner) };
        let place = self.was_at.map(|p| format!(" (it was at {:.3}, {:.3}, {:.3} mm)", p[0], p[1], p[2])).unwrap_or_default();
        format!(
            "{what} names face `{face}` of body `{}`, which the design no longer has{place}: pick the face again or remove it",
            self.reference.body
        )
    }

    pub fn json(&self) -> Value {
        json!({
            "owner": self.owner,
            "set": self.set,
            "users": self.users,
            "reference": self.reference,
            "was_at": self.was_at,
            "message": self.message(),
        })
    }
}

/// The faces the model names on the linked bodies that the design no longer has: empty for a
/// model with no link or no linked geometry.
pub fn broken(s: &Session) -> Vec<Broken> {
    let (Some(link), Some(design)) = (s.sources.link.as_ref(), s.design.as_deref()) else { return Vec::new() };
    let bodies = linked_bodies(s);
    super::names::stale_uses(&s.model, design)
        .into_iter()
        .filter(|u| bodies.contains(&u.reference.body) && matches!(u.reference.entity, Entity::Face(_)))
        .map(|u| {
            let set = set_of(&s.model, &u.owner).map(str::to_string);
            let users = set.as_deref().map(|n| s.model.set_users(n)).unwrap_or_default();
            let was_at = u.reference.entity.name().and_then(|f| link.place(&u.reference.body, f));
            Broken { owner: u.owner, set, users, reference: u.reference, was_at }
        })
        .collect()
}

/// Why a solve may not run now: a face a definition names is gone from the linked design.
pub fn refusal(s: &Session) -> Option<String> {
    let broken = broken(s);
    if broken.is_empty() {
        return None;
    }
    let lines: Vec<String> = broken.iter().map(Broken::message).collect();
    Some(format!("not solved: the linked design changed and {} face{} the model names {} gone. {}", lines.len(), if lines.len() == 1 { "" } else { "s" }, if lines.len() == 1 { "is" } else { "are" }, lines.join("; ")))
}

fn link(s: &mut Session, p: &Value) -> Result<Value> {
    let new_model = match p.get("model") {
        None | Some(Value::Null) => false,
        Some(v) => match v.as_str() {
            Some("keep") => false,
            Some("new") => true,
            _ => return Err(EngineError::Params(r#"`model` must be "keep" or "new""#.into())),
        },
    };
    // Not a parameter's fault: the session's state (no host handed bodies over).
    let delivery = s.link_inbox.take().ok_or_else(|| {
        EngineError::Geometry(fieldcraft_geometry::Error::Invalid(
            "there are no bodies to link: Simulate takes them from SolidCraft's Design (a body's Simulate)".into(),
        ))
    })?;
    let Delivery { design: opened, aliases, link } = Arc::unwrap_or_clone(delivery);
    let link = link.checked()?;
    let before = s.sources.link.clone();
    if new_model {
        let mut model = Model::default();
        model.set_display_units(s.model.display_units().cloned());
        s.model = model;
        s.surfaces.clear();
        s.sources.meshes.clear();
        s.results_view = None;
        s.set_document(Default::default());
    }
    let bodies: BTreeSet<String> = opened.bodies.iter().map(|b| b.name.clone()).collect();
    // Each face of the linked bodies the model names, resolved once.
    let uses: Vec<fieldcraft_model::NameUse> = s.model.name_uses().into_iter().filter(|u| bodies.contains(&u.reference.body)).collect();
    let mut found: BTreeMap<GeometryRef, Found> = BTreeMap::new();
    for u in &uses {
        if !found.contains_key(&u.reference)
            && let Some(f) = classify(&opened, &aliases, &u.reference)
        {
            found.insert(u.reference.clone(), f);
        }
    }
    // Merged names move to the face that has them now; sets take every piece of a split face.
    for (r, f) in &mut found {
        let to: Vec<GeometryRef> = f.now.iter().filter_map(|n| GeometryRef::face(r.body.clone(), n.clone()).ok()).collect();
        match f.outcome {
            Outcome::Merged => {
                if let [one] = to.as_slice()
                    && s.model.rename_entity(r, one).is_err()
                {
                    // The face's new name is in use already (a set names both): sets drop the old one.
                    replace_in_sets(&mut s.model, r, &to)?;
                }
            }
            Outcome::Split => replace_in_sets(&mut s.model, r, &to)?,
            _ => {}
        }
    }
    // The rest are looked for where the model's mesh lies (`names::reconcile`), as opening a
    // design file again does: a face found so is kept by geometry, to be checked.
    let cut = super::datum::partitioned(&opened, &s.model)?;
    let (design, names) = super::names::reconcile(&mut s.model, None, &opened, cut)?;
    for r in &names.renamed {
        if let Some(f) = found.get_mut(&r.from) {
            f.outcome = Outcome::Geometry;
            f.now = r.to.entity.name().map(str::to_string).into_iter().collect();
        }
    }
    let fit = super::geometry::fit(s, &design);
    // Where every face of the linked bodies is now, kept with the link; a face gone that the
    // model still names keeps where it was, so its message can say.
    let mut link = link;
    let same_source = before.as_ref().is_some_and(|b| b.source_id == link.source_id);
    let old = if same_source { before.as_ref().map(|b| b.places.clone()).unwrap_or_default() } else { BTreeMap::new() };
    let mut used: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for u in s.model.name_uses() {
        if let (true, Entity::Face(f)) = (bodies.contains(&u.reference.body), &u.reference.entity) {
            used.entry(u.reference.body.clone()).or_default().insert(f.clone());
        }
    }
    for shape in &opened.bodies {
        let mut places: BTreeMap<String, [f64; 3]> = BTreeMap::new();
        if let Some(was) = old.get(&shape.name) {
            let names_used = used.get(&shape.name);
            places.extend(was.iter().filter(|(f, _)| names_used.is_some_and(|u| u.contains(*f))).map(|(f, p)| (f.clone(), *p)));
        }
        if let Ok(centres) = face_centres(shape) {
            for (face, centre) in shape.faces().iter().zip(centres) {
                if let Some(c) = centre {
                    places.insert(face.name.clone(), c);
                }
            }
        }
        link.places.insert(shape.name.clone(), places);
    }
    link.places.retain(|_, faces| !faces.is_empty());
    let other = before.as_ref().is_none_or(|b| b.source_id != link.source_id || b.bodies != link.bodies);
    s.design = Some(Arc::new(design));
    s.sources.design = None;
    s.sources.link = Some(link);
    if new_model || other {
        s.mark_opened();
    }
    // One line per use, with what it names now.
    let outcomes: Vec<Value> = uses
        .iter()
        .filter_map(|u| {
            let f = found.get(&u.reference)?;
            let users = set_of(&s.model, &u.owner).map(|n| s.model.set_users(n)).unwrap_or_default();
            let was_at = u.reference.entity.name().and_then(|n| s.sources.link.as_ref().and_then(|l| l.place(&u.reference.body, n)));
            Some(json!({
                "owner": u.owner,
                "body": u.reference.body,
                "face": u.reference.entity.name(),
                "outcome": f.outcome.id(),
                "now": f.now,
                "users": users,
                "was_at": was_at,
            }))
        })
        .collect();
    let outcomes = dedup(outcomes);
    let broken: Vec<Value> = broken(s).iter().map(Broken::json).collect();
    let warnings: Vec<String> = names.warnings();
    Ok(json!({
        "bodies": s.design.as_deref().map(|d| d.bodies.iter().map(|b| b.name.clone()).collect::<Vec<_>>()).unwrap_or_default(),
        "model": if new_model { "new" } else { "kept" },
        "outcomes": outcomes,
        "broken": broken,
        "warnings": warnings,
        "related": fit.related,
        "stale": super::geometry::stale_json(&fit, &names),
    }))
}

/// `values` without repeats, in order.
fn dedup(values: Vec<Value>) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::with_capacity(values.len());
    for v in values {
        if !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    /// Without a host there is nothing to link, and a model with no link is never refused a solve
    /// for it.
    #[test]
    fn link_needs_a_host_and_an_unlinked_model_solves_as_before() {
        let mut s = Session::default();
        let e = s.execute("geometry.link", &json!({})).unwrap_err().to_string();
        assert!(e.contains("no bodies to link"), "{e}");
        let e = s.execute("geometry.link", &json!({"model": "other"})).unwrap_err().to_string();
        assert!(e.contains("keep"), "{e}");
        assert!(super::broken(&s).is_empty());
        assert!(super::refusal(&s).is_none());
        // A solve is refused for its own reasons, not the link's.
        let e = s.execute("solve.static", &json!({})).unwrap_err().to_string();
        assert!(!e.contains("linked design"), "{e}");
    }
}
