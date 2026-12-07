//! Bodies handed over in memory by the SolidCraft FieldCraft runs inside (SolidCraft: BluePrint
//! Edition's live link from Design to Simulate): the design's own evaluated B-rep, on the same
//! kernel in the same process, with the persistent face names SolidCraft gave it. Nothing is
//! read from a file or rebuilt.
//!
//! This is the one place a SolidCraft type ([`solidcraft_kernel::Body`]) is taken from outside
//! the crate: only a host that has the very kernel FieldCraft is built with can hand one over.

use std::sync::Arc;

use crate::{Design, Error, Face, Result, Shape};

/// A face of a linked body, by B-rep face index: its persistent name, whether that name follows
/// exact history, and the names of faces merged into it (a reference to one of them finds this
/// face, merged).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedFace {
    pub name: String,
    pub exact: bool,
    pub aliases: Vec<String>,
}

/// A body of the design, as SolidCraft has it.
#[derive(Debug, Clone)]
pub struct LinkedBody {
    pub name: String,
    pub body: solidcraft_kernel::Body,
    /// One per B-rep face, in the body's face order.
    pub faces: Vec<LinkedFace>,
    /// Its colour in the design (sRGB), if it has one.
    pub color: Option<[u8; 3]>,
}

/// The design of `bodies` (the design's `name`): the same as [`crate::open_design`] gives for
/// those bodies, without the feature timeline (the design stays SolidCraft's: no feature graph
/// or defeaturing here). Refused when a body's faces are not one per B-rep face, or two bodies
/// share a name.
pub fn linked_design(name: &str, bodies: Vec<LinkedBody>) -> Result<Design> {
    if bodies.is_empty() {
        return Err(Error::Invalid("link at least one body".into()));
    }
    let mut shapes: Vec<Shape> = Vec::with_capacity(bodies.len());
    for b in bodies {
        if shapes.iter().any(|s| s.name == b.name) {
            return Err(Error::Invalid(format!("two linked bodies are named `{}`", b.name)));
        }
        let count = b.body.face_count();
        if b.faces.len() != count {
            return Err(Error::Invalid(format!("body `{}` has {count} faces but {} names", b.name, b.faces.len())));
        }
        if b.faces.iter().any(|f| f.name.is_empty()) {
            return Err(Error::Invalid(format!("a face of body `{}` has no persistent name", b.name)));
        }
        let faces = b.faces.into_iter().map(|f| Face { name: f.name, exact: f.exact, members: Vec::new(), kept_surface: None }).collect();
        shapes.push(Shape { name: b.name, body: b.body, faces, face_map: Vec::new(), cuts: Vec::new(), color: b.color });
    }
    Ok(Design {
        name: name.to_string(),
        source: Arc::new(shapes.clone()),
        opened: Arc::new(shapes.clone()),
        bodies: shapes,
        errors: Vec::new(),
        cuts: Vec::new(),
        history: None,
        defeat: None,
        // A linked design's bodies come as bodies: no part instances (FieldCraft's own reader
        // finds those in a design's occurrences or a STEP tree).
        instances: Vec::new(),
        instance_warnings: Vec::new(),
        source_instances: Arc::new(Vec::new()),
    })
}

/// The face a piece name is a piece of: `F2:top` for `F2:top#[F4:side:l1]` and for the numbered
/// pieces `F2:top#1` (SolidCraft's names for the pieces of a face a cut split).
pub fn piece_of(name: &str) -> &str {
    solidcraft_doc::naming::strip_piece(name)
}

/// The area centroid of every face of `shape` (by face index), from one tessellation: where each
/// face is, for messages about a face that is gone. `None` for a face with no area.
pub fn face_centres(shape: &Shape) -> Result<Vec<Option<[f64; 3]>>> {
    let mesh = shape.tessellate((shape.size()? * crate::edges::EDGE_TOLERANCE).max(1e-4))?;
    let mut sums = vec![([0.0f64; 3], 0.0f64); shape.faces().len()];
    for (t, &f) in mesh.triangles.iter().zip(&mesh.tri_face) {
        let corner = |i: u32| mesh.positions.get(i as usize).copied();
        let (Some(a), Some(b), Some(c)) = (corner(t[0]), corner(t[1]), corner(t[2])) else { continue };
        let (u, v) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
        let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let w = 0.5 * (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if let Some((sum, area)) = sums.get_mut(f as usize) {
            for (k, s) in sum.iter_mut().enumerate() {
                *s += w * (a[k] + b[k] + c[k]) / 3.0;
            }
            *area += w;
        }
    }
    Ok(sums.into_iter().map(|(sum, area)| (area > 0.0 && area.is_finite()).then(|| sum.map(|s| s / area))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> LinkedBody {
        let body = crate::block([0.0; 3], [10.0, 20.0, 30.0]).unwrap().body;
        let faces = (0..body.face_count()).map(|i| LinkedFace { name: format!("F1:f{i}"), exact: true, aliases: Vec::new() }).collect();
        LinkedBody { name: "Block".into(), body, faces, color: Some([1, 2, 3]) }
    }

    /// A linked body is the design's body as given: its faces carry the names handed over, in
    /// face order, and every face has a centre on the box.
    #[test]
    fn a_linked_body_keeps_its_names_and_measures() {
        let d = linked_design("Part", vec![block()]).unwrap();
        assert_eq!(d.name, "Part");
        let b = d.body("Block").unwrap();
        assert_eq!(b.faces().len(), 6);
        assert_eq!(b.face_index("F1:f3"), Some(3));
        assert!((b.measure().unwrap().volume - 6000.0).abs() < 1e-6);
        assert_eq!(d.source_body("Block").map(|s| s.faces().len()), Some(6));
        assert_eq!(b.color, Some([1, 2, 3]));
        let centres = face_centres(b).unwrap();
        assert!(centres.iter().all(|c| c.is_some_and(|c| c.iter().zip([10.0, 20.0, 30.0]).all(|(v, max)| (-1e-9..=max + 1e-9).contains(v)))));
    }

    #[test]
    fn a_body_whose_names_do_not_fit_is_refused() {
        let mut short = block();
        short.faces.pop();
        assert!(linked_design("Part", vec![short]).is_err());
        assert!(linked_design("Part", vec![block(), block()]).is_err());
        assert!(linked_design("Part", Vec::new()).is_err());
        assert_eq!(piece_of("F2:top#[F4:side:l1]"), "F2:top");
        assert_eq!(piece_of("F2:top"), "F2:top");
    }
}
