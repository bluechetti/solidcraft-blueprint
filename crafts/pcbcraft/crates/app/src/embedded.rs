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

impl HostMenuRow {
    fn action(id: &'static str, label: impl Into<String>, shortcut: &'static str, icon: &'static str, enabled: bool) -> Self {
        HostMenuRow { id: id.into(), label: label.into(), shortcut, icon, enabled, children: Vec::new() }
    }

    fn separator() -> Self {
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

impl PcbApp {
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

    /// Whether the app bar's `save`, `undo` or `redo` would act now.
    pub fn host_can(&self, action: &str) -> bool {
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
            "shortcuts" => self.dialog = Dialog::Preferences(preferences::PreferencesWindow::at_shortcuts(self.preferences)),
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
