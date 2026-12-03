//! Post a simultaneous 5-axis section on a non-RTCP AC table-table
//! machine (#3590): the shared IK solver turns each tool tip and tool axis
//! into pre-compensated machine `X Y Z A C`, and the shared `G93` solver
//! gives each feed block its inverse-time `F`.
//! Provenance: the clean-room XYZAC trunnion model of `crate::kinematics`
//! and the RS-274 inverse-time feed of `post::g93`; no vendor material
//! consulted.
//!
//! The pass runs only when all three hold: the machine states
//! `controller.rtcp: false`, the section states `PARAM SectionMode
//! "simultaneous 5-axis"`, and the script declares
//! `trunnionInverseKinematics = true`. Every other stream comes back
//! untouched. Inside the pass, the stream's A/B/C angles are read as the
//! part-frame tool axis (`cl::angles_to_axis`); a zero-motion duplicate is
//! dropped; a solved pose outside the stated linear travel, an arc, a canned cycle, cutter compensation or a probing,
//! threading, torch or jet record is refused by name, never guessed. So is
//! a section whose work offset origin (`OriginX/Y/Z`) is not at the world
//! origin: the pass solves about the world origin (#5223).
//!
//! Each move is chord-subdivided, rapids included, so the tip stays on the
//! stated straight line while A or C turns. A section starts where the
//! machine is: after a section that the pass solved, the solver keeps that
//! pose and its C winding; after a 3-axis pose, the move into the section is
//! subdivided from there. After a tilted pose that the pass did not solve,
//! the machine pose is not known, and the section is refused.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::cnc::{MoveRec, Record};
use super::js::Script;
use super::js_host::is_true;
use super::section_mode::read_section_mode;
use super::trunnion_config::{ac_trunnion, machine_of, TrunnionOverrides};
use super::wcs_rotate::{chunk_bounds, read_finite};
use super::PostError;
use crate::cl::angles_to_axis;
use crate::kinematics::{
    forward_part, solve_g93_solved_moves, solve_path_from, AcTrunnionConfig, G93Decision, G93Options,
    MachinePose, PathMove, PathOptions, SolvedMove,
};
use crate::machine::Machine;

/// The script property of a block's inverse-time feed (min^-1); `null`
/// on a rapid and on the first positioning block of a section.
pub const INVERSE_TIME_FEED: &str = "InverseTimeFeed";

/// The script manifest flag that opts in.
pub const MANIFEST: &str = "trunnionInverseKinematics";

/// Extra script properties for each returned record (same index).
pub type Extra = Vec<Option<BTreeMap<String, Value>>>;

/// Run the pass. Returns the records and their extra properties; the
/// extras are empty when the pass does not run.
pub fn apply(records: Vec<Record>, mch: &Value, script: &mut Script) -> Result<(Vec<Record>, Extra), PostError> {
    if mch.pointer("/controller/rtcp") != Some(&Value::Bool(false)) {
        return Ok((records, Vec::new()));
    }
    let spans = chunk_bounds(&records);
    let mut simultaneous = Vec::with_capacity(spans.len());
    for &(a, b) in &spans {
        let mode = read_section_mode(records.get(a..b).unwrap_or(&[])).map_err(|e| PostError::Refused(e.to_string()))?;
        simultaneous.push(mode.is_some_and(|m| m.is_simultaneous()));
    }
    if !simultaneous.iter().any(|s| *s) {
        return Ok((records, Vec::new()));
    }
    let src = format!("typeof {MANIFEST} !== 'undefined' && {MANIFEST} === true");
    if !is_true(&script.eval_src(&src)?) {
        return Ok((records, Vec::new()));
    }
    let machine = machine_of(mch).map_err(PostError::Refused)?;
    let mut out = Vec::with_capacity(records.len());
    let mut extra = Vec::with_capacity(records.len());
    let mut start = None;
    let mut origin = [0.0_f64; 3];
    for (&(a, b), sim) in spans.iter().zip(simultaneous) {
        let chunk = records.get(a..b).unwrap_or(&[]);
        work_origin(chunk, &mut origin, sim)?;
        let end = if sim {
            section(chunk, &machine, start, &mut out, &mut extra)?
        } else {
            out.extend(chunk.iter().cloned());
            extra.resize(out.len(), None);
            stream_end(chunk)
        };
        start = end.or(start);
    }
    Ok((out, extra))
}

/// Where the machine is when a section starts.
#[derive(Clone, Copy, Debug)]
enum Start {
    /// The last pose that the pass solved: machine X Y Z with the work
    /// datum added (a datum change between sections keeps the pose), and
    /// the machine A and C.
    Solved { abs: [f64; 3], a: f64, c: f64 },
    /// The last move of a section that the pass left alone: the stream's
    /// tool tip and stated rotary angles (absent angles mean zero).
    Stream { tip: [f64; 3], abc: [f64; 3] },
}

/// The last move of a section that the pass posts unchanged.
fn stream_end(chunk: &[Record]) -> Option<Start> {
    chunk.iter().rev().find_map(|r| match r {
        Record::Move(m) => Some(Start::Stream { tip: [m.x, m.y, m.z], abc: m.abc.unwrap_or([0.0; 3]) }),
        _ => None,
    })
}

type Pose = ([f64; 3], [f64; 3]);

/// The solver seed and the part pose of `start` for this section's `cfg`.
fn entry(start: Option<Start>, cfg: &AcTrunnionConfig) -> Result<(Option<MachinePose>, Option<Pose>), String> {
    match start {
        None => Ok((None, None)),
        Some(Start::Solved { abs, a, c }) => {
            let m = MachinePose { xyz: [0, 1, 2].map(|k| abs[k] - cfg.work_datum[k]), a_deg: a, c_deg: c };
            let p = forward_part(cfg, m).map_err(|e| e.to_string())?;
            Ok((Some(m), Some((p.tip, p.axis))))
        }
        // A vertical tool axis alone does not establish the table's C.
        Some(Start::Stream { tip, abc }) if abc == [0.0; 3] => {
            Ok((None, Some((tip, [0.0, 0.0, 1.0]))))
        }
        Some(Start::Stream { tip, abc }) => Err(format!(
            "the section starts after a rotated move (tip {tip:?}, rotary angles {abc:?}) of a section that the non-RTCP AC trunnion pass did not solve; the machine pose there is not known - end that section with A, B and C all zero, or post with RTCP"
        )),
    }
}

/// Add record `i`'s extra properties, if the pass gave it any.
pub fn extend(p: &mut BTreeMap<String, Value>, extra: &Extra, i: usize) {
    if let Some(Some(e)) = extra.get(i) {
        p.extend(e.clone());
    }
}

/// Each solved pose must be inside the stated linear travel. A linear
/// `travel` is a stroke in program coordinates (`assets/machines/AGENTS.md`,
/// #457), so the check reads the posted XYZ. A straight machine move between
/// two poses in the travel box stays in that box, so the end points are
/// sufficient. An axis that states no travel is not checked.
fn within_travel(machine: &Machine, solved: &[SolvedMove]) -> Result<(), String> {
    const TOL: f64 = 1e-6;
    let travel = ["X", "Y", "Z"].map(|n| machine.axes.iter().find(|a| !a.rotary && a.name == n).and_then(|a| a.travel));
    let poses = solved.first().map(|s| &s.from).into_iter().chain(solved.iter().map(|s| &s.to));
    for (n, pose) in poses.enumerate() {
        for (k, name) in ["X", "Y", "Z"].iter().enumerate() {
            let Some((lo, hi)) = travel[k] else { continue };
            let at = pose.xyz[k];
            if !(at >= lo - TOL && at <= hi + TOL) {
                return Err(format!(
                    "solved pose {n} (X {:.4} Y {:.4} Z {:.4} A {:.4} C {:.4}) puts {name} at {at:.4} mm in program coordinates, outside the {name} travel [{lo}, {hi}] - the part does not fit this trunnion at this datum",
                    pose.xyz[0], pose.xyz[1], pose.xyz[2], pose.a_deg, pose.c_deg
                ));
            }
        }
    }
    Ok(())
}

fn same(a:([f64; 3], [f64; 3]), b: ([f64; 3], [f64; 3])) -> bool {
    let near = |p: [f64; 3], q: [f64; 3], tol: f64| p.iter().zip(q).all(|(x, y)| (x - y).abs() <= tol);
    near(a.0, b.0, 1e-9) && near(a.1, b.1, 1e-12)
}

/// What a record that the pass cannot post is, by name.
fn foreign(r: &Record) -> Option<&'static str> {
    Some(match r {
        Record::Cycle(_) => "a canned cycle",
        Record::Comp { side: Some(_), .. } => "cutter compensation",
        Record::Touch(_) | Record::Found(_) | Record::Retreat(_) | Record::Guard(_) | Record::Probe { .. } => {
            "a probing record"
        }
        Record::Thread(_) => "a threading record",
        Record::Plasma(_) | Record::Torch(_) => "a torch record",
        Record::Waterjet(_) | Record::Jet(_) => "a jet record",
        _ => return None,
    })
}

/// Read the chunk's work offset origin into the modal `origin` (world
/// coordinates, mm; `OriginX/Y/Z` stay until a section states them again).
/// The pass solves each record about the world origin, and the trunnion
/// stands the work offset on the C line, so a simultaneous section
/// (`sim`) whose origin is elsewhere is refused by name (#5223).
fn work_origin(chunk: &[Record], origin: &mut [f64; 3], sim: bool) -> Result<(), PostError> {
    const TOL: f64 = 1e-6;
    let mut op = None;
    for r in chunk {
        let Record::Param { name, value } = r else { continue };
        match name.as_str() {
            "OriginX" => origin[0] = read_finite(value, name)?,
            "OriginY" => origin[1] = read_finite(value, name)?,
            "OriginZ" => origin[2] = read_finite(value, name)?,
            "OperationName" => op = op.or(value.as_str()),
            _ => {}
        }
    }
    if !sim || origin.iter().all(|v| v.abs() <= TOL) {
        return Ok(());
    }
    Err(PostError::Refused(format!(
        "operation {}: the work offset origin of the simultaneous 5-axis section is at X {:.4} Y {:.4} Z {:.4} mm, not at the world origin; the non-RTCP AC trunnion pass solves about the world origin and would turn the part about the wrong point - put the setup's work offset origin on the world origin, or post with RTCP",
        op.unwrap_or("(unnamed)"),
        origin[0],
        origin[1],
        origin[2]
    )))
}

/// Post one simultaneous section from `start`; returns where it ends.
fn section(
    chunk: &[Record],
    machine: &Machine,
    start: Option<Start>,
    out: &mut Vec<Record>,
    extra: &mut Extra,
) -> Result<Option<Start>, PostError> {
    let op = chunk.iter().find_map(|r| match r {
        Record::Param { name, value } if name == "OperationName" => value.as_str(),
        _ => None,
    });
    let who = format!("operation {}", op.unwrap_or("(unnamed)"));
    let refuse = |why: String| PostError::Refused(format!("{who}: {why}"));
    let mut ov = TrunnionOverrides::default();
    for r in chunk {
        if let Record::Param { name, value } = r {
            ov.read(name, value).map_err(refuse)?;
        }
        if let Some(what) = foreign(r) {
            return Err(refuse(format!(
                "{what} in a simultaneous 5-axis section is not posted by the non-RTCP AC trunnion pass"
            )));
        }
    }
    let (cfg, limits) = ac_trunnion(machine, &ov).map_err(refuse)?;
    let (seed, mut prev) = entry(start, &cfg).map_err(refuse)?;
    let mut path = Vec::new();
    // For each record of the chunk: the index of its path move, if any.
    let mut slot = vec![None; chunk.len()];
    let mut ordinal = 0usize;
    for (k, r) in chunk.iter().enumerate() {
        let Record::Move(m) = r else { continue };
        ordinal += 1;
        if m.center.is_some() {
            return Err(refuse(format!(
                "move {ordinal} of the simultaneous 5-axis section is an arc; the non-RTCP AC trunnion pass takes straight moves only - linearize the arc or post with RTCP"
            )));
        }
        let axis = angles_to_axis(m.abc.unwrap_or([0.0; 3]))
            .ok_or_else(|| refuse(format!("move {ordinal} states a non-finite tool axis")))?;
        let now = ([m.x, m.y, m.z], axis);
        let from = match prev {
            // The first move is kept: it positions the machine for the section.
            Some(p) if same(p, now) && !path.is_empty() => continue,
            Some(p) => p,
            None => now,
        };
        if let Some(s) = slot.get_mut(k) {
            *s = Some(path.len());
        }
        path.push(PathMove {
            kind: m.kind,
            from_tip: from.0,
            to_tip: now.0,
            from_axis: from.1,
            to_axis: now.1,
            feed: m.feed,
            safe_retract: false,
        });
        prev = Some(now);
    }
    // A rapid that turns A or C is subdivided as a feed is: else the tip
    // leaves the stated line during the block.
    let opts = PathOptions { subdivide_rapids: true, ..PathOptions::default() };
    let solved = solve_path_from(&cfg, seed, &path, &opts).map_err(|e| refuse(e.to_string()))?;
    within_travel(machine, &solved).map_err(refuse)?;
    let feeds = solve_g93_solved_moves(&solved, &limits, &G93Options::default()).map_err(|e| refuse(e.to_string()))?;
    let mut segs = solved.iter().zip(feeds).peekable();
    for (k, r) in chunk.iter().enumerate() {
        let Record::Move(m) = r else {
            out.push(r.clone());
            extra.push(None);
            continue;
        };
        // A zero-motion duplicate has no path move: it is not posted.
        let Some(j) = slot.get(k).copied().flatten() else { continue };
        while let Some((seg, (_, decision))) = segs.next_if(|(s, _)| s.source_index == j) {
            let f = match decision {
                G93Decision::Feed(t) => json!(t.f_inv_min),
                G93Decision::Rapid => Value::Null,
                // Zero motion: kept only as the section's first positioning block.
                G93Decision::Skip if j == 0 => Value::Null,
                G93Decision::Skip => continue,
            };
            out.push(Record::Move(MoveRec {
                x: seg.to.xyz[0],
                y: seg.to.xyz[1],
                z: seg.to.xyz[2],
                abc: Some([seg.to.a_deg, 0.0, seg.to.c_deg]),
                ..m.clone()
            }));
            extra.push(Some(BTreeMap::from([(INVERSE_TIME_FEED.to_owned(), f)])));
        }
    }
    Ok(solved.last().map(|s| Start::Solved {
        abs: [0, 1, 2].map(|k| s.to.xyz[k] + cfg.work_datum[k]),
        a: s.to.a_deg,
        c: s.to.c_deg,
    }))
}
