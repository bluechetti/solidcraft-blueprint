//! PCBcraft drawn inside another app's window (SolidCraft: BluePrint Edition), below that app's
//! own bar: without an app bar of its own ([`PcbApp::set_embedded`]). What only the bar offered
//! (Home, the File menu, Save, Undo and Redo, Preferences and Help) the host shows in its own
//! menus and bar, from [`PcbApp::host_file_rows`] and [`PcbApp::host_can`], and runs with
//! [`PcbApp::run_host_action`]. Off for the PCBcraft app, which draws its bar as before.

use serde_json::Value;

use crate::{Dialog, Help, PcbApp, command, preferences};

/// A row of PCBcraft's File menu for a host to show in its own: an action by its id, a
/// separator (id `-`) or a submenu (`children`). The shortcut is in `Ctrl+Shift+S` form, as the
/// host names keys; the icon is a name in SolidCraft's icon set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostMenuRow {
    pub id: std::borrow::Cow<'static, str>,
    pub label: String,
    pub shortcut: &'static str,
    pub icon: &'static str,
    pub enabled: bool,
    pub children: Vec<HostMenuRow>,
}

/// Where the host's choice for the library editor waits for its frame (an egui temp, by this
/// id): the editor's own bar is the host's when embedded.
pub(crate) const HOST_LIBRARY_ACTION: &str = "pcbcraft_host_library_action";

impl HostMenuRow {
    pub(crate) fn action(id: &'static str, label: impl Into<String>, shortcut: &'static str, icon: &'static str, enabled: bool) -> Self {
        HostMenuRow { id: id.into(), label: label.into(), shortcut, icon, enabled, children: Vec::new() }
    }

    pub(crate) fn separator() -> Self {
        Self::action("-", "", "", "", false)
    }
}

/// One of PCBcraft's workspaces for a host's workspace switcher: its key, title, one line and
/// whether it is the one shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostWorkspace {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub current: bool,
    /// It can't be entered yet (planned).
    pub planned: bool,
}

/// The board as a host builds it as a body (SolidCraft's Electronics link): its outline loops
/// (the outer one first) and its parts' boxes, in mm in the board's own frame (x right, y up, as
/// the outline was handed over: board Y is turned over), and its thickness.
#[derive(Clone, Debug, PartialEq)]
pub struct HostBoard {
    pub thickness_mm: f64,
    pub outline: Vec<Vec<[f64; 2]>>,
    pub parts: Vec<HostPart>,
}

/// A round hole through the board, its centre and diameter in mm (the host's frame): a circular
/// Board Outline cutout (`id` its drawing's id) or a mounting-hole footprint's non-plated hole
/// (`id` "footprint:<footprint id>", `reference` its reference).
#[derive(Clone, Debug, PartialEq)]
pub struct HostMount {
    pub id: String,
    pub reference: Option<String>,
    pub center: [f64; 2],
    pub diameter: f64,
}

/// A part's 3D model as its footprint names it: the path as written (a KiCad-style
/// `${KICAD9_3DMODEL_DIR}/…` path, a library-relative or an absolute one), and where the model
/// sits in the footprint as KiCad places it: offset in mm (z up), rotation in degrees about X, Y
/// and Z, and scale.
#[derive(Clone, Debug, PartialEq)]
pub struct HostModel {
    pub path: String,
    pub offset_mm: [f64; 3],
    pub rotation_deg: [f64; 3],
    pub scale: [f64; 3],
}

/// The KiCad 3D package (kicad-packages3D) that fits a basic-components footprint, with the turn
/// and offset that put its pins on the footprint's lands (the basic footprints are centred; a
/// KiCad pin header has pin 1 at its origin and runs along −Y).
pub fn basic_model(definition: &str) -> Option<HostModel> {
    let (path, offset, turn) = match definition {
        "resistor-0402" => ("Resistor_SMD.3dshapes/R_0402_1005Metric", [0.0, 0.0], 0.0),
        "resistor-0603" => ("Resistor_SMD.3dshapes/R_0603_1608Metric", [0.0, 0.0], 0.0),
        "resistor-0805" => ("Resistor_SMD.3dshapes/R_0805_2012Metric", [0.0, 0.0], 0.0),
        "resistor-1206" => ("Resistor_SMD.3dshapes/R_1206_3216Metric", [0.0, 0.0], 0.0),
        "capacitor-0402" => ("Capacitor_SMD.3dshapes/C_0402_1005Metric", [0.0, 0.0], 0.0),
        "capacitor-0603" => ("Capacitor_SMD.3dshapes/C_0603_1608Metric", [0.0, 0.0], 0.0),
        "led-0402" => ("LED_SMD.3dshapes/LED_0402_1005Metric", [0.0, 0.0], 0.0),
        "sod123" => ("Diode_SMD.3dshapes/D_SOD-123", [0.0, 0.0], 0.0),
        "soic8" => ("Package_SO.3dshapes/SOIC-8_3.9x4.9mm_P1.27mm", [0.0, 0.0], 0.0),
        // Pins along X, pin 1 at −1.27: the header's −Y run turned a quarter turn.
        "header-1x02-254" => ("Connector_PinHeader_2.54mm.3dshapes/PinHeader_1x02_P2.54mm_Vertical", [-1.27, 0.0], -90.0),
        // Pins along Y, pin 1 at the top (board Y down): the header's own run, moved up.
        "header-1x03-254" => ("Connector_PinHeader_2.54mm.3dshapes/PinHeader_1x03_P2.54mm_Vertical", [0.0, 2.54], 0.0),
        "header-1x04-254" => ("Connector_PinHeader_2.54mm.3dshapes/PinHeader_1x04_P2.54mm_Vertical", [0.0, 3.81], 0.0),
        "header-1x06-254" => ("Connector_PinHeader_2.54mm.3dshapes/PinHeader_1x06_P2.54mm_Vertical", [0.0, 6.35], 0.0),
        "header-1x08-254" => ("Connector_PinHeader_2.54mm.3dshapes/PinHeader_1x08_P2.54mm_Vertical", [0.0, 8.89], 0.0),
        _ => return None,
    };
    Some(HostModel {
        path: format!("${{KICAD9_3DMODEL_DIR}}/{path}.wrl"),
        offset_mm: [offset[0], offset[1], 0.0],
        rotation_deg: [0.0, 0.0, turn],
        scale: [1.0, 1.0, 1.0],
    })
}

/// `points` as a circle (centre, diameter) when they lie on one, within 2% of its radius.
fn as_circle(points: &[[f64; 2]]) -> Option<([f64; 2], f64)> {
    if points.len() < 8 {
        return None;
    }
    let n = points.len() as f64;
    let c = [points.iter().map(|p| p[0]).sum::<f64>() / n, points.iter().map(|p| p[1]).sum::<f64>() / n];
    let radii: Vec<f64> = points.iter().map(|p| (p[0] - c[0]).hypot(p[1] - c[1])).collect();
    let r = radii.iter().sum::<f64>() / n;
    (r > 1e-3 && radii.iter().all(|q| (q - r).abs() <= 0.02 * r + 1e-3)).then_some((c, 2.0 * r))
}

/// A closed polygon of 48 points on a circle, in board nanometres (board Y down).
fn circle_points(center: [f64; 2], diameter: f64) -> Vec<Value> {
    (0..48)
        .map(|i| {
            let a = std::f64::consts::TAU * f64::from(i) / 48.0;
            let (x, y) = (center[0] + diameter / 2.0 * a.cos(), center[1] + diameter / 2.0 * a.sin());
            serde_json::json!({"x_nm": (x * NM).round() as i64, "y_nm": (-y * NM).round() as i64})
        })
        .collect()
}

/// One placed part as a box: its reference, the box's corners on the board, its height above
/// the board's face and whether it sits on the bottom.
#[derive(Clone, Debug, PartialEq)]
pub struct HostPart {
    pub reference: String,
    pub definition: String,
    pub min: [f64; 2],
    pub max: [f64; 2],
    pub height_mm: f64,
    pub bottom: bool,
    /// The footprint's origin on the board, mm (the host's frame), and its turn, degrees
    /// counterclockwise seen from the top.
    pub position: [f64; 2],
    pub rotation_deg: f64,
    /// Its 3D model: the footprint's own, else the KiCad package a basic footprint fits.
    pub model: Option<HostModel>,
}

/// A part's height above the board by its footprint, mm: PCBcraft's footprints carry no 3D
/// height, so each package family has a typical one (a header's plastic and pins, a chip's
/// body); anything unknown stands 1 mm.
pub fn typical_height_mm(definition: &str) -> f64 {
    let d = definition.to_ascii_lowercase();
    let table: [(&str, f64); 12] = [
        ("header", 8.5),
        ("soic", 1.75),
        ("sot563", 0.6),
        ("sot323", 1.0),
        ("sot23", 1.1),
        ("sod123", 1.35),
        ("1206", 0.65),
        ("0805", 0.6),
        ("0603", 0.45),
        ("0402", 0.35),
        ("led", 0.6),
        ("bga", 1.2),
    ];
    table.iter().find(|(key, _)| d.contains(key)).map_or(1.0, |(_, h)| *h)
}

const NM: f64 = 1_000_000.0;

impl PcbApp {
    /// Make the board's outline `loops` (mm, the outer loop first, in the host's frame: x right,
    /// y up): a new board project when none is open, then every Board Outline drawing replaced
    /// by one closed drawing per loop, as one edit each. The board is shown, fitted.
    pub fn host_board_outline(&mut self, ctx: &egui::Context, loops: &[Vec<[f64; 2]>], replace: Option<&[String]>) -> Result<Vec<String>, String> {
        if loops.is_empty() || loops.iter().any(|l| l.len() < 3) {
            return Err("the outline needs a closed loop of at least three points".into());
        }
        let has_board = self.session.project().is_some_and(|p| p.board_target().is_some());
        if self.home || !has_board {
            self.start_new_project_in(crate::editor_view::Workspace::Board);
            if let Some(why) = self.message.take() {
                return Err(why);
            }
        }
        let (target, outline_layer, old) = {
            let project = self.session.project().ok_or("no project is open")?;
            let target = project.board_target().ok_or("the project has no board")?;
            let view = project.board_view(target).ok_or("the board is unavailable")?;
            let layers = view.layers();
            let outline: Vec<_> = layers.iter().filter(|l| l.purpose == pcbcraft_engine::board::setup::LayerPurpose::Outline).map(|l| l.id).collect();
            let layer = *outline.first().ok_or("the board has no outline layer")?;
            // The drawings the last outline made (all of them, the first time): holes drawn on
            // the board since, its mounts, stay.
            let old: Vec<_> = view
                .drawings()
                .into_iter()
                .filter(|d| outline.contains(&d.layer) && replace.is_none_or(|r| r.contains(&d.id.to_string())))
                .map(|d| d.id)
                .collect();
            (target, layer, old)
        };
        for id in old {
            self.host_apply(pcbcraft_engine::DELETE_DRAWING, serde_json::json!({"board": target.board, "drawing": id}))?;
        }
        let before = self.outline_ids();
        for each in loops {
            let points: Vec<Value> =
                each.iter().map(|[x, y]| serde_json::json!({"x_nm": (x * NM).round() as i64, "y_nm": (-y * NM).round() as i64})).collect();
            self.host_apply(
                pcbcraft_engine::ADD_DRAWING,
                serde_json::json!({"board": target.board, "layer": outline_layer, "points": points, "closed": true}),
            )?;
        }
        let made: Vec<String> = self.outline_ids().into_iter().filter(|id| !before.contains(id)).collect();
        if !matches!(self.views.active.target(), Some(crate::editor_view::DocumentTarget::Board(_))) {
            self.views.active.open_document(crate::editor_view::DocumentTarget::Board(target), &self.session);
        }
        self.views.active.camera.request_fit();
        self.repaint_editors(ctx);
        ctx.request_repaint();
        Ok(made)
    }

    /// The Board Outline drawings: id, closed, and points in mm (the host's frame).
    fn outline_drawings(&self) -> Vec<(String, bool, Vec<[f64; 2]>)> {
        let Some(project) = self.session.project() else { return Vec::new() };
        let Some(view) = project.board_target().and_then(|t| project.board_view(t)) else { return Vec::new() };
        let layers = view.layers();
        view.drawings()
            .into_iter()
            .filter(|d| layers.iter().any(|l| l.id == d.layer && l.purpose == pcbcraft_engine::board::setup::LayerPurpose::Outline))
            .map(|d| (d.id.to_string(), d.closed, d.points.iter().map(|p| [p.x_nm as f64 / NM, -(p.y_nm as f64) / NM]).collect()))
            .collect()
    }

    fn outline_ids(&self) -> Vec<String> {
        self.outline_drawings().into_iter().map(|(id, _, _)| id).collect()
    }

    /// Whether PCBcraft draws its light or dark look now (embedded, the host's).
    pub fn host_look_dark(&self) -> bool {
        pcbcraft_chrome::theme::is_dark()
    }

    /// What PCBCraft's status bar says, for the host's status bar: each item's text and whether it
    /// is an error, then the pointer's grid coordinates ([`crate::host_status`]).
    pub fn host_status(&self) -> (Vec<(String, bool)>, Option<&str>) {
        (self.host_notes.texts(), self.host_notes.pointer())
    }

    /// Whether the host's status bar is on and shows [`Self::host_status`]; otherwise PCBCraft
    /// paints it along the canvas's bottom edge. Call before each frame.
    pub fn set_host_status_bar(&mut self, shown: bool) {
        self.host_notes.on_host_bar = shown;
    }

    /// Follow the host design's length unit: mils for a design in inches (`inch`), else
    /// millimetres. Applied when the design's unit changes (and on the first call), so a unit
    /// chosen in PCBCraft's own Preferences stays until the design's changes. Call before each
    /// frame.
    pub fn set_host_units(&mut self, inch: bool) {
        if self.host_units_seen == Some(inch) {
            return;
        }
        self.host_units_seen = Some(inch);
        self.preferences.units = if inch { pcbcraft_chrome::units::Unit::Mil } else { pcbcraft_chrome::units::Unit::Mm };
    }

    /// The project's revision: it moves with every edit.
    pub fn host_revision(&self) -> u64 {
        self.session.revision()
    }

    /// The board's round holes ([`HostMount`]) but those in `skip` (the outline's own loops):
    /// every circular closed outline drawing that isn't the board's edge.
    pub fn host_board_mounts(&self, skip: &[String]) -> Vec<HostMount> {
        let drawings = self.outline_drawings();
        let area = |p: &[[f64; 2]]| (0..p.len()).map(|i| p[i][0] * p[(i + 1) % p.len()][1] - p[(i + 1) % p.len()][0] * p[i][1]).sum::<f64>().abs() / 2.0;
        let edge = drawings.iter().filter(|(_, closed, _)| *closed).max_by(|a, b| area(&a.2).total_cmp(&area(&b.2))).map(|(id, _, _)| id.clone());
        let mut mounts: Vec<HostMount> = drawings
            .into_iter()
            .filter(|(id, closed, _)| *closed && Some(id) != edge.as_ref() && !skip.contains(id))
            .filter_map(|(id, _, points)| as_circle(&points).map(|(center, diameter)| HostMount { id, reference: None, center, diameter }))
            .collect();
        // Mounting-hole footprints: one non-plated hole each, and no pads with copper.
        if let Some(view) = self.session.project().and_then(|p| p.board_target().and_then(|t| p.board_view(t))) {
            for footprint in view.footprints() {
                if let [hole] = footprint.non_plated_holes.as_slice()
                    && footprint.pads.iter().all(|pad| pad.copper.is_none())
                {
                    mounts.push(HostMount {
                        id: format!("footprint:{}", footprint.id),
                        reference: Some(footprint.reference.to_string()),
                        center: [hole.center.x_nm as f64 / NM, -(hole.center.y_nm as f64) / NM],
                        diameter: hole.diameter_nm as f64 / NM,
                    });
                }
            }
        }
        mounts
    }

    /// Put mount `id` (a round outline cutout) at `center` with `diameter`, mm.
    pub fn host_set_mount(&mut self, id: &str, center: [f64; 2], diameter: f64) -> Result<(), String> {
        let board = self.session.project().and_then(|p| p.board_target()).ok_or("the project has no board")?.board;
        if let Some(footprint) = id.strip_prefix("footprint:") {
            // A mounting-hole footprint moves by as much as its hole is to move.
            let hole = self.host_board_mounts(&[]).into_iter().find(|m| m.id == id).ok_or("the mounting hole's footprint is gone")?;
            let view_at = {
                let project = self.session.project().ok_or("no project is open")?;
                let view = project.board_target().and_then(|t| project.board_view(t)).ok_or("the board is unavailable")?;
                let f = view.footprints().into_iter().find(|f| f.id == footprint).ok_or("the mounting hole's footprint is gone")?;
                (f.position.x_nm, f.position.y_nm, f.rotation)
            };
            let (dx, dy) = (center[0] - hole.center[0], center[1] - hole.center[1]);
            return self.host_apply(
                pcbcraft_engine::SET_FOOTPRINT_TRANSFORM,
                serde_json::json!({"board": board, "footprint": footprint, "x_nm": view_at.0 + (dx * NM).round() as i64, "y_nm": view_at.1 - (dy * NM).round() as i64, "rotation": view_at.2}),
            );
        }
        self.host_apply(pcbcraft_engine::SET_DRAWING, serde_json::json!({"board": board, "drawing": id, "points": circle_points(center, diameter), "closed": true}))
    }

    /// Drill a round mounting hole through the board at `center`, `diameter` mm: a circular Board
    /// Outline cutout. Returns its id.
    pub fn host_add_mount(&mut self, center: [f64; 2], diameter: f64) -> Result<String, String> {
        let (board, layer) = {
            let project = self.session.project().ok_or("no project is open")?;
            let target = project.board_target().ok_or("the project has no board")?;
            let view = project.board_view(target).ok_or("the board is unavailable")?;
            let layer = view.layers().into_iter().find(|l| l.purpose == pcbcraft_engine::board::setup::LayerPurpose::Outline).ok_or("the board has no outline layer")?.id;
            (target.board, layer)
        };
        let before = self.outline_ids();
        self.host_apply(
            pcbcraft_engine::ADD_DRAWING,
            serde_json::json!({"board": board, "layer": layer, "points": circle_points(center, diameter), "closed": true}),
        )?;
        self.outline_ids().into_iter().find(|id| !before.contains(id)).ok_or_else(|| "the hole was not drawn".to_owned())
    }

    /// Run project command `id` with `params` (its `expected_revision` filled in) as a menu would;
    /// why it was refused otherwise.
    pub fn host_apply(&mut self, id: &str, mut params: Value) -> Result<(), String> {
        // A command that takes no revision (`project.rename`) is run as given.
        let revised = !matches!(id, "project.rename");
        if let Some(object) = params.as_object_mut().filter(|_| revised) {
            object.entry("expected_revision").or_insert(serde_json::json!(self.session.revision()));
        }
        self.run(id, &params);
        match self.message.take() {
            Some(why) => Err(format!("{id}: {why}")),
            None => Ok(()),
        }
    }

    /// Place a two-pin part on the board at `at` (mm, the host's frame): the starter library's
    /// resistor symbol on the schematic, given footprint `footprint` (revision `revision`) of
    /// the basic components, pin 1 to pad 1. For a host's scripts; returns its reference.
    pub fn host_place_part(&mut self, footprint: &str, revision: u64, at: [f64; 2]) -> Result<String, String> {
        let before = self.session.project().map_or(0, |p| p.symbols().len());
        self.host_apply(pcbcraft_engine::PLACE_RESISTOR, serde_json::json!({"x_nm": 0, "y_nm": (before as i64) * 10_000_000}))?;
        let component = {
            let project = self.session.project().ok_or("no project is open")?;
            project.symbols().get(before).ok_or("the part was not placed")?.component_id()
        };
        self.host_apply(
            "pcb.assign_footprint",
            serde_json::json!({"component": component, "library": "basic-components", "definition": footprint,
                "definition_revision": revision, "mapping": {"1": "1", "2": "2"}}),
        )?;
        self.host_apply(
            "pcb.place_assigned_footprint",
            serde_json::json!({"component": component, "x_nm": (at[0] * NM).round() as i64, "y_nm": (-at[1] * NM).round() as i64}),
        )?;
        let project = self.session.project().ok_or("no project is open")?;
        let target = project.board_target().ok_or("the project has no board")?;
        let view = project.board_view(target).ok_or("the board is unavailable")?;
        Ok(view.footprints().last().map(|f| f.reference.to_string()).unwrap_or(component))
    }

    /// The open board as a host builds it ([`HostBoard`]); why not when there is none.
    pub fn host_board(&self) -> Result<HostBoard, String> {
        use pcbcraft_engine::board::{definition::GraphicPurpose, setup::LayerPurpose};
        let project = self.session.project().ok_or("no board is open in Electronics")?;
        let target = project.board_target().ok_or("the Electronics project has no board")?;
        let view = project.board_view(target).ok_or("the board is unavailable")?;
        let layers = view.layers();
        let mm = |p: &pcbcraft_engine::schematic::Point| [p.x_nm as f64 / NM, -(p.y_nm as f64) / NM];
        let outline: Vec<Vec<[f64; 2]>> = view
            .drawings()
            .into_iter()
            .filter(|d| d.closed && d.points.len() >= 3 && layers.iter().any(|l| l.id == d.layer && l.purpose == LayerPurpose::Outline))
            .map(|d| d.points.iter().map(mm).collect())
            .collect();
        if outline.is_empty() {
            return Err("the board has no closed outline".into());
        }
        let thickness_mm = pcbcraft_board_solid::BoardSolid::build(view)
            .map_or(pcbcraft_board_solid::NOMINAL_THICKNESS_NM, |solid| solid.thickness.nm()) as f64
            / NM;
        let mut parts = Vec::new();
        for footprint in view.footprints() {
            // The body's outline drawn for fabrication, else its courtyard, else its lands.
            let pick = |purpose: GraphicPurpose| -> Vec<pcbcraft_engine::schematic::Point> {
                footprint.graphics.iter().filter(|g| g.purpose == purpose).flat_map(|g| g.points.iter().copied()).collect()
            };
            let mut points = pick(GraphicPurpose::Fabrication);
            if points.len() < 2 {
                points = pick(GraphicPurpose::Courtyard);
            }
            if points.len() < 2 {
                points = footprint.pads.iter().flat_map(|pad| pad.copper.map(|c| c.to_vec()).unwrap_or_else(|| vec![pad.center])).collect();
            }
            let Some(first) = points.first().map(mm) else { continue };
            let (min, max) = points.iter().map(mm).fold((first, first), |(lo, hi), p| ([lo[0].min(p[0]), lo[1].min(p[1])], [hi[0].max(p[0]), hi[1].max(p[1])]));
            if max[0] - min[0] < 1e-3 || max[1] - min[1] < 1e-3 {
                continue;
            }
            // The footprint's own model (the first shown one), else the package a basic one fits.
            let own = view.footprint_definition(&footprint.id).and_then(|definition| {
                let model = definition.imported_body_models.iter().find(|m| m.visible != Some(false))?;
                let path = match (&model.asset, &model.source_path) {
                    (Some(asset), _) => definition.assets.iter().find(|a| &a.id == asset).map(|a| a.path.clone()),
                    (None, Some(path)) => Some(path.clone()),
                    (None, None) => None,
                }?;
                let mdeg = |v: u32| { let d = f64::from(v) / 1000.0; if d > 180.0 { d - 360.0 } else { d } };
                Some(HostModel {
                    path,
                    offset_mm: model.offset.map_or([0.0; 3], |o| [o.x_nm as f64 / NM, o.y_nm as f64 / NM, o.z_nm as f64 / NM]),
                    rotation_deg: model.rotation_mdeg.map_or([0.0; 3], |r| [mdeg(r.x), mdeg(r.y), mdeg(r.z)]),
                    scale: model.scale_ppm.map_or([1.0; 3], |s| [f64::from(s.x) / 1e6, f64::from(s.y) / 1e6, f64::from(s.z) / 1e6]),
                })
            });
            parts.push(HostPart {
                reference: footprint.reference.to_string(),
                definition: footprint.definition.to_string(),
                min,
                max,
                height_mm: typical_height_mm(&footprint.definition),
                bottom: footprint.bottom,
                position: mm(&footprint.position),
                rotation_deg: f64::from(footprint.rotation),
                model: own.or_else(|| basic_model(&footprint.definition)),
            });
        }
        Ok(HostBoard { thickness_mm, outline, parts })
    }

    /// Draw without the app bar, for a host that shows its own bar above (see the module).
    pub fn set_embedded(&mut self, embedded: bool) {
        self.embedded = embedded;
    }

    /// PCBcraft's workspaces, for the host's switcher, which stands in for PCBcraft's own while
    /// embedded (its card is left empty: [`Self::host_switcher_rect`]).
    pub fn host_workspaces(&self) -> Vec<HostWorkspace> {
        self.workspace_entries()
            .into_iter()
            .map(|entry| HostWorkspace {
                id: entry.id,
                title: entry.title,
                description: entry.description,
                current: entry.current,
                planned: entry.tabs.is_none(),
            })
            .collect()
    }

    /// Enter workspace `id` ([`Self::host_workspaces`]) here, as PCBcraft's switcher would.
    pub fn enter_host_workspace(&mut self, ctx: &egui::Context, id: &str) {
        if let Some(index) = self.workspace_entries().iter().position(|entry| entry.id == id) {
            self.pick_workspace(ctx, pcbcraft_chrome::workspace::WorkspacePick { index, placement: pcbcraft_chrome::workspace::Placement::Here });
            ctx.request_repaint();
        }
    }

    /// Where the workspace card was left empty for the host's switcher in the last frame drawn
    /// embedded; `None` when no ribbon showed (the start page).
    pub fn host_switcher_rect(&self) -> Option<egui::Rect> {
        pcbcraft_chrome::workspace::host_switcher()
    }

    /// Whether the start page is shown, with no project open in the window.
    pub fn host_at_home(&self) -> bool {
        self.home
    }

    /// PCBCraft's settings, drawn in a host's Settings page.
    pub fn host_settings(&mut self, ui: &mut egui::Ui) {
        preferences::host_settings(ui, &mut self.preferences);
    }

    /// The settings as text, for the host to keep in its own settings folder.
    pub fn host_preferences_json(&self) -> String {
        serde_json::to_string_pretty(&self.preferences).unwrap_or_default()
    }

    /// Wear settings the host kept ([`Self::host_preferences_json`]); text that does not read
    /// leaves the settings as they are.
    pub fn set_host_preferences_json(&mut self, text: &str) {
        if let Ok(preferences) = serde_json::from_str(text) {
            self.preferences = preferences;
        }
    }

    /// The open project has changes neither its file nor the host's holds.
    pub fn host_unsaved(&self) -> bool {
        let kept = self.host_kept.as_ref().zip(self.session.snapshot()).is_some_and(|(kept, now)| std::sync::Arc::ptr_eq(kept, &now));
        !self.home && self.files.dirty(&self.session) && !kept
    }

    /// The open project as packed bytes, for the host to keep inside its own file; `None` with
    /// none open.
    pub fn host_project_bytes(&self) -> Option<Result<Vec<u8>, String>> {
        if self.home {
            return None;
        }
        self.session.snapshot().map(pcbcraft_engine::persistence::encode_packed)
    }

    /// The host kept the open project ([`Self::host_project_bytes`]): nothing is unsaved.
    pub fn host_mark_kept(&mut self) {
        self.host_kept = self.session.snapshot();
    }

    /// Open a project the host kept ([`Self::host_project_bytes`]), on its schematic.
    pub fn host_open_project_bytes(&mut self, bytes: &[u8]) -> Result<(), String> {
        let project = pcbcraft_engine::persistence::decode_packed(bytes)?.project;
        self.session.open_snapshot(project);
        self.host_kept = self.session.snapshot();
        if let Some(project) = self.session.project() {
            let target = crate::editor_view::DocumentTarget::Sheet(project.sheet_target());
            self.views.active.open_document(target, &self.session);
            self.views.active.camera.request_fit();
        }
        self.home = false;
        Ok(())
    }

    /// The open project's name, for the host's browser.
    pub fn host_document_name(&self) -> Option<String> {
        self.project_title().map(|(name, _)| name)
    }

    /// Whether the app bar is left to the host ([`Self::set_embedded`]).
    pub fn embedded(&self) -> bool {
        self.embedded
    }

    /// The File menu's rows, with Home, Preferences and Help, as the app bar offered them.
    pub fn host_file_rows(&self) -> Vec<HostMenuRow> {
        if self.library_editor_shown() {
            return self.host_library_rows();
        }
        let ready = !self.files.busy() && !self.project_action_pending();
        let can_save = ready && self.can_save_project();
        let title = |id: &str| command(id).map_or(id, |c| c.title).to_owned();
        let mut rows = vec![
            HostMenuRow::action("project.new", title("project.new"), "Ctrl+N", "new", ready && self.session.available("project.new")),
            HostMenuRow::action("open", "Open…", "Ctrl+O", "open", ready),
        ];
        #[cfg(not(target_arch = "wasm32"))]
        rows.push(HostMenuRow::action("import", "Import…", "", "import", ready));
        rows.extend([
            HostMenuRow::separator(),
            HostMenuRow::action("save", "Save", "Ctrl+S", "save", can_save),
            HostMenuRow::action("save_as", "Save As…", "Ctrl+Shift+S", "save", can_save),
        ]);
        #[cfg(not(target_arch = "wasm32"))]
        rows.push(HostMenuRow::action(
            "archive_folder",
            "Archive Project Folder…",
            "",
            "save",
            can_save && self.files.archive_source(&self.session).is_some(),
        ));
        rows.extend([
            HostMenuRow::separator(),
            HostMenuRow::action("close_project", "Close Project", "", "close", ready && self.can_close_document()),
            HostMenuRow::action("project.rename", format!("{}…", title("project.rename")), "", "rename", ready && self.session.available("project.rename")),
        ]);
        // The saved window arrangements, File > Layouts in PCBcraft's own menu.
        if !self.home {
            let active = self.arrangements.active();
            let mut layouts: Vec<HostMenuRow> = self
                .arrangements
                .tabs()
                .into_iter()
                .map(|(id, name)| HostMenuRow { id: format!("layout.{id}").into(), ..HostMenuRow::action("-", if id == active { format!("✓ {name}") } else { name }, "", "list", true) })
                .collect();
            layouts.push(HostMenuRow::separator());
            layouts.push(HostMenuRow::action("layout.new", "New Arrangement", "", "plus", true));
            rows.push(HostMenuRow { children: layouts, ..HostMenuRow::action("layouts", "Layouts", "", "list", true) });
        }
        rows.extend([
            HostMenuRow::separator(),
            HostMenuRow::action("preferences", "Electronics Settings…", "", "settings", true),
        ]);
        let mut help = vec![
            HostMenuRow::action("shortcuts", "Keyboard Shortcuts…", "", "list", true),
            HostMenuRow::action("report", "Report a Bug…", "", "bug_report", true),
        ];
        #[cfg(not(target_arch = "wasm32"))]
        {
            if self.assistant.toolbar_visible() {
                help.insert(0, HostMenuRow::action("assistant", "Assistant", "", "assistant", true));
            }
            help.push(HostMenuRow::action("connect", "Connect AI Assistants…", "", "settings", true));
        }
        help.push(HostMenuRow::action("about", "About Electronics", "", "help", true));
        rows.push(HostMenuRow { children: help, ..HostMenuRow::action("help", "Electronics Help", "", "help", true) });
        rows
    }

    /// A library item's editor is shown (its own frame, `library_frame`).
    pub(crate) fn library_editor_shown(&self) -> bool {
        self.views.active.definition.is_some() && !self.home
    }

    /// Whether the app bar's `save`, `undo` or `redo` would act now.
    pub fn host_can(&self, action: &str) -> bool {
        if self.library_editor_shown() {
            return matches!(self.dialog, Dialog::None) && self.host_library_can(action);
        }
        let ready = !self.files.busy() && !self.project_action_pending() && matches!(self.dialog, Dialog::None);
        match action {
            "save" => ready && self.can_save_project(),
            "undo" => ready && self.session.available("edit.undo"),
            "redo" => ready && self.session.available("edit.redo"),
            _ => false,
        }
    }

    /// The commands a person can start from the host's command search: id and title, those that
    /// run with no values and outside a worker (the rest open from PCBcraft's own forms).
    pub fn host_commands() -> Vec<(&'static str, &'static str)> {
        pcbcraft_engine::catalog()
            .iter()
            .filter(|c| !pcbcraft_engine::headless_only(c.id) && c.params.iter().all(|p| !p.required))
            .map(|c| (c.id, c.title))
            .collect()
    }

    /// Run command `id` ([`Self::host_commands`]) from the host's command search, as a menu row
    /// would. A command that can't run now says why in the status bar.
    pub fn run_host_command(&mut self, id: &str, ctx: &egui::Context) {
        if pcbcraft_engine::command(id).is_none() {
            return;
        }
        if pcbcraft_engine::replaces_project(id) {
            self.run_host_action(id, ctx);
            return;
        }
        self.run(id, &Value::Object(Default::default()));
        self.repaint_editors(ctx);
        ctx.request_repaint();
    }

    /// Run a row of [`Self::host_file_rows`] by its id, or the bar's `undo` or `redo`, as the app
    /// bar would. An unknown id does nothing.
    pub fn run_host_action(&mut self, id: &str, ctx: &egui::Context) {
        // The library editor's choices, and the title bar's Save, Undo and Redo over it, run in
        // its own frame (`library_frame`).
        if self.library_editor_shown() && (id.starts_with("library.") || matches!(id, "home" | "save" | "undo" | "redo")) {
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique(HOST_LIBRARY_ACTION), id.to_owned()));
            self.repaint_editors(ctx);
            ctx.request_repaint();
            return;
        }
        match id {
            "home" => self.show_home(),
            "project.new" => self.new_project(ctx),
            // The host's own start page offers a board as well as a schematic.
            "new_board" => self.unless_unsaved(crate::unsaved::Then::NewBoard, ctx),
            "open" => self.open_project_file(ctx),
            #[cfg(not(target_arch = "wasm32"))]
            "import" => self.request_kicad_import(ctx),
            "save" => self.primary_save(ctx),
            "save_as" => self.dialog = Dialog::SaveEncoding,
            #[cfg(not(target_arch = "wasm32"))]
            "archive_folder" => self.dialog = Dialog::ArchiveFolder { trash_source: false },
            "close_project" => self.message = self.request_close_document(ctx).err(),
            "project.rename" => self.ask_name("project.rename"),
            "preferences" => self.open_preferences(),
            "shortcuts" => self.dialog = Dialog::Preferences(preferences::PreferencesWindow::at_shortcuts(self.preferences.clone())),
            "report" => self.help_action(Help::Report),
            "about" => self.help_action(Help::About),
            #[cfg(not(target_arch = "wasm32"))]
            "connect" => self.help_action(Help::Connect),
            #[cfg(not(target_arch = "wasm32"))]
            "assistant" => self.toggle_assistant(ctx),
            "layout.new" => self.arrangement_intent(ctx, pcbcraft_chrome::arrangements::Intent::New),
            other if other.starts_with("layout.") => {
                let Some(layout) = other.strip_prefix("layout.").and_then(|n| n.parse::<u64>().ok()) else { return };
                self.arrangement_intent(ctx, pcbcraft_chrome::arrangements::Intent::Select(layout));
            }
            "undo" | "redo" => {
                self.run(&format!("edit.{id}"), &Value::Null);
                self.repaint_editors(ctx);
            }
            _ => return,
        }
        ctx.request_repaint();
    }
}
