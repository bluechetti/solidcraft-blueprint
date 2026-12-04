//! BluePrint Edition: the Crafts' workspaces. Manufacture (CamCraft), Electronics (PCBCraft) and
//! Simulate (FieldCraft) sit in the workspace switcher beside Design and Scan; each shows its
//! Craft's own interface in the window, below SolidCraft's app bar and the switcher's row.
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

    /// The Craft's own name.
    fn product(self) -> &'static str {
        match self {
            Craft::Manufacture => tr!("ui.craft_workspace.camcraft"),
            Craft::Electronics => tr!("ui.craft_workspace.pcbcraft"),
            Craft::Simulate => tr!("ui.craft_workspace.fieldcraft"),
        }
    }

    fn description(self) -> &'static str {
        match self {
            Craft::Manufacture => tr!("ui.workspace_manufacture_description"),
            Craft::Electronics => tr!("ui.workspace_electronics_description"),
            Craft::Simulate => tr!("ui.workspace_simulate_description"),
        }
    }

    fn index(self) -> usize {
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
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    hosts: hosts::Hosts,
}

/// The Craft's workspace shown, if one is.
pub(crate) fn active(app: &SolveApp) -> Option<Craft> {
    app.craft_workspaces.active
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

/// The window below the app bar while a Craft's workspace is shown: the switcher's row, then the
/// Craft. Called from `cad_ui` in place of the design's workspace.
pub(crate) fn window(app: &mut SolveApp, ui: &mut egui::Ui) {
    crate::panel_runtime::hide_app_host(app);
    crate::dim_view::set_model_drawn(Vec::new());
    app.viewport.rect = None;
    app.viewport.layout = None;
    app.shell.browser = None;
    app.shell.history = None;
    app.shell.workspace_panels.clear();
    if !app.embedded {
        crate::toolbar::toolbar(app, ui);
    }
    let rect = ui.available_rect_before_wrap();
    app.shell.content = Some(rect);
    let ctx = ui.ctx().clone();
    if rect.is_positive() && rect.is_finite() {
        let mut child = ui.new_child(egui::UiBuilder::new().id_salt("craft_workspace").max_rect(rect));
        child.set_clip_rect(ui.clip_rect().intersect(rect));
        show(app, &mut child);
    }
    // What the window publishes for its own controls each frame, as a Craft may have published
    // its own in between.
    app.ui.layout.publish(&ctx);
    app.preferences.dialog_buttons.publish(&ctx);
    app.preferences.toast_place.publish(&ctx);
    crate::context_menu::show(app, &ctx);
    // No command search or its box (`shortcut_box`): the Crafts draw the kit's search box under the same id, and its commands
    // are the design's, not the Craft's.
    crate::prefs::show(app, &ctx);
    crate::app_bar_custom::show(app, &ctx);
    crate::messages::show(app, &ctx);
}

/// The switcher's row beside the switcher: the Craft's name and what it is for. Returns no tab
/// click: the Craft's own tabs are in its own interface.
pub(crate) fn ribbon(app: &mut SolveApp, ui: &mut egui::Ui, rect: egui::Rect) -> Option<bool> {
    let craft = active(app)?;
    let t = solidcraft_theme::Tokens::get();
    let painter = ui.painter_at(rect);
    let left = rect.left() + t.space_12;
    let product = painter.text(
        egui::pos2(left, rect.center().y),
        egui::Align2::LEFT_CENTER,
        craft.product(),
        egui::FontId::proportional(t.font_label),
        t.text,
    );
    painter.text(
        egui::pos2(product.right() + t.space_8, rect.center().y),
        egui::Align2::LEFT_CENTER,
        craft.description(),
        egui::FontId::proportional(t.font_small),
        t.text_dim,
    );
    crate::scenario::publish_rect(&format!("craft_workspace:ribbon:{}", craft.id()), rect);
    None
}

/// The Craft of the workspace shown, or what keeps it from showing.
fn show(app: &mut SolveApp, ui: &mut egui::Ui) {
    let Some(craft) = active(app) else { return };
    crate::scenario::publish_rect(&format!("craft_workspace:{}", craft.id()), ui.max_rect());
    if let Some(reason) = app.craft_workspaces.stopped[craft.index()].clone() {
        let title = tr!("ui.craft_workspace.stopped_title", craft = craft.product());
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
        None => draw(app, ui, craft),
    }
}

/// Why `craft` cannot be shown in this build, one paragraph a line; `None` when it can.
fn missing(craft: Craft) -> Option<Vec<&'static str>> {
    if cfg!(target_arch = "wasm32") {
        return Some(vec![tr!("ui.craft_workspace.desktop_only")]);
    }
    if !cfg!(feature = "crafts") {
        return Some(vec![tr!("ui.craft_workspace.not_built")]);
    }
    match craft {
        Craft::Manufacture => Some(vec![
            tr!("ui.craft_workspace.camcraft_missing"),
            tr!("ui.craft_workspace.camcraft_build"),
            tr!("ui.craft_workspace.camcraft_entry"),
        ]),
        Craft::Electronics | Craft::Simulate => None,
    }
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn draw(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) {
    let ctx = ui.ctx().clone();
    app.craft_workspaces.look.before(&ctx, &mut app.applied_fonts_language, app.preferences.ui_scale);
    let render = app.plugin_shaders.render_state().cloned();
    let kept = Kept::take(&ctx);
    let state = &mut app.craft_workspaces;
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        solidcraft_ui_registry::isolated(|| state.hosts.draw(craft, ui, render.as_ref()))
    }));
    kept.restore(&ctx);
    if let Some(rs) = render.as_ref().filter(|_| state.hosts.take_error_handler()) {
        // A Craft that sets the device's error handler takes it from the window: give it back.
        crate::gpu::log_window_errors(rs);
    }
    state.look.drawn = true;
    state.built[craft.index()] = state.hosts.built(craft);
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
mod hosts {
    use super::Craft;

    /// The window pass the Crafts' paint callbacks draw into: egui's, one sample and no depth
    /// (the app's `NativeOptions`; SolidCraft draws its scene offscreen).
    const WINDOW_DEPTH_BITS: u8 = 0;
    const WINDOW_SAMPLES: u32 = 1;

    #[derive(Default)]
    pub(super) struct Hosts {
        electronics: Option<Box<Electronics>>,
        simulate: Option<Box<Simulate>>,
        /// A Craft set the device's error handler since this was last read.
        error_handler: bool,
    }

    impl Hosts {
        pub(super) fn built(&self, craft: Craft) -> bool {
            match craft {
                Craft::Manufacture => false,
                Craft::Electronics => self.electronics.is_some(),
                Craft::Simulate => self.simulate.is_some(),
            }
        }

        pub(super) fn close(&mut self, craft: Craft) {
            match craft {
                Craft::Manufacture => {}
                Craft::Electronics => self.electronics = None,
                Craft::Simulate => self.simulate = None,
            }
        }

        pub(super) fn take_error_handler(&mut self) -> bool {
            std::mem::take(&mut self.error_handler)
        }

        pub(super) fn draw(&mut self, craft: Craft, ui: &mut egui::Ui, render: Option<&egui_wgpu::RenderState>) {
            match craft {
                Craft::Manufacture => {}
                Craft::Electronics => self.electronics.get_or_insert_with(|| Box::new(Electronics::new(ui.ctx(), render))).ui(ui),
                Craft::Simulate => {
                    let simulate = self.simulate.get_or_insert_with(|| {
                        self.error_handler = render.is_some();
                        Box::new(Simulate::new(ui.ctx(), render))
                    });
                    simulate.ui(ui);
                }
            }
        }
    }

    /// PCBCraft: its `eframe::App`, drawn with a frame of its own that has the window's device
    /// and no storage (its settings last the session).
    struct Electronics {
        app: blueprint_crafts::pcb::PcbApp,
        frame: eframe::Frame,
    }

    impl Electronics {
        fn new(ctx: &egui::Context, render: Option<&egui_wgpu::RenderState>) -> Electronics {
            let mut creation = eframe::CreationContext::_new_kittest(ctx.clone());
            creation.wgpu_render_state = render.cloned();
            let app = blueprint_crafts::pcb::PcbApp::new(&creation);
            let mut frame = eframe::Frame::_new_kittest();
            frame.wgpu_render_state = render.cloned();
            log::info!("Electronics: PCBCraft made");
            Electronics { app, frame }
        }

        fn ui(&mut self, ui: &mut egui::Ui) {
            eframe::App::ui(&mut self.app, ui, &mut self.frame);
        }
    }

    /// FieldCraft: its `ModelApp`, which needs no eframe frame, on the window's device.
    struct Simulate {
        app: blueprint_crafts::sim::ModelApp,
    }

    impl Simulate {
        fn new(ctx: &egui::Context, render: Option<&egui_wgpu::RenderState>) -> Simulate {
            let mut app = blueprint_crafts::sim::ModelApp::new(Default::default());
            if let Some(rs) = render {
                app.set_wgpu(rs, WINDOW_DEPTH_BITS, WINDOW_SAMPLES, ctx);
            }
            log::info!("Simulate: FieldCraft made");
            Simulate { app }
        }

        fn ui(&mut self, ui: &mut egui::Ui) {
            self.app.logic(ui.ctx());
            self.app.ui(ui);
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
}
