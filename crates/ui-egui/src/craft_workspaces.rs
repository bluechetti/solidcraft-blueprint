//! BluePrint Edition: the Crafts' workspaces. Manufacture (CamCraft), Electronics (PCBCraft) and
//! Simulate (FieldCraft) sit in the workspace switcher beside Design and Scan. Each is drawn as
//! part of SolidCraft: SolidCraft's switcher stands on the Craft's workspace card (its modes are
//! the switcher menu's sub-rows), SolidCraft's command search finds its commands (`sim.*`,
//! `cam.*`, `pcb.*`), its File rows are in SolidCraft's File menu, and Manufacture's ribbon is
//! drawn by SolidCraft's ribbon from CamCraft's commands.
//!
//! A Craft is made the first time its workspace is drawn, never at startup, so a session that
//! never opens one pays nothing for it. It is kept, with what it holds, until the window closes.
//!
//! The Crafts were written as apps of their own: each sets the egui context's style, fonts and
//! zoom, the kit's theme and the widget registry as if the window were its own. SolidCraft's are
//! kept around each Craft's frame ([`Kept`], [`HostLook`]), so the Craft draws in SolidCraft's
//! look and leaves the rest of the window as it found it. A Craft that panics is closed with its
//! reason on the page instead of taking the window with it.

use crate::SolveApp;

/// One of the Crafts' workspaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Craft {
    Manufacture,
    Electronics,
    Simulate,
}

impl Craft {
    /// In the switcher's order, after Scan.
    pub(crate) const ALL: [Craft; 3] = [Craft::Manufacture, Craft::Electronics, Craft::Simulate];

    /// The id `ui.workspace` and [`crate::workspace::enter`] take.
    pub(crate) fn id(self) -> &'static str {
        match self {
            Craft::Manufacture => "manufacture",
            Craft::Electronics => "electronics",
            Craft::Simulate => "simulate",
        }
    }

    pub(crate) fn from_id(id: &str) -> Option<Craft> {
        Craft::ALL.into_iter().find(|craft| craft.id() == id)
    }

    /// The switcher row's action id.
    pub(crate) fn action(self) -> &'static str {
        match self {
            Craft::Manufacture => "ui.workspace.manufacture",
            Craft::Electronics => "ui.workspace.electronics",
            Craft::Simulate => "ui.workspace.simulate",
        }
    }

    /// The workspace's name in English, the label key its translations are found by.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Craft::Manufacture => "Manufacture",
            Craft::Electronics => "Electronics",
            Craft::Simulate => "Simulate",
        }
    }

    /// Its icon in SolidCraft's set (`crates/look/icons`).
    pub(crate) fn icon(self) -> &'static str {
        match self {
            Craft::Manufacture => "cam",
            Craft::Electronics => "settings_plug",
            Craft::Simulate => "curvature_map",
        }
    }

    pub(crate) fn index(self) -> usize {
        self as usize
    }
}

/// The Crafts' workspaces of one window.
#[derive(Default)]
pub(crate) struct State {
    /// The Craft's workspace shown, over the built-in workspace it was entered from.
    active: Option<Craft>,
    /// Each Craft once made, by [`Craft::index`].
    built: [bool; 3],
    /// Why a Craft was closed (it panicked), by [`Craft::index`], until it is opened again.
    stopped: [Option<String>; 3],
    look: HostLook,
    /// The ribbon group of Manufacture's opened as a menu, when too narrow to show its buttons.
    menu: Option<usize>,
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    pub(crate) hosts: hosts::Hosts,
    /// The live link from Design to Simulate (`crate::craft_link`).
    pub(crate) link: crate::craft_link::State,
    /// The live link from Design to Manufacture (`crate::cam_link`).
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    pub(crate) cam: crate::cam_link::State,
    /// The live link between Design and Electronics (`crate::pcb_link`).
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    pub(crate) pcb: crate::pcb_link::State,
    /// The parts' 3D model library setting (`crate::pcb_models`).
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    pub(crate) pcb_models: crate::pcb_models::State,
    /// Which design owns the Crafts' work, kept in its file (`crate::craft_keep`).
    pub(crate) keep: crate::craft_keep::State,
    /// SolidCraft's pages in place of the Crafts' start pages (`crate::craft_start`).
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    pub(crate) start: crate::craft_start::State,
    /// The first-visit tour of each Craft's workspace (`crate::craft_tour`).
    pub(crate) tour: crate::craft_tour::State,
    /// The stale workspaces Design's notice was closed on (`crate::craft_stale`): it stays closed
    /// until another goes stale, and a workspace brought up to date leaves the list.
    pub(crate) stale_closed: Vec<Craft>,
}

/// The Craft's workspace shown, if one is.
pub(crate) fn active(app: &SolveApp) -> Option<Craft> {
    app.craft_workspaces.active
}

/// What Electronics' status says, while it is the workspace shown: the status bar shows it at its
/// left end, where PCBCraft's own bar was (`crate::status_bar`).
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn electronics_status(app: &SolveApp) -> Option<(Vec<(String, bool)>, Option<String>)> {
    (active(app) == Some(Craft::Electronics)).then(|| app.craft_workspaces.hosts.electronics_status()).flatten()
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn electronics_status(_app: &SolveApp) -> Option<(Vec<(String, bool)>, Option<String>)> {
    None
}

/// Whether `craft` has been made in this window.
#[cfg(test)]
pub(crate) fn built(app: &SolveApp, craft: Craft) -> bool {
    app.craft_workspaces.built[craft.index()]
}

/// Show `craft`'s workspace. Like Scan it waits for a sketch, tool or dialog to finish, and it
/// leaves Render and Drawing for Design underneath, which is where leaving it goes back to.
pub(crate) fn enter(app: &mut SolveApp, craft: Craft) -> Result<(), String> {
    if app.craft_workspaces.active == Some(craft) {
        return Ok(());
    }
    if app.session.active_sketch.is_some() || app.tool.is_some() || app.dialog.is_some() || app.file_load.busy() {
        return Err(solidcraft_ui_text::tr("ui.workspace_finish_operation").into());
    }
    if crate::drawing_workspace::active(app) {
        crate::drawing_workspace::enter(app, false)?;
    }
    if crate::render_workspace::active(app) {
        crate::render_workspace::enter(app, false)?;
    }
    app.ui.ribbon_open = false;
    app.craft_workspaces.active = Some(craft);
    Ok(())
}

/// Leave the Craft's workspace shown, if one is, for the built-in one under it. Returns the
/// Craft left. The Craft itself is kept, with its work, for the next time.
pub(crate) fn leave(app: &mut SolveApp) -> Option<Craft> {
    let left = app.craft_workspaces.active.take()?;
    let look = std::mem::take(&mut app.craft_workspaces.look);
    if look.drawn {
        // A Craft may have put its own fonts in for the next frame: SolidCraft's go back in.
        app.applied_fonts_language.clear();
    }
    app.craft_workspaces.look = HostLook { zoom: look.zoom, ..HostLook::default() };
    Some(left)
}

/// Show `craft` again after [`leave`], when the workspace asked for instead refused.
pub(crate) fn restore(app: &mut SolveApp, craft: Craft) {
    app.craft_workspaces.active = Some(craft);
}

/// What the ids of a Craft's File menu rows start with ([`file_rows`], [`run_file_row`]).
const ROW: &str = "craft:";

/// The File menu's rows of the Craft shown, when it is made and has its own: SolidCraft's bar is
/// the window's, the Craft's own is hidden, so its File menu, Home, Preferences and Help are
/// here. `None` for the design's rows.
pub(crate) fn file_rows(app: &SolveApp) -> Option<Vec<crate::ui_kit::Item>> {
    host_file_rows(app, active(app)?)
}

/// Run the Craft's File menu row `id` ([`file_rows`]) on the Craft's next frame. Whether `id` is
/// one of them.
pub(crate) fn run_file_row(app: &mut SolveApp, id: &str) -> bool {
    match (id.strip_prefix(ROW), active(app)) {
        (Some(row), Some(craft)) => {
            queue(app, craft, row);
            true
        }
        _ => false,
    }
}

/// Whether the app bar's `save`, `undo` or `redo` button acts on the Craft shown now; `None` when
/// the bar's buttons are the design's.
pub(crate) fn bar_action(app: &SolveApp, id: &str) -> Option<bool> {
    host_can(app, active(app)?, id)
}

/// Run the app bar's `save`, `undo` or `redo` on the Craft shown. Whether it was the Craft's.
pub(crate) fn run_bar_action(app: &mut SolveApp, id: &str) -> bool {
    match (bar_action(app, id), active(app)) {
        (Some(on), Some(craft)) => {
            if on {
                queue(app, craft, id);
            }
            true
        }
        _ => false,
    }
}

/// A menu row of a Craft's, in SolidCraft's File menu: its id under [`ROW`], its keys as the
/// platform names them.
#[cfg_attr(not(all(feature = "crafts", not(target_arch = "wasm32"))), expect(dead_code))]
fn menu_row(id: &str, label: &str, key: &str, icon: &str, enabled: bool) -> crate::ui_kit::Item {
    let item = crate::ui_kit::Item::action(&format!("{ROW}{id}"), solidcraft_ui_text::tr_label(label), icon).on_if(enabled);
    if key.is_empty() { item } else { item.key(&crate::ui_kit::chord_label(key)) }
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn host_file_rows(app: &SolveApp, craft: Craft) -> Option<Vec<crate::ui_kit::Item>> {
    app.craft_workspaces.hosts.file_rows(craft)
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn host_can(app: &SolveApp, craft: Craft, id: &str) -> Option<bool> {
    app.craft_workspaces.hosts.can(craft, id)
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn queue(app: &mut SolveApp, craft: Craft, id: &str) {
    app.craft_workspaces.hosts.queue(craft, id);
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn host_file_rows(_app: &SolveApp, _craft: Craft) -> Option<Vec<crate::ui_kit::Item>> {
    None
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn host_can(_app: &SolveApp, _craft: Craft, _id: &str) -> Option<bool> {
    None
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn queue(_app: &mut SolveApp, _craft: Craft, _id: &str) {}

/// The window below the app bar while a Craft's workspace is shown. A Craft that draws a
/// ribbon of its own (Simulate, Electronics) gets the whole window, its workspace card left
/// empty for SolidCraft's switcher, drawn over it here; otherwise (Manufacture, and a Craft's
/// start page) SolidCraft's ribbon row is drawn first, Manufacture's commands in it. Called from
/// `cad_ui` in place of the design's workspace.
pub(crate) fn window(app: &mut SolveApp, ui: &mut egui::Ui) {
    crate::panel_runtime::hide_app_host(app);
    crate::dim_view::set_model_drawn(Vec::new());
    app.viewport.rect = None;
    app.viewport.layout = None;
    app.shell.browser = None;
    app.shell.history = None;
    app.shell.workspace_panels.clear();
    let ctx = ui.ctx().clone();
    let shown = active(app);
    // Where the Craft left its workspace card empty in the frame before.
    let own_ribbon = shown.and_then(|craft| switcher_slot(app, craft)).is_some();
    if !app.embedded && !own_ribbon {
        crate::toolbar::toolbar(app, ui);
    }
    // The status bar along the window's bottom, as in Design, when it is on: Electronics' status
    // shows at its left end (`electronics_status`).
    crate::status_bar::show(app, ui);
    let rect = ui.available_rect_before_wrap();
    app.shell.content = Some(rect);
    if rect.is_positive() && rect.is_finite() {
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("craft_workspace").max_rect(rect));
        child.set_clip_rect(ui.clip_rect().intersect(rect));
        show(app, &mut child);
    }
    if let Some(craft) = active(app) {
        let slot = switcher_slot(app, craft);
        if slot.is_some() != own_ribbon {
            ctx.request_repaint();
        }
        if let Some(card) = slot.filter(|r| r.is_positive() && !app.embedded) {
            // SolidCraft's switcher on the Craft's own card, over the Craft's frame.
            egui::Area::new(egui::Id::unique("craft_workspace_switcher"))
                .order(egui::Order::Foreground)
                .fixed_pos(card.min)
                .constrain(false)
                .show(&ctx, |ui| {
                    ui.set_clip_rect(card.expand(1.0));
                    crate::toolbar::workspace_switcher(app, ui, card, false, app.preferences.ribbon_labels, card.height() < 48.0);
                });
        }
        if let Some(search) = search_slot(app, craft) {
            ctx.data_mut(|d| d.insert_temp(egui::Id::unique("sc_ribbon_search"), search));
        }
    }
    // What the window publishes for its own controls each frame, as a Craft may have published
    // its own in between.
    app.ui.layout.publish(&ctx);
    app.preferences.dialog_buttons.publish(&ctx);
    app.preferences.toast_place.publish(&ctx);
    crate::context_menu::show(app, &ctx);
    // SolidCraft's command search, the Craft's commands among the design's.
    crate::shortcut_box::show(app, &ctx);
    crate::prefs::show(app, &ctx);
    crate::app_bar_custom::show(app, &ctx);
    crate::messages::show(app, &ctx);
}

/// The ribbon beside the switcher while a Craft's workspace has SolidCraft's ribbon row:
/// Manufacture's machine modes as its tabs and CamCraft's commands as its groups; for a Craft's
/// start page, just the command search's place. Returns whether a tab was clicked again.
pub(crate) fn ribbon(app: &mut SolveApp, ui: &mut egui::Ui, rect: egui::Rect) -> Option<bool> {
    let craft = active(app)?;
    crate::scenario::publish_rect(&format!("craft_workspace:ribbon:{}", craft.id()), rect);
    host_ribbon(app, ui, rect, craft)
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn host_ribbon(app: &mut SolveApp, ui: &mut egui::Ui, rect: egui::Rect, craft: Craft) -> Option<bool> {
    use crate::ribbon;
    use crate::ui_kit::BackingTooltipExt as _;
    let t = solidcraft_theme::Tokens::get();
    let data = app.craft_workspaces.hosts.ribbon(craft).unwrap_or_default();
    let mut child = ui.new_child(egui::UiBuilder::new().id_salt("craft-workspace-ribbon").max_rect(rect));
    child.set_clip_rect(ui.clip_rect().intersect(rect));
    let ids: Vec<String> = data.tabs.iter().map(|tab| tab.id.clone()).collect();
    let active_tab = data.tabs.iter().find(|tab| tab.active).map_or(String::new(), |tab| tab.id.clone());
    let accent = crate::workspace::tab_accent(&t, &app.ui.tab);
    let tabs = ribbon::Tabs {
        tabs: data.tabs.iter().map(|tab| ribbon::Tab { id: &tab.id, label: &tab.label, accent, contextual: false, aliases: &[] }).collect(),
        active: &active_tab,
        add: None,
        menu_open_from: &|_| false,
        search_width: crate::ui_kit::CommandSearch::closed_width(child.ctx(), crate::keymap::display_for(app, "ui.palette").as_deref()),
        buttons: Vec::new(),
        floating: crate::ui_kit::Container::for_layout(app.ui.layout, crate::ui_kit::Surface::Panel).floating(),
        underline: None,
        handles: CRAFT_TAB_HANDLES,
    };
    let row = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), ribbon::TAB_ROW_HEIGHT));
    let out = ribbon::tabs(&mut child, &tabs, row);
    child.ctx().data_mut(|d| d.insert_temp(egui::Id::unique("sc_ribbon_search"), out.search));
    let mut clicked = None;
    for action in out.actions {
        if let ribbon::TabAction::Select { index, already } = action {
            clicked = Some(already);
            if let Some(id) = ids.get(index).filter(|_| !already) {
                app.craft_workspaces.hosts.queue(craft, id);
                child.ctx().request_repaint();
            }
        }
    }
    if data.groups.is_empty() {
        return clicked;
    }
    let labels = app.preferences.ribbon_labels;
    let keys: Vec<String> = (0..data.groups.len()).map(|index| format!("{}:{index}", craft.id())).collect();
    let open = app.craft_workspaces.menu.filter(|group| *group < data.groups.len());
    let row = ribbon::Row {
        // BluePrint port (SolidCraft v0.62): a Craft's groups are whole buttons, no small-icon gallery.
        small_icons: false,
        groups: data
            .groups
            .iter()
            .zip(&keys)
            .enumerate()
            .map(|(index, (group, key))| ribbon::Group {
                key,
                name: &group.title,
                label: &group.title,
                tip: &group.title,
                buttons: group
                    .commands
                    .iter()
                    .map(|b| ribbon::Button {
                        id: &b.id,
                        run: &b.id,
                        // The short label shows on the button; the full one names it.
                        label: &b.short,
                        name: &b.label,
                        icon: b.icon,
                        size: if labels {
                            ribbon::ButtonSize { width: ribbon::button_width(child.painter(), &b.short), min_width: ribbon::BUTTON_MIN_WIDTH }
                        } else {
                            ribbon::ButtonSize { width: 40.0, min_width: 40.0 }
                        },
                        planned: false,
                        enabled: b.enabled,
                        pressed: false,
                        exit: false,
                        split: None,
                        app_paints: false,
                        covers: &[],
                    })
                    .collect(),
                cells: Vec::new(),
                commands: group.commands.iter().map(|b| b.id.as_str()).collect(),
                icon: group.commands.first().map(|b| b.icon),
                enabled: true,
                open: open == Some(index),
                running: None,
                more: group.commands.iter().map(|b| crate::ui_kit::Item::action(&b.id, &b.label, b.icon).on_if(b.enabled)).collect(),
            })
            .collect(),
        labels,
        accent,
        exit: false,
        reveal: None,
        more_tip: solidcraft_ui_text::tr_label("More toolbar panels"),
        handles: crate::toolbar::RIBBON_HANDLES,
    };
    let below = egui::Rect::from_min_max(egui::pos2(rect.left(), rect.top() + ribbon::TAB_ROW_HEIGHT), rect.max);
    let out = ribbon::show(&mut child, &row, below, &mut |_| None);
    let all = || data.groups.iter().flat_map(|g| &g.commands);
    for drawn in &out.buttons {
        if let Some(button) = data.groups.get(drawn.group).and_then(|g| g.commands.get(drawn.index)) {
            let _ = drawn.response.clone().backing_on_hover_text(&button.tip);
        }
    }
    let run = |app: &mut SolveApp, id: &str| {
        if all().any(|b| b.id == id && b.enabled) {
            app.craft_workspaces.hosts.queue(craft, id);
            app.craft_workspaces.menu = None;
        }
    };
    for picked in &out.menu_picked {
        run(app, &picked.id);
    }
    for action in &out.actions {
        match action {
            ribbon::Action::Run { id, .. } => run(app, id),
            ribbon::Action::Section { group } | ribbon::Action::Open { group } => {
                app.craft_workspaces.menu = if app.craft_workspaces.menu == Some(*group) { None } else { Some(*group) };
            }
            ribbon::Action::Menu { .. } | ribbon::Action::Drop { .. } => {}
        }
    }
    // A group too narrow to show its buttons opens them as a menu under its label.
    if let Some((index, group)) = app.craft_workspaces.menu.and_then(|index| Some((index, data.groups.get(index)?)))
        && let Some(drawn) = out.groups.iter().find(|drawn| drawn.group == index)
    {
        let ctx = child.ctx().clone();
        let popup = child.scope_id().with(("craft-workspace-group-menu", index));
        let mut items = vec![crate::ui_kit::Item::heading(&group.title)];
        items.extend(group.commands.iter().map(|b| crate::ui_kit::Item::action(&b.id, &b.label, b.icon).on_if(b.enabled)));
        let output = crate::ui_kit::Menu::popup(&ctx, popup, crate::ui_kit::MenuAnchor::Rect(drawn.label), &items, open != Some(index));
        if let Some(picked) = output.picked {
            run(app, &picked.id);
        } else if output.close {
            app.craft_workspaces.menu = None;
        }
    }
    clicked
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn host_ribbon(_app: &mut SolveApp, _ui: &mut egui::Ui, _rect: egui::Rect, _craft: Craft) -> Option<bool> {
    None
}

/// The handles Manufacture's tab row publishes, as the design's publishes `toolbar_tab:*`.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
const CRAFT_TAB_HANDLES: crate::ribbon::TabHandles<'static> =
    crate::ribbon::TabHandles { tab: "craft_tab:", tab_rect: "craft_tab_rect:", add: "craft_ribbon:add_tab", action: "craft_ribbon:" };

/// Where the Craft shown left its workspace card empty for SolidCraft's switcher in its last
/// frame; `None` when it drew no ribbon of its own (Manufacture, a start page).
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn switcher_slot(app: &SolveApp, craft: Craft) -> Option<egui::Rect> {
    app.craft_workspaces.hosts.switcher_slot(craft)
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn switcher_slot(_app: &SolveApp, _craft: Craft) -> Option<egui::Rect> {
    None
}

/// Where the Craft shown left room for SolidCraft's command search in its last frame.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn search_slot(app: &SolveApp, craft: Craft) -> Option<egui::Rect> {
    app.craft_workspaces.hosts.search_slot(craft)
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn search_slot(_app: &SolveApp, _craft: Craft) -> Option<egui::Rect> {
    None
}

/// The mode of the Craft shown (Simulate's Results, Electronics' Board, Manufacture's Milling),
/// for the switcher's caption.
pub(crate) fn mode_label(app: &SolveApp) -> Option<String> {
    let craft = active(app)?;
    modes(app, craft).into_iter().find(|(_, _, current)| *current).map(|(_, label, _)| label)
}

/// A Craft's modes, for the switcher menu's sub-rows: id, name and whether it is shown now.
/// Empty until the Craft is made, for the Crafts whose modes it knows.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn modes(app: &SolveApp, craft: Craft) -> Vec<(String, String, bool)> {
    app.craft_workspaces.hosts.modes(craft)
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn modes(_app: &SolveApp, _craft: Craft) -> Vec<(String, String, bool)> {
    Vec::new()
}

/// Show `craft`'s workspace in mode `mode` ([`modes`]), on its next frame.
pub(crate) fn enter_mode(app: &mut SolveApp, craft: Craft, mode: &str) -> Result<(), String> {
    enter(app, craft)?;
    queue(app, craft, &format!("mode:{mode}"));
    Ok(())
}

/// The Crafts' commands for SolidCraft's command search, as its rows: id (`sim.<id>`,
/// `cam.<id>`, `pcb.<id>`), name, icon and the Craft's workspace and group it is found in.
pub(crate) fn command_rows() -> &'static [crate::shortcut_box::Row] {
    static ROWS: std::sync::OnceLock<Vec<crate::shortcut_box::Row>> = std::sync::OnceLock::new();
    ROWS.get_or_init(|| {
        #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
        {
            hosts::command_rows()
        }
        #[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
        {
            Vec::new()
        }
    })
}

/// The Craft whose command `id` is ([`command_rows`]), and the Craft's own id for it.
pub(crate) fn command_of(id: &str) -> Option<(Craft, &str)> {
    [("sim.", Craft::Simulate), ("cam.", Craft::Manufacture), ("pcb.", Craft::Electronics)]
        .into_iter()
        .find_map(|(prefix, craft)| id.strip_prefix(prefix).map(|rest| (craft, rest)))
        .filter(|_| command_rows().iter().any(|row| row.0 == id))
}

/// Run a Craft's command from SolidCraft's command search: show its workspace, then start the
/// command on the Craft's next frame. Whether `id` was a Craft's.
pub(crate) fn run_command(app: &mut SolveApp, id: &str) -> bool {
    let Some((craft, own)) = command_of(id) else { return false };
    let own = own.to_owned();
    match crate::workspace::enter(app, craft.id()) {
        Ok(()) => queue(app, craft, &format!("cmd:{own}")),
        Err(e) => app.set_status(e, true),
    }
    true
}

/// The Crafts' documents as rows under the design in its browser: a Craft made in this window
/// with work open (a study, a CAM setup, a board). Each is the Craft, its row's name and icon.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn documents(app: &SolveApp) -> Vec<(Craft, String, &'static str)> {
    // Under the design the work is linked to, else the design that owns the Crafts' work: one
    // design's study is not listed under another open design.
    let id = crate::craft_link::design_id(&app.session);
    let owns = crate::craft_keep::owns(app, &app.session);
    let mut out: Vec<_> = app
        .craft_workspaces
        .hosts
        .documents()
        .into_iter()
        .filter(|(craft, ..)| match crate::craft_link::linked_design(app, *craft) {
            Some(linked) => id.as_deref() == Some(linked.as_str()),
            None => owns,
        })
        .map(|(craft, label, icon)| {
            // A linked setup or board is named after the body it is linked to now, not the
            // Craft's document (which keeps the first body's name when the work is made again
            // from another one, and misses a rename).
            let body = match craft {
                Craft::Manufacture => crate::cam_link::linked_body(app).map(|b| ("CAM setup", b)),
                Craft::Electronics => crate::pcb_link::linked_body(app).map(|b| ("Board", b)),
                Craft::Simulate => None,
            };
            match body {
                Some((kind, body)) => (craft, format!("{} · {body}", solidcraft_ui_text::tr_label(kind)), icon),
                None => (craft, label, icon),
            }
        })
        .collect();
    // Work the design kept in its file but whose Craft has not been shown since it was opened
    // (`crate::craft_keep`): listed too, so a design reopened shows all of it at once.
    if let Some(serde_json::Value::Object(kept)) = app.session.doc.metadata.get(crate::craft_keep::KEY) {
        for craft in Craft::ALL {
            if kept.contains_key(craft.id()) && !out.iter().any(|(c, ..)| *c == craft) {
                let (kind, icon) = match craft {
                    Craft::Manufacture => ("CAM setup", "cam"),
                    Craft::Electronics => ("Board", "settings_plug"),
                    Craft::Simulate => ("Study", "curvature_map"),
                };
                // Named after the bodies the kept link takes, as the live rows are.
                let link = match craft {
                    Craft::Manufacture => kept.get("manufacture_link"),
                    Craft::Electronics => kept.get("electronics_link"),
                    Craft::Simulate => None,
                };
                let bodies: Vec<&str> = match link {
                    Some(serde_json::Value::Array(links)) => links.iter().filter_map(|l| l.get("body")?.as_str()).collect(),
                    Some(one) => one.get("body").and_then(serde_json::Value::as_str).into_iter().collect(),
                    None => Vec::new(),
                };
                let kind = solidcraft_ui_text::tr_label(kind);
                let label = if bodies.is_empty() { kind.to_owned() } else { format!("{kind} · {}", bodies.join(", ")) };
                out.push((craft, label, icon));
            }
        }
    }
    out
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
pub(crate) fn documents(_app: &SolveApp) -> Vec<(Craft, String, &'static str)> {
    Vec::new()
}

/// The Craft of the workspace shown, or what keeps it from showing.
fn show(app: &mut SolveApp, ui: &mut egui::Ui) {
    let Some(craft) = active(app) else { return };
    crate::scenario::publish_rect(&format!("craft_workspace:{}", craft.id()), ui.max_rect());
    crate::craft_keep::restore(app);
    if let Some(reason) = app.craft_workspaces.stopped[craft.index()].clone() {
        let title = tr!("ui.craft_workspace.stopped_title", craft = app.tr_label(craft.label()));
        let body = tr!("ui.craft_workspace.stopped", reason = &reason);
        if empty_state(app, ui, craft, &title, &[body.as_str()], Some(tr!("ui.craft_workspace.open_again"))) {
            app.craft_workspaces.stopped[craft.index()] = None;
        }
        return;
    }
    match missing(craft) {
        Some(lines) => {
            let title = tr!("ui.craft_workspace.unavailable_title", workspace = app.tr_label(craft.label()));
            empty_state(app, ui, craft, &title, &lines, None);
        }
        None => match failed(app, craft) {
            // The Craft could not be made in this window (CamCraft without the window's GPU).
            Some(reason) => {
                let title = tr!("ui.craft_workspace.unavailable_title", workspace = app.tr_label(craft.label()));
                let body = tr!("ui.craft_workspace.camcraft_failed", reason = &reason);
                if empty_state(app, ui, craft, &title, &[body.as_str()], Some(tr!("ui.craft_workspace.open_again"))) {
                    retry(app, craft);
                }
            }
            None if start_page(app, ui, craft) => crate::craft_tour::show(app, ui, craft, ui.max_rect()),
            None => match link_strip(app, ui, craft) {
                // Simulate under the live link's strip (`crate::craft_link`).
                Some(rest) if rest != ui.max_rect() => {
                    let mut below = ui.new_child(egui::UiBuilder::new().id_salt("craft_workspace_below_link").max_rect(rest));
                    below.set_clip_rect(ui.clip_rect().intersect(rest));
                    draw(app, &mut below, craft);
                    crate::craft_tour::show(app, ui, craft, rest);
                }
                _ => {
                    draw(app, ui, craft);
                    crate::craft_tour::show(app, ui, craft, ui.max_rect());
                }
            },
        },
    }
}

/// SolidCraft's page in place of `craft`'s start page, while it has nothing to work on.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn start_page(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) -> bool {
    crate::craft_start::page(app, ui, craft)
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn start_page(_app: &mut SolveApp, _ui: &mut egui::Ui, _craft: Craft) -> bool {
    false
}

/// Simulate's live link to the design: hand bodies over, follow the design, and draw its strip
/// at the top of `ui`. Returns the rest of the rect, for the Craft.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn link_strip(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) -> Option<egui::Rect> {
    match craft {
        Craft::Simulate => {
            crate::craft_link::tick(app);
            Some(crate::craft_link::strip(app, ui))
        }
        Craft::Manufacture => {
            crate::cam_link::tick(app);
            Some(crate::cam_link::strip(app, ui))
        }
        Craft::Electronics => {
            crate::pcb_link::tick(app, ui.ctx());
            Some(crate::pcb_link::strip(app, ui))
        }
    }
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn link_strip(_app: &mut SolveApp, _ui: &mut egui::Ui, _craft: Craft) -> Option<egui::Rect> {
    None
}

/// Why `craft` could not be made in this window, until it is tried again.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn failed(app: &SolveApp, craft: Craft) -> Option<String> {
    app.craft_workspaces.hosts.failed(craft).map(str::to_owned)
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn failed(_app: &SolveApp, _craft: Craft) -> Option<String> {
    None
}

/// Try to make `craft` again on its next frame.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn retry(app: &mut SolveApp, craft: Craft) {
    app.craft_workspaces.hosts.retry(craft);
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn retry(_app: &mut SolveApp, _craft: Craft) {}

/// Why `craft` cannot be shown in this build, one paragraph a line; `None` when it can.
fn missing(craft: Craft) -> Option<Vec<&'static str>> {
    if cfg!(target_arch = "wasm32") {
        return Some(vec![tr!("ui.craft_workspace.desktop_only")]);
    }
    if !cfg!(feature = "crafts") {
        return Some(vec![tr!("ui.craft_workspace.not_built")]);
    }
    match craft {
        Craft::Manufacture | Craft::Electronics | Craft::Simulate => None,
    }
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn draw(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) {
    let ctx = ui.ctx().clone();
    app.craft_workspaces.look.before(&ctx, &mut app.applied_fonts_language, app.preferences.ui_scale);
    let render = app.plugin_shaders.render_state().cloned();
    let document = crate::documents::tab_name(app, &app.session);
    let kept = Kept::take(&ctx);
    let status_bar = crate::status_bar::shown(app);
    // The design's length unit: PCBCraft shows millimetres for a metric design, mils for one in
    // inches or feet.
    let inch = matches!(app.session.doc.units.as_str(), "in" | "ft");
    let state = &mut app.craft_workspaces;
    // PCBCraft's status goes to the status bar while it is on, else over its canvas.
    if let Some(pcb) = state.hosts.electronics_app() {
        pcb.set_host_status_bar(status_bar);
        pcb.set_host_units(inch);
    }
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        solidcraft_ui_registry::isolated(|| state.hosts.draw(craft, ui, render.as_ref(), &document))
    }));
    kept.restore(&ctx);
    if let Some(rs) = render.as_ref().filter(|_| state.hosts.take_error_handler()) {
        // A Craft that sets the device's error handler takes it from the window: give it back.
        crate::gpu::log_window_errors(rs);
    }
    state.look.drawn = true;
    state.built[craft.index()] = state.hosts.built(craft);
    // A Craft's file chooser is SolidCraft's: asked during its frame, opened here.
    state.hosts.answer_chooser(&app.services, &ctx);
    if let Err(panic) = outcome {
        let reason = panic
            .downcast_ref::<&str>()
            .map(|s| (*s).to_owned())
            .or_else(|| panic.downcast_ref::<String>().cloned())
            .unwrap_or_else(|| tr!("ui.craft_workspace.no_reason").to_owned());
        log::error!("{} panicked and was closed: {reason}", craft.label());
        state.hosts.close(craft);
        state.stopped[craft.index()] = Some(reason);
    }
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn draw(_app: &mut SolveApp, _ui: &mut egui::Ui, _craft: Craft) {}

/// A page in place of the Craft: its icon, why it is not shown and the way back. Returns whether
/// its `action` button was clicked.
fn empty_state(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft, title: &str, lines: &[&str], action: Option<&str>) -> bool {
    let t = solidcraft_theme::Tokens::get();
    let rect = ui.max_rect();
    ui.painter().rect_filled(rect, 0, t.panel);
    let width = (t.space_24 * 18.0).min(rect.width() - 2.0 * t.space_24).max(t.space_24 * 6.0);
    let mut clicked = false;
    let mut back = false;
    let column = egui::Rect::from_center_size(rect.center(), egui::vec2(width, rect.height()));
    let mut page = ui.new_child(egui::UiBuilder::new().id_salt(("craft_workspace_empty", craft.id())).max_rect(column));
    page.add_space((rect.height() * 0.22).max(t.space_24));
    page.vertical_centered(|ui| {
        let (icon, _) = ui.allocate_exact_size(egui::vec2(48.0, 48.0), egui::Sense::hover());
        crate::icons::paint_icon(ui.painter(), icon, craft.icon(), 1.0);
        ui.add_space(t.space_16);
        ui.label(egui::RichText::new(title).size(t.font_heading).color(t.text).strong());
        ui.add_space(t.space_8);
        for line in lines {
            ui.label(egui::RichText::new(*line).size(t.font_body).color(t.text_dim));
            ui.add_space(t.space_6);
        }
        ui.add_space(t.space_16);
        ui.horizontal(|ui| {
            let buttons = action.map_or(1.0, |_| 2.0);
            ui.add_space(((ui.available_width() - buttons * t.space_24 * 6.0) / 2.0).max(0.0));
            if let Some(action) = action {
                clicked = crate::ui_kit::button(ui, action, crate::ui_kit::Button::Primary).clicked();
            }
            back = crate::ui_kit::button(ui, tr!("ui.craft_workspace.back"), crate::ui_kit::Button::Normal).clicked();
        });
    });
    if back && let Err(reason) = crate::workspace::enter(app, "design") {
        app.set_status(reason, true);
    }
    clicked
}

/// SolidCraft's fonts and zoom, held while a Craft's workspace is shown: a Craft that installs its
/// own (they take effect on the next frame, past [`Kept`]) has SolidCraft's put back.
#[derive(Default)]
struct HostLook {
    /// The fingerprint of the fonts SolidCraft installed.
    fonts: Option<u64>,
    /// SolidCraft was asked to install its fonts again last frame.
    fonts_asked: bool,
    /// SolidCraft's zoom, and the interface scale preference it came from.
    zoom: Option<(f32, f32)>,
    /// A Craft has drawn since the workspace was entered.
    drawn: bool,
}

impl HostLook {
    #[cfg_attr(not(all(feature = "crafts", not(target_arch = "wasm32"))), expect(dead_code))]
    fn before(&mut self, ctx: &egui::Context, applied_fonts_language: &mut String, ui_scale: f32) {
        let fonts = fonts_fingerprint(ctx);
        match self.fonts {
            Some(known) if known != fonts && !self.fonts_asked => {
                // Not the fonts SolidCraft installed: it installs them again on the next frame.
                applied_fonts_language.clear();
                self.fonts_asked = true;
            }
            // SolidCraft installed these (its own, or in answer): they are its fonts now.
            _ => {
                self.fonts = Some(fonts);
                self.fonts_asked = false;
            }
        }
        let zoom = ctx.zoom_factor();
        match self.zoom {
            Some((known, scale)) if scale == ui_scale && known != zoom => ctx.set_zoom_factor(known),
            Some((_, scale)) if scale != ui_scale => self.zoom = Some((zoom, ui_scale)),
            Some(_) => {}
            None => self.zoom = Some((zoom, ui_scale)),
        }
    }
}

/// Which fonts are installed: their names, data and families, not their bytes.
#[cfg_attr(not(all(feature = "crafts", not(target_arch = "wasm32"))), expect(dead_code))]
fn fonts_fingerprint(ctx: &egui::Context) -> u64 {
    use std::hash::{Hash as _, Hasher as _};
    ctx.fonts(|fonts| {
        let definitions = fonts.definitions();
        let mut hash = std::collections::hash_map::DefaultHasher::new();
        for (name, data) in &definitions.font_data {
            name.hash(&mut hash);
            std::sync::Arc::as_ptr(data).addr().hash(&mut hash);
        }
        for (family, names) in &definitions.families {
            family.hash(&mut hash);
            names.hash(&mut hash);
        }
        hash.finish()
    })
}

/// SolidCraft's look for one Craft frame: egui's styles and theme, the kit's tokens and the icon
/// palette, put back when the Craft has drawn.
#[cfg_attr(not(all(feature = "crafts", not(target_arch = "wasm32"))), expect(dead_code))]
struct Kept {
    dark: std::sync::Arc<egui::Style>,
    light: std::sync::Arc<egui::Style>,
    theme: egui::ThemePreference,
    custom: Option<solidcraft_theme::Custom>,
    kit_dark: bool,
    vision: solidcraft_theme::ColorVision,
    icons: Option<(bool, crate::icon_svg::Palette)>,
}

#[cfg_attr(not(all(feature = "crafts", not(target_arch = "wasm32"))), expect(dead_code))]
impl Kept {
    fn take(ctx: &egui::Context) -> Kept {
        Kept {
            dark: ctx.style_of(egui::Theme::Dark),
            light: ctx.style_of(egui::Theme::Light),
            theme: ctx.options(|options| options.theme_preference),
            custom: solidcraft_theme::custom(),
            kit_dark: solidcraft_theme::is_dark(),
            vision: solidcraft_theme::vision(),
            icons: crate::icon_svg::theme_palette_state(),
        }
    }

    fn restore(self, ctx: &egui::Context) {
        if ctx.options(|options| options.theme_preference) != self.theme {
            ctx.set_theme(self.theme);
        }
        ctx.set_style_of(egui::Theme::Dark, self.dark);
        ctx.set_style_of(egui::Theme::Light, self.light);
        solidcraft_theme::set_custom(self.custom);
        if solidcraft_theme::is_dark() != self.kit_dark {
            solidcraft_theme::set_dark(self.kit_dark);
        }
        if solidcraft_theme::vision() != self.vision {
            solidcraft_theme::set_vision(self.vision);
        }
        crate::icon_svg::set_theme_palette(self.icons);
    }
}

/// The Crafts themselves, made on first draw.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) mod hosts {
    use super::Craft;

    #[derive(Default)]
    pub(crate) struct Hosts {
        electronics: Option<Box<Electronics>>,
        simulate: Option<Box<Simulate>>,
        manufacture: Option<Box<Manufacture>>,
        /// Why CamCraft could not be made, so it is not tried again every frame.
        manufacture_failed: Option<String>,
        /// A Craft set the device's error handler since this was last read.
        error_handler: bool,
        /// File menu rows, bar buttons, commands and modes picked for a Craft, run in order on
        /// its next frame.
        queued: Vec<(Craft, String)>,
        /// What waits to be handed to Manufacture (`crate::cam_link`), in order, on its next
        /// frame (or at once while another workspace is shown, once CamCraft is made).
        machine: Vec<Handover>,
        /// Work a design kept for each Craft (`crate::craft_keep`), opened on its next frame.
        restore: [Option<String>; 3],
    }

    /// One thing for Manufacture to take from the design (`crate::cam_link`).
    pub(crate) enum Handover {
        /// A linked body to machine (an update when CamCraft has a model of that name): its name,
        /// and its B-rep and face names as `crate::cam_link` hands them over. `setup`: in a new
        /// setup of its own, named after it, with its stock fitted.
        Model { name: String, bytes: Vec<u8>, setup: bool },
        /// A model no link takes any more (the body was replaced, or it is of another design):
        /// taken out of CamCraft's job with the operations that machine it.
        Remove(String),
    }

    /// A CamCraft MCP tool call on Manufacture's job: its answer, or why it was refused.
    fn tool(shell: &mut blueprint_crafts::cam::egui_app::EmbeddedShell, name: &str, arguments: serde_json::Value) -> Result<serde_json::Value, String> {
        let line = serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": name, "arguments": arguments}}).to_string();
        let reply: serde_json::Value = serde_json::from_str(&shell.host_mcp(&line).ok_or("no answer")?).map_err(|e| e.to_string())?;
        if let Some(error) = reply.get("error") {
            return Err(error.to_string());
        }
        let result = reply.get("result").cloned().unwrap_or_default();
        let text = result["content"][0]["text"].as_str().unwrap_or_default().to_owned();
        if result.get("isError").and_then(serde_json::Value::as_bool) == Some(true) {
            return Err(text);
        }
        Ok(serde_json::from_str(&text).unwrap_or(serde_json::Value::String(text)))
    }

    /// The setup a body added in a setup of its own gets: "Lid setup".
    fn setup_name(body: &str) -> String {
        format!("{body} setup")
    }

    /// Hand `what` to CamCraft, in order. A model that cannot be taken out (a stock is made from
    /// it) stays, and the log says why.
    fn hand_over(shell: &mut blueprint_crafts::cam::egui_app::EmbeddedShell, what: Vec<Handover>) {
        for item in what {
            match item {
                Handover::Model { name, bytes, setup } => {
                    let new = !shell.model_names().contains(&name);
                    // Not the body's own name: CamCraft's names are one namespace, so a setup
                    // named like the model would refuse the model.
                    if setup
                        && new
                        && !shell.model_names().is_empty()
                        && let Err(why) = tool(shell, "add_setup", serde_json::json!({"name": setup_name(&name)}))
                    {
                        log::warn!("Manufacture: no setup for {name}: {why}");
                    }
                    match shell.host_link_model(&name, &bytes) {
                        Ok(status) => log::info!("Manufacture: machining {name}: {status}"),
                        Err(why) => log::warn!("Manufacture: {name} not taken: {why}"),
                    }
                    if setup
                        && new
                        // About this body only: the job's other parts have setups of their own.
                        && let Err(why) = tool(shell, "fit_stock", serde_json::json!({"models": [name]}))
                    {
                        log::warn!("Manufacture: the stock of {name}'s setup was not fitted: {why}");
                    }
                }
                Handover::Remove(name) => {
                    if !shell.model_names().contains(&name) {
                        continue;
                    }
                    let setup = setup_name(&name);
                    // `delete_model` refuses while an operation machines the model: those go
                    // first, one at a time, as the refusal names them.
                    let mut tries = 0;
                    loop {
                        match tool(shell, "delete_model", serde_json::json!({"name": name})) {
                            Ok(_) => {
                                log::info!("Manufacture: {name} taken out");
                                // The setup it was added in goes with it, once nothing machines in it.
                                if tool(shell, "delete_setup", serde_json::json!({"name": setup})).is_ok() {
                                    log::info!("Manufacture: {setup} taken out");
                                }
                                break;
                            }
                            Err(why) => {
                                let op = why.split_once("used by operation '").and_then(|(_, rest)| rest.split_once('\'')).map(|(op, _)| op.to_owned());
                                tries += 1;
                                match op {
                                    Some(op) if tries < 64 => {
                                        if let Err(e) = tool(shell, "delete_operation", serde_json::json!({"name": op})) {
                                            log::warn!("Manufacture: {name} stays: its operation {op} was not deleted: {e}");
                                            break;
                                        }
                                    }
                                    _ => {
                                        log::warn!("Manufacture: {name} stays: {why}");
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    /// A Craft document's row: its kind ("Study") and its name, translated; the Crafts' own
    /// placeholder for a document never saved ("Untitled") is left out.
    fn named(kind: &str, name: Option<&str>) -> String {
        let kind = solidcraft_ui_text::tr_label(kind);
        match name.map(str::trim).filter(|n| !n.is_empty() && !n.eq_ignore_ascii_case("untitled")) {
            Some(name) => format!("{kind} · {name}"),
            None => kind.to_owned(),
        }
    }

    impl Hosts {
        pub(super) fn built(&self, craft: Craft) -> bool {
            match craft {
                Craft::Manufacture => self.manufacture.is_some(),
                Craft::Electronics => self.electronics.is_some(),
                Craft::Simulate => self.simulate.is_some(),
            }
        }

        pub(super) fn close(&mut self, craft: Craft) {
            match craft {
                Craft::Manufacture => self.manufacture = None,
                Craft::Electronics => self.electronics = None,
                Craft::Simulate => self.simulate = None,
            }
        }

        /// Why `craft` could not be made, until [`Hosts::retry`].
        pub(super) fn failed(&self, craft: Craft) -> Option<&str> {
            match craft {
                Craft::Manufacture => self.manufacture_failed.as_deref(),
                Craft::Electronics | Craft::Simulate => None,
            }
        }

        pub(super) fn retry(&mut self, craft: Craft) {
            if craft == Craft::Manufacture {
                self.manufacture_failed = None;
            }
        }

        pub(super) fn take_error_handler(&mut self) -> bool {
            std::mem::take(&mut self.error_handler)
        }

        /// The File menu's rows of `craft`, once it is made.
        pub(super) fn file_rows(&self, craft: Craft) -> Option<Vec<crate::ui_kit::Item>> {
            match craft {
                Craft::Manufacture => self.manufacture.as_ref().map(|m| m.file_rows()),
                Craft::Electronics => self.electronics.as_ref().map(|e| e.file_rows()),
                Craft::Simulate => self.simulate.as_ref().map(|s| s.file_rows()),
            }
        }

        /// Whether the bar's `save`, `undo` or `redo` acts on `craft` now, once it is made.
        pub(super) fn can(&self, craft: Craft, id: &str) -> Option<bool> {
            match craft {
                Craft::Manufacture => self.manufacture.as_ref().map(|m| m.shell.host_can(Manufacture::own_id(id))),
                Craft::Electronics => self.electronics.as_ref().map(|e| e.app.host_can(id)),
                Craft::Simulate => self.simulate.as_ref().map(|s| s.can(id)),
            }
        }

        /// FieldCraft's app, made now if Simulate was not shown yet (Settings reads it).
        pub(crate) fn simulate_made(
            &mut self,
            ctx: &egui::Context,
            render: Option<&egui_wgpu::RenderState>,
        ) -> Option<&mut blueprint_crafts::sim::ModelApp> {
            if self.simulate.is_none() {
                self.error_handler = render.is_some();
                self.simulate = Some(Box::new(Simulate::new(ctx, render)));
            }
            self.simulate_app()
        }

        /// Draw `craft`'s settings in SolidCraft's Settings, making the Craft first if it was not
        /// shown yet. Why it cannot be made, when it cannot.
        pub(crate) fn settings(&mut self, craft: Craft, ui: &mut egui::Ui, render: Option<&egui_wgpu::RenderState>) -> Result<(), String> {
            let ctx = ui.ctx().clone();
            match craft {
                Craft::Manufacture => {
                    if self.manufacture.is_none() {
                        if let Some(why) = &self.manufacture_failed {
                            return Err(why.clone());
                        }
                        self.manufacture = Some(Box::new(Manufacture::new(&ctx, render)?));
                    }
                    if let Some(m) = self.manufacture.as_mut() {
                        m.shell.host_settings(ui);
                    }
                }
                Craft::Simulate => {
                    if let Some(sim) = self.simulate_made(&ctx, render) {
                        sim.host_settings(ui);
                    }
                }
                Craft::Electronics => {
                    let e = self.electronics.get_or_insert_with(|| Box::new(Electronics::new(&ctx, render)));
                    e.app.host_settings(ui);
                    e.keep_settings();
                }
            }
            Ok(())
        }

        /// Machine body `name` on Manufacture's next frame: `bytes` are its B-rep and face names
        /// as `crate::cam_link` hands them over.
        pub(crate) fn machine(&mut self, item: Handover) {
            // A body handed over again replaces the copy still waiting.
            if let Handover::Model { name, .. } = &item {
                self.machine.retain(|m| !matches!(m, Handover::Model { name: n, .. } if n == name));
            }
            self.machine.push(item);
        }

        /// Hand a waiting body to Manufacture while another workspace is shown, once Manufacture
        /// is made (it is taken on Manufacture's next frame otherwise).
        pub(crate) fn take_machine(&mut self) {
            if let Some(manufacture) = self.manufacture.as_mut()
                && self.restore[Craft::Manufacture.index()].is_none()
                && !self.machine.is_empty()
            {
                hand_over(&mut manufacture.shell, std::mem::take(&mut self.machine));
            }
        }

        /// A body waits to be handed to Manufacture.
        pub(crate) fn machine_pending(&self) -> bool {
            !self.machine.is_empty()
        }

        /// CamCraft's shell, once Manufacture is made.
        pub(crate) fn manufacture_shell(&mut self) -> Option<&mut blueprint_crafts::cam::egui_app::EmbeddedShell> {
            self.manufacture.as_mut().map(|m| &mut m.shell)
        }

        /// What PCBCraft's status bar says, once Electronics is made: its notes (each text, and
        /// whether it is an error) and the pointer's grid coordinates.
        pub(crate) fn electronics_status(&self) -> Option<(Vec<(String, bool)>, Option<String>)> {
            self.electronics.as_ref().map(|e| {
                let (notes, pointer) = e.app.host_status();
                (notes, pointer.map(str::to_owned))
            })
        }

        /// PCBCraft, once Electronics is made.
        pub(crate) fn electronics_app(&mut self) -> Option<&mut blueprint_crafts::pcb::PcbApp> {
            self.electronics.as_mut().map(|e| &mut e.app)
        }

        /// The Crafts with work their file does not hold.
        pub(crate) fn unsaved(&self) -> Vec<Craft> {
            let mut out = Vec::new();
            if self.manufacture.as_ref().is_some_and(|m| m.shell.has_unsaved_changes()) {
                out.push(Craft::Manufacture);
            }
            if self.simulate.as_ref().is_some_and(|s| s.app.session.is_dirty()) {
                out.push(Craft::Simulate);
            }
            if self.electronics.as_ref().is_some_and(|e| e.app.host_unsaved()) {
                out.push(Craft::Electronics);
            }
            out
        }

        /// Each Craft's work as text a design keeps (`crate::craft_keep`): CamCraft's project,
        /// FieldCraft's study and PCBCraft's packed project, the binary ones in base64. A Craft
        /// with nothing open is left out.
        /// Also says whether Simulate's results were left out for their size (the study is
        /// solved again when the design is opened, `crate::craft_keep`).
        pub(crate) fn kept(&self) -> Result<(Vec<(Craft, String)>, bool), String> {
            let b64 = solidcraft_engine::doc::canvas::base64_encode;
            let mut out = Vec::new();
            let mut resolve = false;
            if let Some(m) = self.manufacture.as_ref().filter(|m| !m.shell.model_names().is_empty()) {
                out.push((Craft::Manufacture, m.shell.host_project_text()?));
            } else if let Some(text) = self.restore[Craft::Manufacture.index()].clone() {
                out.push((Craft::Manufacture, text));
            }
            if let Some(s) = self.simulate.as_ref().filter(|_| self.has_work(Craft::Simulate)) {
                let session = &s.app.session;
                let plain = session.host_bytes().map_err(|e| e.to_string())?;
                let bytes = if session.has_results() {
                    // The results go in when they add up to RESULTS_KEPT: a reopened design then shows
                    // them as solved. Larger ones are solved again on opening, so files stay small.
                    let full = session.host_bytes_with_results().map_err(|e| e.to_string())?;
                    let extra = full.len().saturating_sub(plain.len());
                    log::info!("Simulate: study kept, {} KiB; its results add {} KiB", plain.len() / 1024, extra / 1024);
                    if extra <= RESULTS_KEPT {
                        full
                    } else {
                        resolve = true;
                        plain
                    }
                } else {
                    plain
                };
                out.push((Craft::Simulate, b64(&bytes)));
            } else if let Some(text) = self.restore[Craft::Simulate.index()].clone() {
                out.push((Craft::Simulate, text));
            }
            match self.electronics.as_ref().and_then(|e| e.app.host_project_bytes()) {
                Some(bytes) => out.push((Craft::Electronics, b64(&bytes?))),
                None => {
                    if let Some(text) = self.restore[Craft::Electronics.index()].clone() {
                        out.push((Craft::Electronics, text));
                    }
                }
            }
            Ok((out, resolve))
        }

        /// The design kept the Crafts' work ([`Hosts::kept`]): nothing of it is unsaved.
        pub(crate) fn mark_kept(&mut self) {
            if let Some(m) = self.manufacture.as_mut() {
                m.shell.host_mark_saved();
            }
            if let Some(s) = self.simulate.as_mut() {
                s.app.session.mark_kept();
            }
            if let Some(e) = self.electronics.as_mut() {
                e.app.host_mark_kept();
            }
        }

        /// Open `text` (as [`Hosts::kept`] gave it) in `craft` on its next frame.
        pub(crate) fn restore(&mut self, craft: Craft, text: String) {
            self.restore[craft.index()] = Some(text);
            if craft == Craft::Manufacture {
                self.machine.clear();
            }
        }

        /// `craft` has work open, or work on its way: SolidCraft's page stands in for its start
        /// page otherwise.
        pub(crate) fn has_work(&self, craft: Craft) -> bool {
            if self.queued.iter().any(|(c, _)| *c == craft) || self.restore[craft.index()].is_some() {
                return true;
            }
            match craft {
                Craft::Manufacture => {
                    !self.machine.is_empty() || self.manufacture.as_ref().is_some_and(|m| !m.shell.model_names().is_empty())
                }
                Craft::Electronics => self.electronics.as_ref().is_some_and(|e| !e.app.host_at_home()),
                Craft::Simulate => self.simulate.as_ref().is_some_and(|s| {
                    let session = &s.app.session;
                    session.design.is_some()
                        || !session.surfaces.is_empty()
                        || !session.model.nodes().is_empty()
                        || !session.model.sets().is_empty()
                        || session.sources.link.is_some()
                }),
            }
        }

        pub(crate) fn queue(&mut self, craft: Craft, id: &str) {
            self.queued.push((craft, id.to_owned()));
        }

        /// Manufacture's ribbon, once CamCraft is made; the other Crafts draw their own.
        pub(super) fn ribbon(&self, craft: Craft) -> Option<blueprint_crafts::cam::egui_app::HostRibbon> {
            match craft {
                Craft::Manufacture => self.manufacture.as_ref().map(|m| m.shell.host_ribbon()),
                Craft::Electronics | Craft::Simulate => None,
            }
        }

        /// Where the Craft left its workspace card empty for SolidCraft's switcher last frame.
        pub(super) fn switcher_slot(&self, craft: Craft) -> Option<egui::Rect> {
            match craft {
                Craft::Manufacture => None,
                Craft::Electronics => self.electronics.as_ref().and_then(|e| e.app.host_switcher_rect()),
                Craft::Simulate => self.simulate.as_ref().and_then(|s| s.app.host.workspace),
            }
        }

        /// Where the Craft left room for SolidCraft's command search last frame.
        pub(super) fn search_slot(&self, craft: Craft) -> Option<egui::Rect> {
            match craft {
                Craft::Simulate => self.simulate.as_ref().and_then(|s| s.app.host.search),
                Craft::Manufacture | Craft::Electronics => None,
            }
        }

        /// A Craft's modes: id, name, whether shown now.
        pub(super) fn modes(&self, craft: Craft) -> Vec<(String, String, bool)> {
            match craft {
                Craft::Manufacture => self
                    .manufacture
                    .as_ref()
                    .map(|m| m.shell.host_ribbon().modes.into_iter().map(|t| (t.id, t.label, t.active)).collect())
                    .unwrap_or_default(),
                Craft::Electronics => self
                    .electronics
                    .as_ref()
                    .map(|e| e.app.host_workspaces().into_iter().filter(|w| !w.planned).map(|w| (w.id.to_owned(), w.title.to_owned(), w.current)).collect())
                    .unwrap_or_default(),
                Craft::Simulate => {
                    let shown = self.simulate.as_ref().map(|s| s.app.ui.workspace);
                    blueprint_crafts::sim_core::engine::catalogue::Workspace::ALL
                        .into_iter()
                        .map(|w| (w.label().to_lowercase(), w.label().to_owned(), shown == Some(w)))
                        .collect()
                }
            }
        }

        /// The Crafts' open work, for the design's browser.
        pub(crate) fn documents(&self) -> Vec<(Craft, String, &'static str)> {
            let mut out = Vec::new();
            if let Some(m) = self.manufacture.as_ref() {
                out.push((Craft::Manufacture, {
                    let name = m.shell.document_name();
                    named("CAM setup", name.as_deref())
                }, "cam"));
            }
            if let Some(e) = self.electronics.as_ref().filter(|e| !e.app.host_at_home()) {
                out.push((Craft::Electronics, named("Board", e.app.host_document_name().as_deref()), "settings_plug"));
            }
            // A Craft made only for its settings has no study to list.
            if let Some(s) = self.simulate.as_ref().filter(|_| self.has_work(Craft::Simulate)) {
                let name = s.app.model_name();
                out.push((Craft::Simulate, named("Study", Some(name.as_str())), "curvature_map"));
            }
            out
        }

        /// The models in Manufacture's document, once CamCraft is made.
        #[cfg(test)]
        pub(super) fn manufacture_models(&self) -> Vec<String> {
            self.manufacture.as_ref().map(|m| m.shell.model_names()).unwrap_or_default()
        }

        /// Whether `craft` is drawn without its own app bar, once it is made.
        #[cfg(test)]
        pub(super) fn embedded(&self, craft: Craft) -> Option<bool> {
            match craft {
                Craft::Manufacture => None,
                Craft::Electronics => self.electronics.as_ref().map(|e| e.app.embedded()),
                Craft::Simulate => self.simulate.as_ref().map(|s| s.app.embedded),
            }
        }

        #[cfg(test)]
        pub(super) fn simulate(&mut self) -> Option<&mut blueprint_crafts::sim::ModelApp> {
            self.simulate_app()
        }

        /// FieldCraft's app, once Simulate was shown: the live link hands it bodies.
        pub(crate) fn simulate_app(&mut self) -> Option<&mut blueprint_crafts::sim::ModelApp> {
            self.simulate.as_mut().map(|s| &mut s.app)
        }

        pub(crate) fn simulate_ref(&self) -> Option<&blueprint_crafts::sim::ModelApp> {
            self.simulate.as_ref().map(|s| &s.app)
        }

        /// Open the file chooser a Craft asked for in its frame, with SolidCraft's services.
        pub(super) fn answer_chooser(&mut self, services: &crate::Services, ctx: &egui::Context) {
            if let Some(simulate) = self.simulate.as_mut() {
                simulate.chooser.answer(services, ctx);
            }
        }

        pub(super) fn draw(&mut self, craft: Craft, ui: &mut egui::Ui, render: Option<&egui_wgpu::RenderState>, document: &str) {
            let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.queued).into_iter().partition(|(queued, _)| *queued == craft);
            self.queued = rest;
            let queued: Vec<String> = mine.into_iter().map(|(_, id)| id).collect();
            match craft {
                Craft::Manufacture => {
                    if self.manufacture.is_none() && self.manufacture_failed.is_none() {
                        match Manufacture::new(ui.ctx(), render) {
                            Ok(made) => self.manufacture = Some(Box::new(made)),
                            Err(reason) => {
                                log::warn!("Manufacture: CamCraft could not be made: {reason}");
                                self.manufacture_failed = Some(reason);
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                    if let Some(manufacture) = self.manufacture.as_mut() {
                        if let Some(text) = self.restore[Craft::Manufacture.index()].take() {
                            manufacture.shell.host_open_project_text("CAM setup", &text);
                            log::info!("Manufacture: {}", manufacture.shell.status());
                            ui.ctx().request_repaint();
                        }
                        if !self.machine.is_empty() {
                            hand_over(&mut manufacture.shell, std::mem::take(&mut self.machine));
                            ui.ctx().request_repaint();
                        }
                        for id in &queued {
                            manufacture.run(id);
                        }
                        if !queued.is_empty() {
                            ui.ctx().request_repaint();
                        }
                        manufacture.ui(ui);
                    }
                }
                Craft::Electronics => {
                    let electronics = self.electronics.get_or_insert_with(|| Box::new(Electronics::new(ui.ctx(), render)));
                    if let Some(text) = self.restore[Craft::Electronics.index()].take() {
                        let opened = solidcraft_engine::doc::canvas::base64_decode(&text)
                            .ok_or_else(|| "not base64".to_owned())
                            .and_then(|bytes| electronics.app.host_open_project_bytes(&bytes));
                        if let Err(why) = opened {
                            log::warn!("Electronics: the design's board did not open: {why}");
                        }
                        ui.ctx().request_repaint();
                    }
                    for id in &queued {
                        if let Some(mode) = id.strip_prefix("mode:") {
                            electronics.app.enter_host_workspace(ui.ctx(), mode);
                        } else if let Some(command) = id.strip_prefix("cmd:") {
                            electronics.app.run_host_command(command, ui.ctx());
                        } else {
                            electronics.app.run_host_action(id, ui.ctx());
                        }
                    }
                    electronics.ui(ui);
                }
                Craft::Simulate => {
                    let simulate = self.simulate.get_or_insert_with(|| {
                        self.error_handler = render.is_some();
                        Box::new(Simulate::new(ui.ctx(), render))
                    });
                    simulate.app.host.document = Some(document.to_owned());
                    if let Some(text) = self.restore[Craft::Simulate.index()].take() {
                        let opened = solidcraft_engine::doc::canvas::base64_decode(&text)
                            .ok_or_else(|| "not base64".to_owned())
                            .and_then(|bytes| simulate.app.session.host_load(&bytes).map_err(|e| e.to_string()));
                        if let Err(why) = opened {
                            log::warn!("Simulate: the design's study did not open: {why}");
                        }
                        ui.ctx().request_repaint();
                    }
                    for id in &queued {
                        simulate.run(id);
                        ui.ctx().request_repaint();
                    }
                    simulate.ui(ui);
                }
            }
        }
    }

    /// The most Simulate's results may add to the design's file (bytes, before base64): more,
    /// and the study is kept without them and solved again when the design is opened. A solve is
    /// quick next to the file it would take: the 7,456-element study of the end-to-end part has
    /// 2.9 MB of results (the design's file 1.85 MB with them, 0.34 MB without) and solves in
    /// 0.3 s.
    const RESULTS_KEPT: usize = 1 << 20;

    /// CamCraft: its embedded shell (`camcraft-ui`), on the window's device. It draws its 3D view
    /// into a texture of its own and submits that pass before the window paints.
    struct Manufacture {
        shell: blueprint_crafts::cam::egui_app::EmbeddedShell,
    }

    impl Manufacture {
        fn new(ctx: &egui::Context, render: Option<&egui_wgpu::RenderState>) -> Result<Manufacture, String> {
            let render = render.ok_or_else(|| tr!("ui.craft_workspace.camcraft_no_gpu").to_owned())?;
            let mut shell = blueprint_crafts::cam::egui_app::EmbeddedShell::new(render, ctx)?;
            // Its menu bar and ribbon are SolidCraft's File menu and ribbon row.
            shell.set_host_chrome(true);
            // Its settings and recent files are kept in SolidCraft's settings folder.
            if let Some(dir) = crate::craft_settings::dir(Craft::Manufacture) {
                shell.host_settings_dir(&dir);
            }
            log::info!("Manufacture: CamCraft made");
            Ok(Manufacture { shell })
        }

        /// CamCraft's id for the bar's `save`, `undo` and `redo`; any other id is CamCraft's.
        fn own_id(id: &str) -> &str {
            match id {
                "save" => "file.save",
                "undo" => "edit.undo",
                "redo" => "edit.redo",
                other => other,
            }
        }

        /// CamCraft's File menu as SolidCraft's File menu rows.
        fn file_rows(&self) -> Vec<crate::ui_kit::Item> {
            self.shell
                .host_file_rows()
                .into_iter()
                .map(|row| match row {
                    Some(c) => super::menu_row(&c.id, &c.label, &c.shortcut, c.icon, c.enabled),
                    None => crate::ui_kit::Item::sep(),
                })
                .collect()
        }

        /// Run a queued row, bar button, command (`cmd:`) or machine mode (`mode:`).
        fn run(&mut self, id: &str) {
            let own = if let Some(command) = id.strip_prefix("cmd:") {
                command.to_owned()
            } else if let Some(mode) = id.strip_prefix("mode:") {
                if mode.starts_with("mode.") { mode.to_owned() } else { format!("mode.{mode}") }
            } else {
                Self::own_id(id).to_owned()
            };
            self.shell.run_host(&own);
        }

        fn ui(&mut self, ui: &mut egui::Ui) {
            self.shell.ui(ui);
        }
    }

    /// PCBCraft: its `eframe::App`, drawn with a frame of its own that has the window's device
    /// and no storage (its settings last the session).
    struct Electronics {
        app: blueprint_crafts::pcb::PcbApp,
        frame: eframe::Frame,
        /// The file its settings are kept in, and their text as last written.
        settings: Option<std::path::PathBuf>,
        kept: String,
    }

    impl Electronics {
        fn new(ctx: &egui::Context, render: Option<&egui_wgpu::RenderState>) -> Electronics {
            let mut creation = eframe::CreationContext::_new_kittest(ctx.clone());
            creation.wgpu_render_state = render.cloned();
            let mut app = blueprint_crafts::pcb::PcbApp::new(&creation);
            // SolidCraft's bar is the window's: PCBCraft's File menu and buttons are in it.
            app.set_embedded(true);
            // Its own icons beside SolidCraft's, which the window installed first.
            solidcraft_ui_kit::icons::add_fallback(blueprint_crafts::pcb::icon_set());
            let mut frame = eframe::Frame::_new_kittest();
            frame.wgpu_render_state = render.cloned();
            // Its settings are kept in SolidCraft's settings folder, written when they change.
            let settings = crate::craft_settings::dir(Craft::Electronics).map(|dir| dir.join("preferences.json"));
            if let Some(text) = settings.as_ref().and_then(|file| std::fs::read_to_string(file).ok()) {
                app.set_host_preferences_json(&text);
            }
            let kept = app.host_preferences_json();
            log::info!("Electronics: PCBCraft made");
            Electronics { app, frame, settings, kept }
        }

        /// Write the settings to SolidCraft's settings folder when they changed.
        fn keep_settings(&mut self) {
            let Some(file) = self.settings.as_ref() else { return };
            let now = self.app.host_preferences_json();
            if now != self.kept {
                if let Err(e) = std::fs::write(file, &now) {
                    log::warn!("{}: {e}", file.display());
                }
                self.kept = now;
            }
        }

        /// PCBCraft's File menu, Home, Preferences and Help, as SolidCraft's File menu rows.
        fn file_rows(&self) -> Vec<crate::ui_kit::Item> {
            fn item(row: blueprint_crafts::pcb::HostMenuRow) -> crate::ui_kit::Item {
                if row.id == "-" {
                    return crate::ui_kit::Item::sep();
                }
                if row.children.is_empty() {
                    return super::menu_row(&row.id, &row.label, row.shortcut, row.icon, row.enabled);
                }
                let children = row.children.into_iter().map(item).collect();
                crate::ui_kit::Item::submenu(&format!("{}{}", super::ROW, row.id), &row.label, row.icon, children)
            }
            self.app.host_file_rows().into_iter().map(item).collect()
        }

        fn ui(&mut self, ui: &mut egui::Ui) {
            eframe::App::ui(&mut self.app, ui, &mut self.frame);
            self.keep_settings();
        }
    }

    /// FieldCraft: its `ModelApp`, which needs no eframe frame, on the window's device.
    struct Simulate {
        app: blueprint_crafts::sim::ModelApp,
        /// Its file choosers, which SolidCraft opens.
        chooser: Chooser,
    }

    impl Simulate {
        fn new(ctx: &egui::Context, render: Option<&egui_wgpu::RenderState>) -> Simulate {
            // FieldCraft's words and icons beside SolidCraft's, which the window installed first.
            solidcraft_ui_text::add_fallback(blueprint_crafts::sim::theme::catalogs());
            solidcraft_ui_kit::icons::add_fallback(&blueprint_crafts::sim::icons::SET);
            // Its settings are kept in SolidCraft's settings folder (`crate::craft_settings`).
            let services = blueprint_crafts::sim::files::Services {
                prefs: crate::craft_settings::dir(Craft::Simulate)
                    .map(|dir| blueprint_crafts::sim::files::PrefsStore::file(dir.join("prefs.json"))),
                ..Default::default()
            };
            let mut app = blueprint_crafts::sim::ModelApp::new(Default::default()).with_services(services);
            // SolidCraft's bar is the window's: FieldCraft's File menu and buttons are in it.
            app.embedded = true;
            // Its workspace switcher and search box are SolidCraft's.
            app.host.chrome = true;
            let chooser = Chooser::default();
            app.services.pick_file = Some(chooser.service());
            // The window's pass has no depth buffer: FieldCraft draws its model offscreen, with
            // one of its own, as SolidCraft's viewport does.
            if let Some(rs) = render {
                app.set_wgpu_offscreen(rs, ctx);
            }
            log::info!("Simulate: FieldCraft made");
            Simulate { app, chooser }
        }

        /// FieldCraft's File menu, Settings and Help, as SolidCraft's File menu
        /// rows: what its app bar offered.
        fn file_rows(&self) -> Vec<crate::ui_kit::Item> {
            use crate::ui_kit::Item;
            let row = super::menu_row;
            let app = &self.app;
            let mut rows = vec![
                row("file.new", "New", "Ctrl+N", "new", true),
                row("file.open", "Open…", "Ctrl+O", "open", true),
                row("file.sample", "Samples…", "", "open", true),
            ];
            if !app.recent.paths.is_empty() {
                let recent = app.recent.paths.iter().take(6).enumerate();
                let recent = recent.map(|(i, path)| row(&format!("file.recent.{i}"), &blueprint_crafts::sim::files::file_name(path), "", "open", true));
                rows.push(Item::submenu(&format!("{}file.recent", super::ROW), "Open Recent", "open", recent.collect()));
            }
            let geometry = app.session.design.is_some() || !app.session.surfaces.is_empty();
            rows.extend([
                Item::sep(),
                row("file.save", "Save", "Ctrl+S", "save", true),
                row("file.save_as", "Save As…", "Ctrl+Shift+S", "save", true),
                row("file.save_packed", "Save With Geometry Embedded…", "", "save", geometry),
                Item::sep(),
                row("deck.read", "Read Deck…", "", "import", true),
                Item::submenu(&format!("{}deck.write", super::ROW), "Write Deck", "export", Self::deck_rows()),
                row("file.script", "Run Script…", "", "open", true),
                row("file.recover", "Recover…", "", "restore", true),
                Item::sep(),
                row("settings", "Simulate Settings…", "", "settings", true),
            ]);
            let mut help = vec![row("help.report_bug", "Report a Bug…", "", "bug_report", true)];
            help.push(row("help.crash_reports", "Crash Reports…", "", "help", true));
            rows.push(Item::submenu(&format!("{}help", super::ROW), "Simulate Help", "help", help));
            rows
        }

        /// FieldCraft's deck writers (its catalogue's deck entries), as rows of File > Write Deck.
        fn deck_rows() -> Vec<crate::ui_kit::Item> {
            use blueprint_crafts::sim_core::engine::catalogue::{CATALOGUE, Status};
            CATALOGUE
                .iter()
                .filter(|c| matches!(c.status, Status::Deck { .. }) && c.command().is_some())
                .map(|c| super::menu_row(&format!("deck.write.{}", c.id), c.label, "", "export", true))
                .collect()
        }

        /// Whether the bar's `save`, `undo` or `redo` would act now, as FieldCraft's bar has them.
        fn can(&self, id: &str) -> bool {
            let (undo, redo) = self.app.session.undo_depth();
            let idle = self.app.busy().is_none();
            match id {
                "save" => idle,
                "undo" => idle && undo > 0,
                "redo" => idle && redo > 0,
                _ => false,
            }
        }

        /// Run a row of [`Self::file_rows`], or the bar's `save`, `undo` or `redo`, as FieldCraft's
        /// bar and File menu do.
        fn run(&mut self, id: &str) {
            use blueprint_crafts::sim::files::Prompt;
            let app = &mut self.app;
            if let Some(path) = id.strip_prefix("file.recent.").and_then(|i| i.parse::<usize>().ok()).and_then(|i| app.recent.paths.get(i).cloned()) {
                app.open_path(&path);
                return;
            }
            if let Some(command) = id.strip_prefix("cmd:").or_else(|| id.strip_prefix("deck.write.")) {
                if let Err(e) = app.start(command) {
                    log::info!("Simulate: {command}: {e}");
                }
                return;
            }
            if let Some(mode) = id.strip_prefix("mode:") {
                if let Some(w) = blueprint_crafts::sim_core::engine::catalogue::Workspace::ALL.into_iter().find(|w| w.label().eq_ignore_ascii_case(mode)) {
                    app.ui.select_workspace(w);
                }
                return;
            }
            match id {
                "start" => app.open_start(),
                "file.new" => app.new_model(),
                "file.open" => app.open_dialog(None),
                "file.sample" => app.prompt = Some(Prompt::Samples),
                "file.save" | "save" => drop(app.save()),
                "file.save_as" => drop(app.save_as()),
                "file.save_packed" => drop(app.save_packed()),
                "deck.read" => drop(app.start("deck.read")),
                "file.script" => app.run_script_dialog(),
                "file.recover" => app.prompt = Some(Prompt::Recover),
                "settings" => app.open_settings(),
                "help.report_bug" => app.report_bug(None),
                "help.check_updates" => app.check_for_updates(),
                "help.reinstall" => app.reinstall(),
                "help.crash_reports" => app.open_crash_reports(),
                "undo" | "redo" => drop(app.run(&format!("edit.{id}"), serde_json::json!({}))),
                _ => {}
            }
        }

        fn ui(&mut self, ui: &mut egui::Ui) {
            // FieldCrafts light or dark theme follows the windows: its own switch was on its bar.
            self.app.ui.dark = solidcraft_theme::is_dark();
            // No History bar: the title bar's Undo and Redo step through the study.
            self.app.ui.show_timeline = false;
            self.app.logic(ui.ctx());
            self.app.ui(ui);
        }
    }

    /// The Crafts' commands for SolidCraft's command search ([`super::command_rows`]): their
    /// strings are made once and kept for the window's life.
    pub(super) fn command_rows() -> Vec<crate::shortcut_box::Row> {
        fn keep(s: String) -> &'static str {
            Box::leak(s.into_boxed_str())
        }
        let mut rows = Vec::new();
        let simulate = solidcraft_ui_text::tr_label("Simulate");
        for c in blueprint_crafts::sim_core::engine::catalogue::CATALOGUE.iter().filter(|c| c.command().is_some()) {
            rows.push((keep(format!("sim.{}", c.id)), c.label, Craft::Simulate.icon(), Some((simulate, c.panel))));
        }
        let manufacture = solidcraft_ui_text::tr_label("Manufacture");
        for (c, place) in blueprint_crafts::cam::egui_app::EmbeddedShell::host_commands(None) {
            rows.push((keep(format!("cam.{}", c.id)), keep(c.label), c.icon, Some((manufacture, place))));
        }
        let electronics = solidcraft_ui_text::tr_label("Electronics");
        for (id, title) in blueprint_crafts::pcb::PcbApp::host_commands() {
            rows.push((keep(format!("pcb.{id}")), title, Craft::Electronics.icon(), Some((electronics, ""))));
        }
        rows
    }

    /// FieldCraft's file chooser service, answered by SolidCraft's: FieldCraft asks during its
    /// frame ([`Chooser::service`]); the window opens SolidCraft's chooser for it after the frame
    /// ([`Chooser::answer`]), the same native dialog the design's Open and Save use, and
    /// FieldCraft's future then waits on that one.
    #[derive(Clone, Default)]
    struct Chooser(std::rc::Rc<std::cell::RefCell<Asked>>);

    #[derive(Default)]
    struct Asked {
        /// What FieldCraft asked for, until the window opens it.
        request: Option<blueprint_crafts::sim::FilePicker>,
        /// SolidCraft's chooser for it, once open.
        answer: Option<crate::FilePickerFuture>,
    }

    impl Chooser {
        /// FieldCraft's `pick_file`: each request replaces any earlier one not yet answered.
        fn service(&self) -> blueprint_crafts::sim::files::PickFile {
            let asked = self.0.clone();
            Box::new(move |request| {
                *asked.borrow_mut() = Asked { request: Some(request), answer: None };
                let asked = asked.clone();
                Box::pin(std::future::poll_fn(move |cx| match asked.borrow_mut().answer.as_mut() {
                    Some(answer) => answer.as_mut().poll(cx),
                    None => std::task::Poll::Pending,
                }))
            })
        }

        /// Open SolidCraft's chooser for a request; with none to open, the answer is a cancel.
        fn answer(&self, services: &crate::Services, ctx: &egui::Context) {
            use blueprint_crafts::sim::FilePicker;
            let Some(request) = self.0.borrow_mut().request.take() else { return };
            let extensions = |filters: &[blueprint_crafts::sim::Filter]| -> Vec<String> {
                let mut all: Vec<String> = filters.iter().flat_map(|f| f.extensions.iter().map(|e| e.to_ascii_lowercase())).collect();
                all.dedup();
                all
            };
            // AppKit can return no panel, which its binding turns into a panic: a cancel.
            let opened = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match &request {
                FilePicker::Open { filters } => {
                    let all = extensions(filters);
                    let all: Vec<&str> = all.iter().map(String::as_str).collect();
                    let label = filters.first().map_or("FieldCraft", |f| f.name);
                    services.pick_file.as_ref().map(|pick| pick(label, &all))
                }
                FilePicker::Save { name, filters } => {
                    let all = extensions(filters);
                    let all: Vec<&str> = all.iter().map(String::as_str).collect();
                    services.pick_save.as_ref().map(|pick| pick(name, &all))
                }
            }));
            let answer: crate::FilePickerFuture = opened.ok().flatten().unwrap_or_else(|| Box::pin(std::future::ready(None)));
            self.0.borrow_mut().answer = Some(answer);
            ctx.request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_craft_has_its_id_action_and_icon() {
        for craft in Craft::ALL {
            assert_eq!(Craft::from_id(craft.id()), Some(craft));
            assert_eq!(craft.action(), format!("ui.workspace.{}", craft.id()));
            assert_ne!(crate::icon_svg::resolve(craft.icon()).master, crate::icon_svg::PLACEHOLDER, "{} has an icon", craft.id());
        }
        assert_eq!(Craft::from_id("design"), None);
    }

    /// BluePrint Edition: FieldCraft is drawn without its own app bar. SolidCraft's File menu has
    /// FieldCraft's rows in place of the design's and runs them, its Open asks SolidCraft's file
    /// chooser, and the bar's Undo acts on FieldCraft's model. FieldCraft's own words and icons
    /// read as text and artwork, not as their ids and the placeholder.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn simulate_has_one_app_bar_and_fieldcrafts_words_and_icons() {
        use serde_json::json;
        let mut h = crate::scenario::Harness::new();
        let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = asked.clone();
        h.app.services.pick_file = Some(Box::new(move |label: &str, extensions: &[&str]| {
            seen.borrow_mut().push((label.to_owned(), extensions.iter().map(|e| (*e).to_owned()).collect::<Vec<_>>()));
            Box::pin(std::future::ready(None))
        }));
        h.call("ui.workspace", json!({"workspace": "simulate"}));
        h.frames(2);
        // No body and no study: SolidCraft's page, not FieldCraft's start page.
        assert!(h.widget(tr!("ui.craft_start.simulate_none")).is_some(), "SolidCraft's page");
        let open = h.widget(tr!("ui.craft_start.open_study")).expect("Open Study on the page");
        h.call("ui.click", json!({"x": open[0], "y": open[1]}));
        h.frames(3);
        assert_eq!(asked.borrow().len(), 1, "the page's Open Study opened SolidCraft's chooser");
        assert_eq!(app_hosts(&mut h.app).embedded(Craft::Simulate), Some(true));
        // Every message FieldCraft names reads as its text, in SolidCraft's window.
        let english = blueprint_crafts::sim::theme::catalogs().iter().find(|c| c.id == "en").expect("FieldCraft's English");
        let raw: Vec<_> = english.messages().iter().filter(|(id, text)| *id != *text && solidcraft_ui_text::tr_by_id(id) == id.as_str()).collect();
        assert!(raw.is_empty(), "{} of FieldCraft's ids read as themselves: {raw:?}", raw.len());
        for id in ["panel.browser", "links.donate_label"] {
            assert_ne!(solidcraft_ui_text::tr_by_id(id), id);
        }
        for icon in ["mesh.tet.generate", "ui.home", "file.open"] {
            assert!(!solidcraft_ui_kit::icons::resolve(icon).placeholder, "FieldCraft's {icon} has artwork");
        }
        // The File menu: FieldCraft's rows, then the window's Preferences and Quit.
        let menu = crate::toolbar::file_rows(&h.app);
        let ids: Vec<_> = menu.iter().map(|row| row.id.as_str()).collect();
        for id in ["craft:file.new", "craft:file.open", "craft:file.save", "craft:file.save_as", "craft:settings", "craft:help", "settings", "quit"]
        {
            assert!(ids.contains(&id), "{id} in {ids:?}");
        }
        assert!(!ids.contains(&"craft:start"), "no Craft start page: {ids:?}");
        assert!(!ids.contains(&"new_drawing"), "the design's rows give way: {ids:?}");
        // Open asks SolidCraft's chooser, as the design's Open does.
        crate::toolbar::run_file_row(&mut h.app, "craft:file.open");
        h.frames(3);
        assert_eq!(asked.borrow().len(), 2, "FieldCraft's Open opened SolidCraft's chooser once more");
        assert!(!asked.borrow()[1].1.is_empty(), "with FieldCraft's file types");
        // Undo and Redo on SolidCraft's bar act on FieldCraft's model.
        assert_eq!(bar_action(&h.app, "undo"), Some(false), "nothing to undo yet");
        app_hosts(&mut h.app).simulate().unwrap().run("mesh.node.add", json!({"label": 99, "xyz": [0, 0, 0]})).unwrap();
        assert_eq!(bar_action(&h.app, "undo"), Some(true));
        assert!(run_bar_action(&mut h.app, "undo"));
        h.frames(2);
        let simulate = app_hosts(&mut h.app).simulate().unwrap();
        assert_eq!(simulate.session.undo_depth().0, 0, "undone");
        assert_eq!(bar_action(&h.app, "redo"), Some(true));
        // Leaving for Design gives the bar and the menu back to the design.
        h.call("ui.workspace", json!({"workspace": "design"}));
        assert_eq!(bar_action(&h.app, "undo"), None);
        assert!(crate::toolbar::file_rows(&h.app).iter().any(|row| row.id == "new_drawing"));
    }

    /// BluePrint Edition: PCBCraft is drawn without its own app bar; its File menu, Home,
    /// Preferences and Help are SolidCraft's File menu's rows, and its zoom icons draw.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn electronics_has_one_app_bar_and_pcbcrafts_menu_and_icons() {
        let mut h = crate::scenario::Harness::new();
        h.call("ui.workspace", serde_json::json!({"workspace": "electronics"}));
        h.frames(2);
        // No board yet: SolidCraft's page, not PCBCraft's start page.
        assert!(h.widget(tr!("ui.craft_start.board")).is_some(), "SolidCraft's page");
        assert!(h.widget("Recent projects").is_none(), "not PCBCraft's start page");
        let new_board = h.widget(tr!("ui.craft_start.new_schematic")).expect("New Schematic on the page");
        h.call("ui.click", serde_json::json!({"x": new_board[0], "y": new_board[1]}));
        h.frames(3);
        assert_eq!(app_hosts(&mut h.app).embedded(Craft::Electronics), Some(true));
        assert!(h.widget(tr!("ui.craft_start.board")).is_none(), "the schematic, past the page");
        let ids: Vec<_> = crate::toolbar::file_rows(&h.app).into_iter().map(|row| row.id).collect();
        for id in ["craft:project.new", "craft:open", "craft:save", "craft:save_as", "craft:preferences", "craft:help", "quit"] {
            assert!(ids.iter().any(|each| each == id), "{id} in {ids:?}");
        }
        assert!(!ids.iter().any(|each| each == "craft:home"), "no Craft start page: {ids:?}");
        for icon in ["zoom_in", "zoom_out", "zoom_selection"] {
            assert!(!solidcraft_ui_kit::icons::resolve(icon).placeholder, "PCBCraft's {icon} has artwork");
        }
        assert_eq!(bar_action(&h.app, "save"), Some(true), "the new project can be saved");
        // Its unsaved work is the design's: Quit and Close ask about it by name.
        let unsaved = crate::craft_keep::unsaved_for(&h.app, &h.app.session);
        assert!(unsaved.iter().any(|line| line.starts_with("Electronics")), "{unsaved:?}");
        // Saved, the board is in the design's file and nothing is unsaved; opened again in
        // another window, the board comes back in Electronics.
        let dir = std::env::temp_dir().join(format!("solidcraft-craft-keep-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("board.sc").to_string_lossy().into_owned();
        h.call("ui.workspace", serde_json::json!({"workspace": "design"}));
        let saved = h.call("engine.execute", serde_json::json!({"command": "file.save", "params": {"path": path}}));
        assert_eq!(saved["ok"], true, "{saved}");
        assert!(h.app.session.doc.metadata.get(crate::craft_keep::KEY).is_some_and(|v| v.get("electronics").is_some()));
        assert!(crate::craft_keep::unsaved_for(&h.app, &h.app.session).is_empty(), "kept with the design");
        let mut again = crate::scenario::Harness::new();
        again.app.run("doc.open", serde_json::json!({"path": path})).unwrap();
        again.call("ui.workspace", serde_json::json!({"workspace": "electronics"}));
        again.frames(3);
        assert!(again.widget(tr!("ui.craft_start.board")).is_none(), "the design's board, not the page");
        assert!(app_hosts(&mut again.app).has_work(Craft::Electronics));
        assert!(crate::craft_keep::unsaved_for(&again.app, &again.app.session).is_empty(), "as it was saved");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// BluePrint Edition: Electronics draws in SolidCraft's light or dark look, whatever PCBCraft's
    /// own preference says, and leaves the window's interface scale alone.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn electronics_follows_the_windows_theme_and_scale() {
        let mut h = crate::scenario::Harness::new();
        for (theme, dark) in [("light", false), ("dark", true)] {
            let set = h.call("ui.prefs", serde_json::json!({"theme": theme, "button": "ok"}));
            assert_eq!(set["ok"], true, "{set}");
            h.frames(2);
            let zoom = h.ctx.zoom_factor();
            h.call("ui.workspace", serde_json::json!({"workspace": "electronics"}));
            h.frames(2);
            if let Some(new_board) = h.widget(tr!("ui.craft_start.new_schematic")) {
                h.call("ui.click", serde_json::json!({"x": new_board[0], "y": new_board[1]}));
                h.frames(3);
            }
            let pcb = app_hosts(&mut h.app).electronics_app().expect("Electronics is made");
            assert_eq!(pcb.host_look_dark(), dark, "PCBCraft draws the {theme} look");
            assert_eq!(solidcraft_theme::is_dark(), dark, "the window stays {theme}");
            assert_eq!(h.ctx.zoom_factor(), zoom, "the window's scale is the window's");
            h.call("ui.workspace", serde_json::json!({"workspace": "design"}));
            h.frames(1);
        }
    }

    /// BluePrint Edition, one app: SolidCraft's command search finds the Crafts' commands from
    /// Design and picking one shows its workspace; a Craft's modes are the switcher menu's
    /// sub-rows and its caption; its work is a row under the design in the browser; no Craft's
    /// name is on its File rows.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn crafts_share_the_search_the_switcher_and_the_tree() {
        let mut h = crate::scenario::Harness::new();
        // A body sent to Simulate, so there is a study to list under the design.
        h.app.run("solid.box", serde_json::json!({"length": 10, "width": 10, "height": 10, "body_name": "Block"})).unwrap();
        h.frames(2);
        let sent = h.call("engine.execute", serde_json::json!({"command": "craft.send_to", "params": {"to": "simulate", "body": "Block"}}));
        assert_eq!(sent["ok"], true, "{sent}");
        h.call("ui.workspace", serde_json::json!({"workspace": "design"}));
        h.frames(2);
        assert!(command_rows().iter().any(|r| r.0.starts_with("sim.")), "Simulate's commands");
        assert!(command_rows().iter().any(|r| r.0.starts_with("cam.")), "Manufacture's commands");
        assert!(command_rows().iter().any(|r| r.0.starts_with("pcb.")), "Electronics' commands");
        let rows = crate::shortcut_box::search(&h.app, "mesh");
        let sim = rows.iter().find(|r| r.0.starts_with("sim.")).expect("Design's search finds a Simulate command");
        assert!(crate::shortcut_box::search(&h.app, "cam.file.save").iter().any(|r| r.0 == "cam.file.save"));
        assert!(run_command(&mut h.app, sim.0), "a Craft's command");
        h.frames(3);
        assert_eq!(active(&h.app), Some(Craft::Simulate), "picking it shows Simulate");
        // FieldCraft's own workspaces (Mesh, Model, Results since upstream 27a0119329).
        let workspaces = blueprint_crafts::sim_core::engine::catalogue::Workspace::ALL;
        let labels: Vec<_> = modes(&h.app, Craft::Simulate).into_iter().map(|(_, label, _)| label).collect();
        assert_eq!(labels, workspaces.map(|w| w.label().to_owned()).to_vec(), "one mode per FieldCraft workspace");
        enter_mode(&mut h.app, Craft::Simulate, "results").unwrap();
        h.frames(3);
        assert_eq!(mode_label(&h.app).as_deref(), Some("Results"), "the switcher's caption is the mode");
        let menu = crate::toolbar::file_rows(&h.app);
        let labels: Vec<_> = menu.iter().map(|row| row.label.clone()).collect();
        assert!(labels.iter().all(|l| !l.contains("FieldCraft")), "no Craft's name on the File rows: {labels:?}");
        h.call("ui.workspace", serde_json::json!({"workspace": "design"}));
        h.frames(2);
        assert!(documents(&h.app).iter().any(|(craft, ..)| *craft == Craft::Simulate), "the study is under the design");
    }

    /// BluePrint Edition: with the window's GPU, CamCraft is made the first time Manufacture is
    /// drawn and shows its own interface, not the empty state; it is kept, with its document,
    /// when the workspace is left and shown again when it is entered again.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn manufacture_is_made_on_first_entry_and_kept() {
        use egui_wgpu::wgpu;
        let Some((adapter, device, queue)) = crate::gpu::offscreen_device() else {
            eprintln!("manufacture_is_made_on_first_entry_and_kept: no offscreen GPU, skipped");
            return;
        };
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let renderer = egui_wgpu::Renderer::new(&device, format, egui_wgpu::RendererOptions::default());
        let render = egui_wgpu::RenderState {
            adapter,
            available_adapters: Vec::new(),
            instance: wgpu::Instance::default(),
            device,
            queue,
            target_format: format,
            renderer: std::sync::Arc::new(egui::mutex::RwLock::new(renderer)),
        };
        let mut h = crate::scenario::Harness::new();
        h.app.plugin_shaders.install(&render);
        h.app.run("solid.box", serde_json::json!({"length": 30, "width": 20, "height": 10, "body_name": "Block"})).unwrap();
        h.frames(2);
        assert!(!built(&h.app, Craft::Manufacture), "not made at startup");
        h.call("ui.workspace", serde_json::json!({"workspace": "manufacture"}));
        h.frames(3);
        // Even the design's only body waits to be picked, so the page names it; picked, it goes
        // in with a setup round it.
        assert!(h.widget(tr!("ui.craft_start.machine")).is_some(), "the page names the body");
        assert!(!built(&h.app, Craft::Manufacture), "not made before the body is picked");
        h.step(&serde_json::json!({"widget": "Block"})).unwrap();
        h.frames(6);
        let names = app_hosts(&mut h.app).manufacture_models();
        assert_eq!(names, ["Block"], "the body is CamCraft's model");
        assert!(h.widget(tr!("ui.craft_start.machine")).is_none());
        let hosts = app_hosts(&mut h.app);
        assert_eq!(hosts.failed(Craft::Manufacture), None);
        assert!(built(&h.app, Craft::Manufacture), "made on first entry");
        assert_eq!(h.app.craft_workspaces.stopped[Craft::Manufacture.index()], None, "it drew without a panic");
        assert!(h.widget(tr!("ui.craft_workspace.back")).is_none(), "CamCraft's interface, not the empty state");
        // Its ribbon and File menu are SolidCraft's, from CamCraft's commands.
        let ribbon = app_hosts(&mut h.app).ribbon(Craft::Manufacture).expect("CamCraft's ribbon");
        assert!(ribbon.tabs.iter().any(|t| t.active), "a workflow tab is shown: {:?}", ribbon.tabs);
        assert!(ribbon.modes.iter().any(|t| t.active), "a machine mode is shown: {:?}", ribbon.modes);
        assert!(!ribbon.groups.is_empty());
        assert!(crate::toolbar::file_rows(&h.app).iter().any(|row| row.id == "craft:file.save"));
        assert_eq!(mode_label(&h.app).as_deref(), ribbon.modes.iter().find(|t| t.active).map(|t| t.label.as_str()));
        h.call("ui.workspace", serde_json::json!({"workspace": "design"}));
        h.frames(2);
        assert_eq!(active(&h.app), None);
        assert!(built(&h.app, Craft::Manufacture), "kept for the next time");
        h.call("ui.workspace", serde_json::json!({"workspace": "manufacture"}));
        h.frames(2);
        assert_eq!(active(&h.app), Some(Craft::Manufacture));
        assert!(built(&h.app, Craft::Manufacture));
        assert_eq!(h.app.craft_workspaces.stopped[Craft::Manufacture.index()], None);
    }

    /// No Craft start page: Manufacture with no body says so in SolidCraft's words; with more
    /// than one it offers each body by name, without making CamCraft until one is picked.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn manufacture_offers_the_designs_bodies_in_place_of_a_start_page() {
        let mut h = crate::scenario::Harness::new();
        h.call("ui.workspace", serde_json::json!({"workspace": "manufacture"}));
        h.frames(2);
        assert!(h.widget(tr!("ui.craft_start.machine_none")).is_some(), "nothing to machine");
        assert!(!built(&h.app, Craft::Manufacture));
        h.call("ui.workspace", serde_json::json!({"workspace": "design"}));
        h.app.run("solid.box", serde_json::json!({"length": 10, "width": 10, "height": 10, "body_name": "A"})).unwrap();
        h.app.run("solid.box", serde_json::json!({"length": 10, "width": 10, "height": 10, "corner": [20, 0, 0], "body_name": "B"})).unwrap();
        h.call("ui.workspace", serde_json::json!({"workspace": "manufacture"}));
        h.frames(2);
        assert!(h.widget(tr!("ui.craft_start.machine")).is_some(), "pick a body");
        assert!(h.widget("A").is_some() && h.widget("B").is_some(), "each body by name");
        assert!(!built(&h.app, Craft::Manufacture), "not made before a body is picked");
    }

    /// Without the window's GPU, CamCraft cannot be made: Manufacture says why, offers to try
    /// again and the way back, and the rest of the window carries on.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn manufacture_without_a_gpu_says_why() {
        let mut h = crate::scenario::Harness::new();
        assert!(h.app.plugin_shaders.render_state().is_none(), "the harness has no window GPU");
        h.app.run("solid.box", serde_json::json!({"length": 10, "width": 10, "height": 10, "body_name": "Block"})).unwrap();
        h.call("ui.workspace", serde_json::json!({"workspace": "manufacture"}));
        h.frames(2);
        h.step(&serde_json::json!({"widget": "Block"})).unwrap();
        h.frames(3);
        assert!(!built(&h.app, Craft::Manufacture));
        assert!(app_hosts(&mut h.app).failed(Craft::Manufacture).is_some());
        assert!(h.widget(tr!("ui.craft_workspace.open_again")).is_some(), "it offers to try again");
        h.step(&serde_json::json!({"widget": tr!("ui.craft_workspace.open_again")})).unwrap();
        h.frames(2);
        assert!(app_hosts(&mut h.app).failed(Craft::Manufacture).is_some(), "tried again, and still says why");
        h.step(&serde_json::json!({"widget": tr!("ui.craft_workspace.back")})).unwrap();
        assert_eq!(active(&h.app), None);
    }

    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    fn app_hosts(app: &mut SolveApp) -> &mut hosts::Hosts {
        &mut app.craft_workspaces.hosts
    }
}
