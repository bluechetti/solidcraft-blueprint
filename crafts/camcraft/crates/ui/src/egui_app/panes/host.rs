//! CamCraft's commands as plain data for a host app that draws the chrome itself (SolidCraft:
//! BluePrint Edition): the ribbon's machine-mode tabs and groups, the File menu's rows and every
//! command for the host's command search, by the command table's stable ids. Picking one runs
//! the same `run_direct` the menu bar and the keys run, so the host adds no command logic.
//! Our own code over the command table (`table.rs`).

use camcraft_app::operation::{KindInfo, Section};

use crate::state::State;

use super::cmd::{Cmd, text_of, tip_of};
use super::gates::enabled;
use super::run::run_direct;
use super::table::{self, Menu, TABLE};

/// One command as the host shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostCommand {
    /// The command table's stable id (`file.save`, `operation.create.Face`).
    pub id: String,
    pub label: String,
    /// Its label on the host's ribbon: short enough to show whole (`Import` for `Import model…`).
    pub short: String,
    /// Its hover text, the reason when it can't run now.
    pub tip: String,
    /// A name in SolidCraft's icon set.
    pub icon: &'static str,
    /// The shortcut in `Ctrl+S` form, empty for none.
    pub shortcut: String,
    pub enabled: bool,
}

/// One machine-mode tab (Milling, Turning…).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostTab {
    /// `mode.<caption>`, what [`run`] takes to switch to it.
    pub id: String,
    pub label: String,
    pub active: bool,
}

/// One ribbon group: its caption and its commands, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HostGroup {
    pub title: String,
    pub commands: Vec<HostCommand>,
}

/// The ribbon: the workflow tabs of the machine mode, the groups of the tab shown, and the
/// machine modes (the host offers them in a list, as CamCraft's mode button does).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HostRibbon {
    /// The workflow tabs (Setup, 2D, 3D, Drill…, Simulate, Post): `tab.<id>`.
    pub tabs: Vec<HostTab>,
    pub groups: Vec<HostGroup>,
    /// The machine modes (Milling, Turning…): `mode.<caption>`.
    pub modes: Vec<HostTab>,
}

/// A stable id for any command, the registry's included.
pub(in crate::egui_app) fn id_of(c: Cmd) -> String {
    match c {
        Cmd::Create(i) => match KindInfo::ALL.get(i) {
            Some(k) => format!("operation.create.{}", k.label),
            None => format!("operation.create.{i}"),
        },
        Cmd::More(s) => format!("operation.section.{}", s.label()),
        other => table::row_of(other).map_or_else(|| format!("{other:?}"), |r| r.id.to_owned()),
    }
}

/// The command an id names ([`id_of`]); `None` for an unknown id.
fn cmd_of(id: &str) -> Option<Cmd> {
    if let Some(label) = id.strip_prefix("operation.create.") {
        return KindInfo::ALL.iter().position(|k| k.label == label).map(Cmd::Create);
    }
    TABLE.iter().find(|r| r.id == id).map(|r| r.cmd)
}

/// A name in SolidCraft's icon set for a command.
fn icon_of(c: Cmd) -> &'static str {
    match c {
        Cmd::New => "new",
        Cmd::Model => "insert_mesh",
        Cmd::Project => "open",
        Cmd::Save | Cmd::SaveAs => "save",
        Cmd::Post => "send",
        Cmd::Setups => "params",
        Cmd::Stock => "box",
        Cmd::Origin => "origin",
        Cmd::Tools => "library",
        Cmd::Undo => "undo",
        Cmd::Redo => "redo",
        Cmd::Run => "compute",
        // CamCraft's Regenerate stale and Regenerate all, added upstream after CAM1.
        Cmd::RegenerateStale | Cmd::RegenerateAll => "refresh",
        Cmd::Delete => "delete",
        Cmd::Frame => "fit",
        Cmd::Paths => "path_flange",
        Cmd::Simulate => "play",
        Cmd::Deviate => "compare",
        Cmd::View => "panel_dock_left",
        Cmd::Theme => "appearance",
        Cmd::Copy => "copy",
        Cmd::Paste => "paste",
        Cmd::Quit => "close",
        Cmd::Projection => "perspective",
        Cmd::Settings => "settings",
        Cmd::ApplyCutRecipe => "library",
        Cmd::Nav(_) => "fit",
        Cmd::More(s) => section_icon(s),
        Cmd::Create(i) => KindInfo::ALL.get(i).map_or("cam", |k| kind_icon(k.label).unwrap_or_else(|| section_icon(k.section))),
    }
}

/// The icon of an operation kind whose name has an obvious match in SolidCraft's set; `None`
/// leaves it to its section's.
fn kind_icon(label: &str) -> Option<&'static str> {
    let l = label.to_ascii_lowercase();
    let has = |w: &str| l.contains(w);
    Some(if has("chamfer") || has("deburr") {
        "chamfer"
    } else if has("thread") {
        "thread"
    } else if has("drill") || has("bore") || has("boring") || has("punch") {
        "hole"
    } else if has("slot") {
        "slot"
    } else if has("pocket") {
        "cut"
    } else if has("engrave") || has("v-carve") {
        "text"
    } else if has("trace") {
        "trace"
    } else if has("face") || has("facing") {
        "presspull"
    } else if has("offset") {
        "offset"
    } else if has("contour") || has("profile") {
        "offset_face"
    } else if has("probe") {
        "measure"
    } else if has("parting") {
        "split_body"
    } else if has("groove") {
        "rib"
    } else if has("flow") || has("swarf") || has("parallel") {
        "surface"
    } else if has("adaptive") || has("rough") {
        "spin"
    } else {
        return None;
    })
}

fn section_icon(s: Section) -> &'static str {
    match s {
        Section::Mill2D | Section::MultiAxis => "cam",
        Section::Mill3D => "surface",
        Section::Drilling => "hole",
        Section::Probing => "measure",
        Section::Turning => "revolve",
        Section::Plasma | Section::Waterjet | Section::Laser => "cut",
        Section::WireEdm | Section::Sinker => "trim",
    }
}

/// The ribbon label of `c` on the host's ribbon: the commands whose labels the ribbon cut short
/// take a shorter word; the full label stays the command's name and tooltip.
fn short_of(c: Cmd) -> String {
    match c {
        Cmd::Model => "Import".to_owned(),
        Cmd::Project => "Open".to_owned(),
        Cmd::Run => "Run".to_owned(),
        Cmd::Simulate => "Preview".to_owned(),
        _ => text_of(c),
    }
}

fn command(c: Cmd, state: &State) -> HostCommand {
    let tip = tip_of(c, state);
    HostCommand {
        id: id_of(c),
        label: table::row_of(c).and_then(|r| r.menu_label).map_or_else(|| text_of(c), str::to_owned),
        short: short_of(c),
        tip: tip.split('\t').next().unwrap_or_default().to_owned(),
        icon: icon_of(c),
        shortcut: table::row_of(c).and_then(|r| r.key).map(|k| if k.command == Some(true) { format!("Ctrl+{}", k.text) } else { k.text.to_owned() }).unwrap_or_default(),
        enabled: enabled(c, state),
    }
}

/// The ribbon as the host draws it: the workflow tabs of the machine mode, each group of the
/// tab shown with every command it would show in a window wide enough (the host's ribbon folds
/// them), and the machine modes. The View and Theme doors are CamCraft's window's own look and
/// panels: the host's are the window's, so they are left out, as are Undo, Redo and Save (the
/// host's title bar's; Save As is in its File menu).
pub fn ribbon(state: &State) -> HostRibbon {
    let machine = camcraft_app::machine::kind_of(&state.world);
    let shown = state.ribbon_view.active(machine);
    let tabs = crate::ribbon_tabs::tabs_for(machine)
        .into_iter()
        .map(|t| HostTab { id: format!("tab.{}", t.id()), label: t.label().to_owned(), active: t == shown })
        .collect();
    let modes = crate::machine_modes::MACHINE_MODES
        .iter()
        .map(|(kind, caption, _)| HostTab { id: format!("mode.{caption}"), label: (*caption).to_owned(), active: *kind == machine })
        .collect();
    let groups = super::workflow::tab_plan(shown, machine, &camcraft_app::ribbon::pinned_of(&state.world))
        .into_iter()
        .filter(|g| g.title != table::VIEW)
        .map(|g| HostGroup {
            title: g.title.to_owned(),
            commands: g
                .cells
                .into_iter()
                .filter(|c| !matches!(c, Cmd::View | Cmd::Theme | Cmd::More(_) | Cmd::Undo | Cmd::Redo | Cmd::Save | Cmd::SaveAs))
                .map(|c| command(c, state))
                .collect(),
        })
        .filter(|g| !g.commands.is_empty())
        .collect();
    HostRibbon { tabs, groups, modes }
}

/// The File menu's rows, `None` for a separator: what CamCraft's own File menu lists, less Quit
/// (the host's window is not CamCraft's to close).
pub fn file_rows(state: &State) -> Vec<Option<HostCommand>> {
    let mut rows = Vec::new();
    let mut last = None;
    for r in table::menu_rows(Menu::File).into_iter().filter(|r| r.cmd != Cmd::Quit) {
        if last.is_some_and(|g| g != r.group) {
            rows.push(None);
        }
        last = Some(r.group);
        rows.push(Some(command(r.cmd, state)));
    }
    rows
}

/// Every command a person can start, for the host's command search: the table's, then each
/// operation kind, with the group that shows it.
pub fn commands(state: Option<&State>) -> Vec<(HostCommand, &'static str)> {
    let mut out: Vec<(HostCommand, &'static str)> = TABLE
        .iter()
        .filter(|r| !matches!(r.cmd, Cmd::Quit | Cmd::View | Cmd::Theme))
        .map(|r| {
            let place = r.ribbon.or(r.menu.map(Menu::title)).unwrap_or("");
            (static_or_live(r.cmd, state), place)
        })
        .collect();
    out.extend(KindInfo::ALL.iter().enumerate().map(|(i, k)| (static_or_live(Cmd::Create(i), state), k.section.label())));
    out
}

fn static_or_live(c: Cmd, state: Option<&State>) -> HostCommand {
    match state {
        Some(state) => command(c, state),
        None => HostCommand {
            id: id_of(c),
            label: table::row_of(c).and_then(|r| r.menu_label).map_or_else(|| text_of(c), str::to_owned),
            short: short_of(c),
            tip: String::new(),
            icon: icon_of(c),
            shortcut: String::new(),
            enabled: true,
        },
    }
}

/// Run a command by its id, show the workflow tab `tab.<id>`, or switch to the machine mode
/// `mode.<caption>`. Whether the id was one of CamCraft's.
pub fn run(state: &mut State, id: &str) -> bool {
    if let Some(tab) = id.strip_prefix("tab.") {
        let machine = camcraft_app::machine::kind_of(&state.world);
        let Some(t) = crate::ribbon_tabs::tabs_for(machine).into_iter().find(|t| t.id() == tab) else { return false };
        super::mode_tabs::select(state, t);
        return true;
    }
    if let Some(caption) = id.strip_prefix("mode.") {
        let Some((kind, ..)) = crate::machine_modes::MACHINE_MODES.iter().find(|(_, c, _)| *c == caption) else { return false };
        crate::machine_modes::set_machine_mode(state, *kind);
        return true;
    }
    match cmd_of(id) {
        Some(c) if enabled(c, state) => {
            run_direct(c, state);
            true
        }
        Some(_) => true,
        None => false,
    }
}

/// Whether the command `id` can run now.
pub fn can(state: &State, id: &str) -> bool {
    cmd_of(id).is_some_and(|c| enabled(c, state))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every id the host is handed names its command again, the operation kinds' included.
    #[test]
    fn every_host_id_names_its_command() {
        let state = State::new();
        for (c, _) in commands(Some(&state)) {
            let cmd = cmd_of(&c.id).unwrap_or_else(|| panic!("{} names no command", c.id));
            assert_eq!(id_of(cmd), c.id);
        }
        assert!(file_rows(&state).iter().flatten().all(|c| c.id != "file.quit"), "Quit is the host's");
        let ribbon = ribbon(&state);
        assert_eq!(ribbon.tabs.iter().filter(|t| t.active).count(), 1, "one workflow tab is shown");
        assert!(ribbon.modes.iter().filter(|t| t.active).count() <= 1);
        assert!(ribbon.groups.iter().any(|g| g.title == table::FILE), "Setup is the first tab");
        // Every workflow tab is one the host can show by its id.
        let mut state = state;
        for t in ribbon.tabs {
            assert!(run(&mut state, &t.id), "{} shows no tab", t.id);
            assert!(super::ribbon(&state).tabs.iter().any(|x| x.id == t.id && x.active));
        }
    }
}
