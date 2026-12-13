//! The embedded shell: CamCraft drawn inside another app's window (the
//! BluePrint Edition's Manufacture workspace), one frame at a time, into an
//! `egui::Ui` the host hands it. Native only.
//!
//! It is the browser shell's shape (`shell_web::WebShell`) on the native
//! side: the host owns the window, the event loop, the surface and the egui
//! pass; the shell gets the host's `egui_wgpu::RenderState` and context,
//! draws the same `shell::shell_layout` frame every shell draws, and submits
//! its own 3D pass (`view_pass`) into the texture the viewport tab shows,
//! before the host paints egui. What the native window does around its
//! frame and needs no window of its own is done here too: the per-user
//! recent files, view, preferences and panel setups are read at start, the
//! generators run on their worker, the traced-stock eye is built on its own
//! thread, and the AI chat's worker wakes the host's next frame.
//!
//! The opt-in MCP server (`CAMCRAFT_MCP_PORT`) listens here too, and wakes
//! the host's next frame to answer. Left to the standalone window: the
//! update check, the `camcraft-cli --ui` link, the OS quit hook and the
//! window picture of the Report door. The host owns the zoom (`ui_scale::set_host_owned`),
//! and Quit is answered on the status line, not obeyed: the host's window
//! is not CamCraft's to close.
//! Provenance: our own code over the shells beside it.

use std::sync::mpsc::{channel, Receiver, TryRecvError};

use egui_wgpu::wgpu;

use crate::state::State;
use crate::trace::eye::StockEye;
use crate::viewport::View3D;

use super::panes::host;
use super::shell::{set_host_chrome, shell_layout, VIEW3D_FORMAT};

pub use super::panes::host::{HostCommand, HostGroup, HostRibbon, HostTab};
use super::workspace::Workspace;
use super::{gpu, home, icons, theme, ui_scale, view_pass, world};

/// CamCraft is drawn by a host (BluePrint Edition): its 3D view stands on the host's view - the
/// host's background behind a transparent clear, and the host's grid inks.
static HOSTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether a host draws CamCraft in its own window ([`EmbeddedShell::new`]).
#[must_use]
pub fn hosted() -> bool {
    HOSTED.load(std::sync::atomic::Ordering::Relaxed)
}

/// CamCraft inside a host's window. Made once, then [`EmbeddedShell::ui`]
/// every frame the host shows it; dropping it ends the document (the host
/// asks first with [`EmbeddedShell::has_unsaved_changes`]).
pub struct EmbeddedShell {
    /// The status line as [`Self::host_take_status`] last handed it over.
    status_seen: String,
    render: egui_wgpu::RenderState,
    dock_state: Workspace,
    view: View3D,
    stock_eye: Option<StockEye>,
    eye_rx: Option<Receiver<Result<StockEye, String>>>,
    view_tex: egui::TextureId,
    icons: Option<icons::IconSet>,
    viewport_points: [f32; 2],
    left_press: Option<[f32; 2]>,
    // BluePrint port (CamCraft main): the scene's change gate, as the window shell keeps it.
    scene_gate: super::scene_gate::SceneGate,
    /// CamCraft's egui styles (dark, light) as its last frame left them:
    /// the host puts its own back between frames, so each frame starts here.
    styles: Option<[std::sync::Arc<egui::Style>; 2]>,
    /// The host draws the menu bar and the ribbon ([`EmbeddedShell::set_host_chrome`]).
    host_chrome: bool,
    state: State,
}

impl EmbeddedShell {
    /// Make the shell on the host's device. `Err` names why it cannot draw
    /// (a viewport pipeline the device will not build).
    pub fn new(render: &egui_wgpu::RenderState, ctx: &egui::Context) -> Result<Self, String> {
        let rs = render;
        let mut state = State::new();
        // As the native window: generate on a worker, read the user's files.
        state.gen_jobs.background = true;
        // The host names the settings folder (`Self::host_settings_dir`): never CamCraft's own.
        state.load_panel_setups();
        let dock_state = Workspace::start(&mut state);
        home::at_start(&mut state, &[]);
        let gpu_line = gpu::describe(&rs.adapter).log_line();
        diag_info!("embedded: {gpu_line}");
        state.gpu_line = Some(gpu_line);
        state.samples_offered = crate::viewport::offered_samples(&rs.adapter, rs.device.features(), VIEW3D_FORMAT);
        state.layer_play.cutter = crate::play_layer::shell_cutter(&rs.adapter, &rs.device, &rs.queue);
        let wake = ctx.clone();
        state.set_ai_wake(std::sync::Arc::new(move || wake.request_repaint()));
        listen_mcp(&mut state, ctx);

        let viewport_points = [600.0, 400.0];
        let (vw, vh) = view_pass::target_extent(viewport_points, f64::from(ctx.pixels_per_point()));
        let mut view = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            View3D::new(&rs.device, VIEW3D_FORMAT, vw, vh)
        }))
        .map_err(|_| "the 3D view's pipelines could not be built on this device".to_string())?;
        let scene = world::collect(&state);
        let mut scene_gate = super::scene_gate::SceneGate::default();
        let _ = scene_gate.changed(&scene);
        view.set_document(&rs.device, &rs.queue, &scene.parts);
        view.set_shade(&rs.device, &rs.queue, &scene.shade);
        view.set_overlay(&rs.device, &rs.queue, &scene.overlay.flat());
        let view_tex =
            rs.renderer.write().register_native_texture(&rs.device, view.color_view(), wgpu::FilterMode::Linear);
        ui_scale::set_host_owned(true);
        HOSTED.store(true, std::sync::atomic::Ordering::Relaxed);
        theme::apply(ctx);
        let eye_rx = spawn_eye(rs.device.clone(), ctx.clone());
        let stock_eye = if eye_rx.is_some() {
            None
        } else {
            StockEye::new(&rs.device, VIEW3D_FORMAT)
                .inspect_err(|err| diag_warn!("stock eye: {err} - the deviate sheet stands in"))
                .ok()
        };

        Ok(Self {
            status_seen: String::new(),
            render: rs.clone(),
            dock_state,
            view,
            stock_eye,
            eye_rx,
            view_tex,
            icons: None,
            viewport_points,
            left_press: None,
            scene_gate,
            styles: None,
            host_chrome: false,
            state,
        })
    }

    /// Open project or model files, as if named on CamCraft's command line.
    pub fn open_files(&mut self, files: &[String]) {
        crate::launch_file::queue(&mut self.state, files, false);
        if !files.is_empty() {
            home::close(&mut self.state);
        }
    }

    /// Leave the menu bar and the ribbon to the host, which shows CamCraft's commands in its own
    /// chrome: [`Self::host_ribbon`], [`Self::host_file_rows`], [`Self::host_commands`], run by
    /// [`Self::run_host`].
    pub fn set_host_chrome(&mut self, on: bool) {
        self.host_chrome = on;
        if on {
            // The host shows its own page while there is nothing to machine.
            home::close(&mut self.state);
        }
    }

    /// Machine a model the host hands in: `bytes` are a mesh file named `file_name` (an STL
    /// meshed in memory from the host's live B-rep). One history step, as an import.
    pub fn host_import_model(&mut self, file_name: &str, bytes: &[u8]) -> Result<(), String> {
        home::close(&mut self.state);
        self.state.host_import(file_name, bytes)?;
        // The view frames the model, as an import from a file does once it has a setup.
        self.run_host("inspect.frame");
        Ok(())
    }

    /// Machine a body a SolidCraft host links (BluePrint Edition's live link): `bytes` are the
    /// body's B-rep with its persistent face names (`camcraft_kernel::solidcraft::LINK_MAGIC`).
    /// A model named `name` already here is updated: its picks follow their faces by SolidCraft
    /// name, its toolpaths go stale, and a pick that cannot follow is kept broken
    /// ([`Self::host_link_broken`]) and blocks Generate. One history step. The status line.
    pub fn host_link_model(&mut self, name: &str, bytes: &[u8]) -> Result<String, String> {
        let update = self.model_names().iter().any(|n| n == name);
        home::close(&mut self.state);
        self.state.host_import(&format!("{name}.sc"), bytes)?;
        if !update {
            self.run_host("inspect.frame");
        }
        Ok(self.state.status.clone())
    }

    /// The picks the last update could not follow and that are still broken: (operation,
    /// what the pick was, why), named for the host's strip.
    pub fn host_link_broken(&mut self) -> Vec<(String, String, String)> {
        self.state
            .link_broken()
            .into_iter()
            .map(|n| (n.label.clone(), format!("{} {}", n.kind, n.names.join(", ")), n.why.clone().unwrap_or_default()))
            .collect()
    }

    /// Why generating `op` (every operation: `None`) is refused while a pick the design's update
    /// broke is still broken; `None` when it is not.
    pub fn host_link_refusal(&mut self, op: Option<&str>) -> Option<String> {
        self.state.link_refusal(op)
    }

    /// Generate every stale operation (refused, named, while a pick is broken).
    pub fn host_regenerate(&mut self) {
        self.state.pending.push_back(crate::state::CommandKind::RegenerateAll);
    }

    /// Whether an operation's toolpath is stale (the design changed under it).
    #[must_use]
    pub fn host_stale(&self) -> usize {
        camcraft_app::setup::operation_order(&self.state.world)
            .iter()
            .filter(|(_, e)| camcraft_app::operation::status_of(&self.state.world, e) == camcraft_app::operation::OpStatus::Stale)
            .count()
    }

    /// Show every operation's toolpath (`true`) or only the selected one's.
    pub fn host_show_all_paths(&mut self, on: bool) {
        if self.state.show_all_paths != on {
            self.state.toggle_all_toolpaths();
        }
    }

    /// The status line.
    #[must_use]
    pub fn host_status(&self) -> String {
        self.state.status.clone()
    }

    /// The status line when it changed since the last call, and whether it is a refusal: a host
    /// that hides CamCraft's status bar shows it in its own notifications. A refusal that only
    /// repeats a broken pick the host shows already ([`Self::host_link_broken`]) is not handed
    /// over again.
    pub fn host_take_status(&mut self) -> Option<(String, bool)> {
        let text = self.state.status.clone();
        if text == self.status_seen {
            return None;
        }
        self.status_seen.clone_from(&text);
        if text.is_empty() || text == "ready" {
            return None;
        }
        if text.contains(crate::state::LINK_GONE) && !self.state.link_broken().is_empty() {
            return None;
        }
        Some((text.clone(), super::status_alert::is_alert(&self.state)))
    }

    /// Answer one MCP line on this document (`crate::mcp_host::answer_line`).
    pub fn host_mcp(&mut self, line: &str) -> Option<String> {
        crate::mcp_host::answer_line(&mut self.state, line, false)
    }

    /// The whole CamCraft document as project text, for a host to keep inside its own file.
    pub fn host_project_text(&self) -> Result<String, String> {
        camcraft_app::project::save_text(&self.state.world).map_err(|e| e.to_string())
    }

    /// Open project text a host kept ([`Self::host_project_text`]): the document it was, clean.
    pub fn host_open_project_text(&mut self, name: &str, text: &str) {
        home::close(&mut self.state);
        self.state.open_project_bytes(name, text.as_bytes());
    }

    /// Keep CamCraft's settings, view settings and recent files in `dir` (in the host's settings
    /// folder), read now: in place of CamCraft's own.
    pub fn host_settings_dir(&mut self, dir: &std::path::Path) {
        self.state.load_recent_from(dir.join("recent.json"));
        self.state.load_view_from(&dir.join("view.json"));
        self.state.load_prefs_from(dir.join("prefs.json"));
    }

    /// CamCraft's settings, drawn in a host's Settings page with its settings kit.
    pub fn host_settings(&mut self, ui: &mut egui::Ui) {
        super::settings_window::host_settings(ui, &mut self.state);
    }

    /// The host kept the document (in its own file): the work is saved.
    pub fn host_mark_saved(&mut self) {
        self.state.history.mark_clean();
    }

    /// The last line CamCraft said (what an import or an open reported).
    #[must_use]
    pub fn status(&self) -> &str {
        &self.state.status
    }

    /// The models in the document, by name.
    #[must_use]
    pub fn model_names(&self) -> Vec<String> {
        camcraft_app::model::model_entities(&self.state.world).into_iter().map(|(name, _)| name).collect()
    }

    /// The ribbon's machine-mode tabs and command groups, for the host's ribbon.
    #[must_use]
    pub fn host_ribbon(&self) -> HostRibbon {
        host::ribbon(&self.state)
    }

    /// The File menu's rows (`None` a separator), for the host's File menu.
    #[must_use]
    pub fn host_file_rows(&self) -> Vec<Option<HostCommand>> {
        host::file_rows(&self.state)
    }

    /// Every command a person can start, with the group that shows it, for the host's command
    /// search; `shell` gives each one's state now, `None` a list without it.
    #[must_use]
    pub fn host_commands(shell: Option<&Self>) -> Vec<(HostCommand, &'static str)> {
        host::commands(shell.map(|s| &s.state))
    }

    /// Run a command of CamCraft's by its id ([`HostCommand::id`]), or switch to the machine
    /// mode `mode.<caption>` ([`HostTab::id`]). Whether the id was CamCraft's.
    pub fn run_host(&mut self, id: &str) -> bool {
        host::run(&mut self.state, id)
    }

    /// Whether the command `id` can run now (`edit.undo`, `file.save`…).
    #[must_use]
    pub fn host_can(&self, id: &str) -> bool {
        host::can(&self.state, id)
    }

    /// The open project's name, for the host's browser; `None` without one.
    #[must_use]
    pub fn document_name(&self) -> Option<String> {
        self.state.project_path.as_ref().and_then(|p| p.file_stem()).map(|s| s.to_string_lossy().into_owned())
    }

    /// Whether the document has changes a drop would lose.
    #[must_use]
    pub fn has_unsaved_changes(&self) -> bool {
        self.state.history.is_dirty()
    }

    /// Draw one frame into `ui`'s rectangle and submit its 3D pass.
    pub fn ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        ui_scale::set_host_owned(true);
        // Embedded, the host's light or dark look is the only one: a built-in table follows it
        // (the host's kit theme, as it is on entry to this frame). A theme file stays as loaded.
        let host = if solidcraft_theme::is_dark() { theme::Tokens::DARK } else { theme::Tokens::LIGHT };
        let current = theme::current();
        if current.is_built_in() && current != host {
            theme::set_current(&host);
            if let Some([dark, light]) = self.styles.clone() {
                ctx.set_style_of(egui::Theme::Dark, dark);
                ctx.set_style_of(egui::Theme::Light, light);
            }
            theme::apply_to(&ctx, &host);
            self.styles = Some([ctx.style_of(egui::Theme::Dark), ctx.style_of(egui::Theme::Light)]);
        }
        if let Some([dark, light]) = self.styles.clone() {
            ctx.set_style_of(egui::Theme::Dark, dark);
            ctx.set_style_of(egui::Theme::Light, light);
            theme::publish(&theme::current());
        }
        // Commands the panels queued last frame land before the scene is
        // collected, so this frame draws what the user's click did.
        self.state.drain_actions();
        self.take_eye();
        let rs = &self.render;
        let (device, queue) = (&rs.device, &rs.queue);
        let scene = world::collect(&self.state);
        view_pass::sync_scene(&mut self.view, device, queue, &scene, &mut self.scene_gate);

        let scale = f64::from(ctx.pixels_per_point()).clamp(0.1, 8.0);
        let want = view_pass::target_extent(self.viewport_points, scale);
        if view_pass::fit_target(&mut self.view, device, want) {
            rs.renderer.write().update_egui_texture_from_wgpu_texture(
                device,
                self.view.color_view(),
                wgpu::FilterMode::Linear,
                self.view_tex,
            );
        }
        if self.icons.is_none() {
            self.icons = Some(icons::IconSet::load(&ctx));
        }

        set_host_chrome(self.host_chrome);
        // Leave a margin, so a window's shadow and edge stay off the host's bars.
        super::window_chrome::set_host_area(&ctx, ui.max_rect().shrink(6.0));
        shell_layout(
            ui,
            &mut self.state,
            &mut self.dock_state,
            self.view_tex,
            self.icons.as_ref(),
            &mut self.viewport_points,
            &mut self.left_press,
        );
        set_host_chrome(false);
        self.styles = Some([ctx.style_of(egui::Theme::Dark), ctx.style_of(egui::Theme::Light)]);

        // The 3D pass goes in before the host paints egui, so the texture
        // the viewport tab shows is this frame's.
        let mut encoder =
            device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("camcraft-embedded-frame") });
        view_pass::encode(&mut self.state, &mut self.view, &mut self.stock_eye, device, queue, &mut encoder, scale);
        queue.submit([encoder.finish()]);
        if self.stock_eye.as_ref().is_some_and(StockEye::cpu_pending) {
            ctx.request_repaint();
        }
        if let Some(delay) = view_pass::state_redraw_delay(&self.state, std::time::Duration::MAX, false) {
            ctx.request_repaint_after(delay);
        }
        let released = ui.input(|i| i.pointer.any_released());
        if self.state.run_click_actions(released) {
            ctx.request_repaint();
        }
        if std::mem::take(&mut self.state.request_quit) {
            self.state.status = "Quit: CamCraft closes with this window".to_owned().into();
        }
    }

    fn take_eye(&mut self) {
        let Some(rx) = self.eye_rx.as_ref() else { return };
        let got = match rx.try_recv() {
            Ok(r) => r,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("the stock eye thread ended without a result".to_owned()),
        };
        self.eye_rx = None;
        match got {
            Ok(eye) => self.stock_eye = Some(eye),
            Err(err) => diag_warn!("stock eye: {err} - the deviate sheet stands in"),
        }
    }
}

impl Drop for EmbeddedShell {
    fn drop(&mut self) {
        // As the native shutdown: the AI worker stops before the world goes.
        self.state.ai_chat.shutdown();
        self.state.mcp = None;
        self.render.renderer.write().free_texture(&self.view_tex);
        ui_scale::set_host_owned(false);
    }
}

/// The traced-stock eye, built on its own thread (its shaders take a while
/// on some adapters); the host's next frame is asked for when it lands.
fn spawn_eye(device: wgpu::Device, ctx: egui::Context) -> Option<Receiver<Result<StockEye, String>>> {
    let (tx, rx) = channel();
    std::thread::Builder::new()
        .name("stock-eye".into())
        .spawn(move || {
            if tx.send(StockEye::new(&device, VIEW3D_FORMAT)).is_ok() {
                ctx.request_repaint();
            }
        })
        .ok()?;
    Some(rx)
}

/// The opt-in live MCP server, as the native window starts it: off unless
/// `CAMCRAFT_MCP_PORT` names a port. A call wakes the host's next frame,
/// which answers it (`State::drain_actions`).
fn listen_mcp(state: &mut State, ctx: &egui::Context) {
    let port = std::env::var("CAMCRAFT_MCP_PORT").ok();
    let idle = std::env::var("CAMCRAFT_MCP_IDLE_TIMEOUT").ok();
    let (port, idle) = match (
        camcraft_app::mcp::port_from(&[], port.as_deref()),
        camcraft_app::mcp::idle_timeout_from(&[], idle.as_deref()),
    ) {
        (Ok(None), _) => return,
        (Ok(Some(port)), Ok(idle)) => (port, idle),
        (Err(err), _) | (_, Err(err)) => {
            diag_warn!("mcp: {err}");
            return;
        }
    };
    let wake = ctx.clone();
    match camcraft_app::mcp::Inbox::listen_with_idle(port, Box::new(move || wake.request_repaint()), idle) {
        Ok(inbox) => {
            if let Some(addr) = inbox.addr() {
                diag_warn!("mcp: listening on {addr} (connect with: camcraft-cli mcp --connect {addr})");
            }
            state.mcp = Some(inbox);
        }
        Err(err) => {
            diag_warn!("mcp: cannot listen on 127.0.0.1:{port}: {err}");
            state.status = format!("MCP server not started: 127.0.0.1:{port}: {err}").into();
        }
    }
}
