//! BluePrint Edition: the parts' 3D models when the board is sent to Design (`crate::pcb_link`).
//!
//! A footprint names its model as KiCad does: a path, usually `${KICAD9_3DMODEL_DIR}/<lib>.3dshapes/
//! <name>.wrl`, with an offset, a rotation and a scale. The basic-components footprints name the
//! KiCad package that fits them (`pcbcraft_app::basic_model`). The path is looked up in the 3D
//! model library set in Settings › Electronics (a copy of KiCad's `kicad-packages3D`, or any folder
//! laid out the same way): a variable at its start stands for the library, and a VRML model is
//! taken as the STEP file beside it, which SolidCraft imports exactly (Insert STEP; VRML is a mesh
//! format it can't read). Imports are reused from SolidCraft's import cache, so sending the board
//! again reads each file once.
//!
//! The library setting is kept in `crafts/electronics/models.json` in SolidCraft's settings
//! folder.

use cad_geom::det::DetMath as _;
use std::path::{Path, PathBuf};

use crate::SolveApp;

/// The settings file, in the Electronics settings folder.
const FILE: &str = "models.json";

/// The 3D model library folder, as set; `None` when it isn't.
pub(crate) fn library(app: &mut SolveApp) -> Option<String> {
    let state = &mut app.craft_workspaces.pcb_models;
    if state.loaded.is_none() {
        let read = crate::craft_settings::dir(crate::craft_workspaces::Craft::Electronics)
            .and_then(|dir| std::fs::read_to_string(dir.join(FILE)).ok())
            .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
            .and_then(|v| v.get("library").and_then(|l| l.as_str()).map(str::to_owned))
            .filter(|l| !l.trim().is_empty());
        state.loaded = Some(read);
    }
    state.loaded.clone().flatten()
}

/// Set the 3D model library folder (empty: none), kept in the settings folder.
pub(crate) fn set_library(app: &mut SolveApp, folder: &str) {
    let folder = folder.trim().to_owned();
    if let Some(dir) = crate::craft_settings::dir(crate::craft_workspaces::Craft::Electronics) {
        let text = serde_json::json!({"library": folder}).to_string();
        if let Err(e) = std::fs::write(dir.join(FILE), text) {
            log::warn!("{}: {e}", dir.join(FILE).display());
        }
    }
    app.craft_workspaces.pcb_models.loaded = Some(Some(folder).filter(|f| !f.is_empty()));
}

/// What the window remembers of the library setting.
#[derive(Default)]
pub(crate) struct State {
    loaded: Option<Option<String>>,
    /// The folder being typed in Settings.
    pub(crate) draft: Option<String>,
}

/// The STEP file for a model `path` as a footprint names it, or why there is none.
pub(crate) fn resolve(library: Option<&str>, path: &str) -> Result<PathBuf, String> {
    let trimmed = path.trim();
    // `${KICAD9_3DMODEL_DIR}/…`, `$(KISYS3DMOD)/…`: the library stands for the variable.
    let relative = ["${", "$("].iter().find_map(|open| {
        let rest = trimmed.strip_prefix(open)?;
        let close = rest.find(['}', ')'])?;
        Some(rest[close + 1..].trim_start_matches(['/', '\\']).to_owned())
    });
    let base = match relative {
        Some(rel) => Path::new(library.ok_or_else(|| tr!("ui.pcb_models.no_library").to_owned())?).join(rel),
        None if Path::new(trimmed).is_absolute() => PathBuf::from(trimmed),
        None => Path::new(library.ok_or_else(|| tr!("ui.pcb_models.no_library").to_owned())?).join(trimmed),
    };
    let ext = base.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
    let tries: Vec<PathBuf> = if matches!(ext.as_str(), "step" | "stp") {
        vec![base.clone()]
    } else {
        ["step", "stp", "STEP", "STP"].iter().map(|e| base.with_extension(e)).collect()
    };
    tries.into_iter().find(|p| p.is_file()).ok_or_else(|| {
        let name = base.with_extension("step");
        tr!("ui.pcb_models.not_found", file = &name.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default())
    })
}

/// A 4×4 matrix, rows.
pub(crate) type M4 = [[f64; 4]; 4];

pub(crate) const I4: M4 = [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];

pub(crate) fn mul(a: &M4, b: &M4) -> M4 {
    let mut out = [[0.0; 4]; 4];
    for (i, row) in out.iter_mut().enumerate() {
        for (j, v) in row.iter_mut().enumerate() {
            *v = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    out
}

pub(crate) fn translate(t: [f64; 3]) -> M4 {
    let mut m = I4;
    (m[0][3], m[1][3], m[2][3]) = (t[0], t[1], t[2]);
    m
}

/// A turn of `deg` degrees counterclockwise about axis 0 (X), 1 (Y) or 2 (Z); quarter turns exact.
pub(crate) fn turn(axis: usize, deg: f64) -> M4 {
    let r = deg.rem_euclid(360.0);
    let (s, c) = if (r % 90.0).abs() < 1e-9 {
        [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)][(r / 90.0).round() as usize % 4]
    } else {
        r.to_radians().det_sin_cos()
    };
    let (a, b) = match axis {
        0 => (1, 2),
        1 => (2, 0),
        _ => (0, 1),
    };
    let mut m = I4;
    (m[a][a], m[a][b], m[b][a], m[b][b]) = (c, -s, s, c);
    m
}

/// Where a part's model sits in the design: `frame` (the board's bottom face: origin, x, y, the
/// normal being x × y), a board `thickness` thick; the footprint at `position` (mm), turned
/// `rotation` degrees, on the bottom when `bottom`; the model placed in the footprint as KiCad
/// places it (offset, then rotations about Z, Y and X by the negated angles, as KiCad's viewer
/// does). Refused for a scaled model (Insert STEP places a model rigidly).
#[allow(clippy::too_many_arguments)]
pub(crate) fn pose(
    frame: ([f64; 3], [f64; 3], [f64; 3]),
    thickness: f64,
    position: [f64; 2],
    rotation: f64,
    bottom: bool,
    offset: [f64; 3],
    rotation_deg: [f64; 3],
    scale: [f64; 3],
) -> Result<[f64; 12], String> {
    if scale.iter().any(|s| (s - 1.0).abs() > 1e-6) {
        return Err(tr!("ui.pcb_models.scaled").to_owned());
    }
    let (o, x, y) = frame;
    let n = [x[1] * y[2] - x[2] * y[1], x[2] * y[0] - x[0] * y[2], x[0] * y[1] - x[1] * y[0]];
    let f: M4 = [[x[0], y[0], n[0], o[0]], [x[1], y[1], n[1], o[1]], [x[2], y[2], n[2], o[2]], [0.0, 0.0, 0.0, 1.0]];
    // KiCad: T(offset) · Rz(−rz) · Ry(−ry) · Rx(−rx).
    let a = mul(&mul(&mul(&translate(offset), &turn(2, -rotation_deg[2])), &turn(1, -rotation_deg[1])), &turn(0, -rotation_deg[0]));
    // The bottom side: turned over about Y onto the board's underside, never mirrored.
    let side = if bottom { mul(&translate([0.0, 0.0, -thickness]), &turn(1, 180.0)) } else { I4 };
    // The board's top face is at `thickness` above its bottom, which lies on the frame.
    let placed = mul(&mul(&translate([position[0], position[1], thickness]), &turn(2, rotation)), &mul(&side, &a));
    let m = mul(&f, &placed);
    let r = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
    Ok([m[0][0], m[0][1], m[0][2], m[0][3], m[1][0], m[1][1], m[1][2], m[1][3], m[2][0], m[2][1], m[2][2], m[2][3]].map(r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kicad_path_is_found_in_the_library_as_its_step_file() {
        let dir = std::env::temp_dir().join(format!("pcb_models_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Resistor_SMD.3dshapes")).unwrap();
        std::fs::write(dir.join("Resistor_SMD.3dshapes/R_0805_2012Metric.step"), "ISO-10303-21;").unwrap();
        let lib = dir.to_string_lossy().into_owned();
        let found = resolve(Some(&lib), "${KICAD9_3DMODEL_DIR}/Resistor_SMD.3dshapes/R_0805_2012Metric.wrl").unwrap();
        assert_eq!(found, dir.join("Resistor_SMD.3dshapes/R_0805_2012Metric.step"));
        assert!(resolve(Some(&lib), "${KISYS3DMOD}/Resistor_SMD.3dshapes/R_1206_3216Metric.wrl").is_err());
        assert!(resolve(None, "${KICAD9_3DMODEL_DIR}/x.wrl").is_err());
        std::fs::remove_dir_all(dir).ok();
    }

    #[test]
    fn a_part_sits_on_the_top_face_turned_with_its_footprint_and_a_bottom_part_under_it() {
        let level = ([0.0, 0.0, 8.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        // A footprint at (10, 5) turned a quarter: the model's +X runs along the design's +Y.
        let m = pose(level, 1.6, [10.0, 5.0], 90.0, false, [0.0; 3], [0.0; 3], [1.0; 3]).unwrap();
        assert_eq!(m, [0.0, -1.0, 0.0, 10.0, 1.0, 0.0, 0.0, 5.0, 0.0, 0.0, 1.0, 9.6]);
        // Underneath: turned over, its top on the board's underside.
        let m = pose(level, 1.6, [10.0, 5.0], 0.0, true, [0.0; 3], [0.0; 3], [1.0; 3]).unwrap();
        assert_eq!(m, [-1.0, 0.0, 0.0, 10.0, 0.0, 1.0, 0.0, 5.0, 0.0, 0.0, -1.0, 8.0]);
        // A header turned by its KiCad rotation (−90 about Z) and moved by its offset.
        let m = pose(level, 1.6, [0.0, 0.0], 0.0, false, [-1.27, 0.0, 0.0], [0.0, 0.0, -90.0], [1.0; 3]).unwrap();
        assert_eq!(m, [0.0, -1.0, 0.0, -1.27, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 9.6]);
        assert!(pose(level, 1.6, [0.0; 2], 0.0, false, [0.0; 3], [0.0; 3], [0.3937; 3]).is_err());
    }
}
