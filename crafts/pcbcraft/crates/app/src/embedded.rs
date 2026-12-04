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
    pub id: &'static str,
    pub label: String,
    pub shortcut: &'static str,
    pub icon: &'static str,
    pub enabled: bool,
    pub children: Vec<HostMenuRow>,
}

impl HostMenuRow {
    fn action(id: &'static str, label: impl Into<String>, shortcut: &'static str, icon: &'static str, enabled: bool) -> Self {
        HostMenuRow { id, label: label.into(), shortcut, icon, enabled, children: Vec::new() }
    }

    fn separator() -> Self {
        Self::action("-", "", "", "", false)
    }
}

impl PcbApp {
    /// Draw without the app bar, for a host that shows its own bar above (see the module).
    pub fn set_embedded(&mut self, embedded: bool) {
        self.embedded = embedded;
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
            HostMenuRow::action("home", "PCBCraft Start Page", "", "home", true),
            HostMenuRow::separator(),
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
            HostMenuRow::separator(),
            HostMenuRow::action("preferences", "PCBCraft Preferences…", "", "settings", true),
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
        help.push(HostMenuRow::action("about", "About PCBCraft", "", "help", true));
        rows.push(HostMenuRow { children: help, ..HostMenuRow::action("help", "PCBCraft Help", "", "help", true) });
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

    /// Run a row of [`Self::host_file_rows`] by its id, or the bar's `undo` or `redo`, as the app
    /// bar would. An unknown id does nothing.
    pub fn run_host_action(&mut self, id: &str, ctx: &egui::Context) {
        match id {
            "home" => self.show_home(),
            "project.new" => self.new_project(ctx),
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
            "undo" | "redo" => {
                self.run(&format!("edit.{id}"), &Value::Null);
                self.repaint_editors(ctx);
            }
            _ => return,
        }
        ctx.request_repaint();
    }
}
