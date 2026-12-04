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

/// CamCraft inside a host's window. Made once, then [`EmbeddedShell::ui`]
/// every frame the host shows it; dropping it ends the document (the host
/// asks first with [`EmbeddedShell::has_unsaved_changes`]).
pub struct EmbeddedShell {
    render: egui_wgpu::RenderState,
    dock_state: Workspace,
    view: View3D,
    stock_eye: Option<StockEye>,
    eye_rx: Option<Receiver<Result<StockEye, String>>>,
    view_tex: egui::TextureId,
    icons: Option<icons::IconSet>,
    viewport_points: [f32; 2],
    left_press: Option<[f32; 2]>,
    scene_digest: u64,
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
        state.load_recent();
        state.load_view();
        state.load_prefs();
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
        let scene_digest = scene.digest();
        view.set_document(&rs.device, &rs.queue, &scene.parts);
        view.set_shade(&rs.device, &rs.queue, &scene.shade);
        view.set_overlay(&rs.device, &rs.queue, &scene.overlay.flat());
        let view_tex =
            rs.renderer.write().register_native_texture(&rs.device, view.color_view(), wgpu::FilterMode::Linear);
        ui_scale::set_host_owned(true);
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
            render: rs.clone(),
            dock_state,
            view,
            stock_eye,
            eye_rx,
            view_tex,
            icons: None,
            viewport_points,
            left_press: None,
            scene_digest,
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
        view_pass::sync_scene(&mut self.view, device, queue, &scene, &mut self.scene_digest);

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
            self.state.status = "Quit: CamCraft closes with this window".into();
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
            state.status = format!("MCP server not started: 127.0.0.1:{port}: {err}");
        }
    }
}
