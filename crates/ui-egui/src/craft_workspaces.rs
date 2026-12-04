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
    pub(crate) hosts: hosts::Hosts,
    /// The live link from Design to Simulate (`crate::craft_link`).
    pub(crate) link: crate::craft_link::State,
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
    let item = crate::ui_kit::Item::action(&format!("{ROW}{id}"), label, icon).on_if(enabled);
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
        None => match failed(app, craft) {
            // The Craft could not be made in this window (CamCraft without the window's GPU).
            Some(reason) => {
                let title = tr!("ui.craft_workspace.unavailable_title", workspace = app.tr_label(craft.label()));
                let body = tr!("ui.craft_workspace.camcraft_failed", reason = &reason);
                if empty_state(app, ui, craft, &title, &[body.as_str()], Some(tr!("ui.craft_workspace.open_again"))) {
                    retry(app, craft);
                }
            }
            None => match link_strip(app, ui, craft) {
                // Simulate under the live link's strip (`crate::craft_link`).
                Some(rest) if rest != ui.max_rect() => {
                    let mut below = ui.new_child(egui::UiBuilder::new().id_salt("craft_workspace_below_link").max_rect(rest));
                    below.set_clip_rect(ui.clip_rect().intersect(rest));
                    draw(app, &mut below, craft);
                }
                _ => draw(app, ui, craft),
            },
        },
    }
}

/// Simulate's live link to the design: hand bodies over, follow the design, and draw its strip
/// at the top of `ui`. Returns the rest of the rect, for the Craft.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn link_strip(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) -> Option<egui::Rect> {
    if craft != Craft::Simulate {
        return None;
    }
    crate::craft_link::tick(app);
    Some(crate::craft_link::strip(app, ui))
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
        /// A File menu row or bar button picked for a Craft, run on its next frame.
        queued: Option<(Craft, String)>,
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
                Craft::Manufacture => None,
                Craft::Electronics => self.electronics.as_ref().map(|e| e.file_rows()),
                Craft::Simulate => self.simulate.as_ref().map(|s| s.file_rows()),
            }
        }

        /// Whether the bar's `save`, `undo` or `redo` acts on `craft` now, once it is made.
        pub(super) fn can(&self, craft: Craft, id: &str) -> Option<bool> {
            match craft {
                Craft::Manufacture => None,
                Craft::Electronics => self.electronics.as_ref().map(|e| e.app.host_can(id)),
                Craft::Simulate => self.simulate.as_ref().map(|s| s.can(id)),
            }
        }

        pub(super) fn queue(&mut self, craft: Craft, id: &str) {
            self.queued = Some((craft, id.to_owned()));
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

        pub(super) fn draw(&mut self, craft: Craft, ui: &mut egui::Ui, render: Option<&egui_wgpu::RenderState>) {
            let queued = self.queued.take_if(|(queued, _)| *queued == craft).map(|(_, id)| id);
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
                        manufacture.ui(ui);
                    }
                }
                Craft::Electronics => {
                    let electronics = self.electronics.get_or_insert_with(|| Box::new(Electronics::new(ui.ctx(), render)));
                    if let Some(id) = queued {
                        electronics.app.run_host_action(&id, ui.ctx());
                    }
                    electronics.ui(ui);
                }
                Craft::Simulate => {
                    let simulate = self.simulate.get_or_insert_with(|| {
                        self.error_handler = render.is_some();
                        Box::new(Simulate::new(ui.ctx(), render))
                    });
                    if let Some(id) = queued {
                        simulate.run(&id);
                        ui.ctx().request_repaint();
                    }
                    simulate.ui(ui);
                }
            }
        }
    }

    /// CamCraft: its embedded shell (`camcraft-ui`), on the window's device. It draws its 3D view
    /// into a texture of its own and submits that pass before the window paints.
    struct Manufacture {
        shell: blueprint_crafts::cam::egui_app::EmbeddedShell,
    }

    impl Manufacture {
        fn new(ctx: &egui::Context, render: Option<&egui_wgpu::RenderState>) -> Result<Manufacture, String> {
            let render = render.ok_or_else(|| tr!("ui.craft_workspace.camcraft_no_gpu").to_owned())?;
            let shell = blueprint_crafts::cam::egui_app::EmbeddedShell::new(render, ctx)?;
            log::info!("Manufacture: CamCraft made");
            Ok(Manufacture { shell })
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
            log::info!("Electronics: PCBCraft made");
            Electronics { app, frame }
        }

        /// PCBCraft's File menu, Home, Preferences and Help, as SolidCraft's File menu rows.
        fn file_rows(&self) -> Vec<crate::ui_kit::Item> {
            fn item(row: blueprint_crafts::pcb::HostMenuRow) -> crate::ui_kit::Item {
                if row.id == "-" {
                    return crate::ui_kit::Item::sep();
                }
                if row.children.is_empty() {
                    return super::menu_row(row.id, &row.label, row.shortcut, row.icon, row.enabled);
                }
                let children = row.children.into_iter().map(item).collect();
                crate::ui_kit::Item::submenu(&format!("{}{}", super::ROW, row.id), &row.label, row.icon, children)
            }
            self.app.host_file_rows().into_iter().map(item).collect()
        }

        fn ui(&mut self, ui: &mut egui::Ui) {
            eframe::App::ui(&mut self.app, ui, &mut self.frame);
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
            let mut app = blueprint_crafts::sim::ModelApp::new(Default::default());
            // SolidCraft's bar is the window's: FieldCraft's File menu and buttons are in it.
            app.embedded = true;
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

        /// FieldCraft's File menu, Start page, Settings and Help, as SolidCraft's File menu
        /// rows: what its app bar offered.
        fn file_rows(&self) -> Vec<crate::ui_kit::Item> {
            use crate::ui_kit::Item;
            let row = super::menu_row;
            let app = &self.app;
            let mut rows = vec![
                row("start", "FieldCraft Start Page", "", "home", true),
                Item::sep(),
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
                row("file.script", "Run Script…", "", "open", true),
                row("file.recover", "Recover…", "", "restore", true),
                Item::sep(),
                row("settings", "FieldCraft Settings…", "", "settings", true),
            ]);
            let mut help = vec![row("help.report_bug", "Report a Bug…", "", "bug_report", true)];
            if app.updates_available() {
                help.push(row("help.check_updates", "Check for Updates", "", "help", true));
                help.push(row("help.reinstall", "Reinstall FieldCraft…", "", "help", true));
            }
            help.push(row("help.crash_reports", "Crash Reports…", "", "help", true));
            rows.push(Item::submenu(&format!("{}help", super::ROW), "FieldCraft Help", "help", help));
            rows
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
            self.app.logic(ui.ctx());
            self.app.ui(ui);
        }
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
        h.call("ui.workspace", json!({"workspace": "simulate"}));
        h.frames(2);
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
        for id in ["craft:start", "craft:file.new", "craft:file.open", "craft:file.save", "craft:file.save_as", "craft:settings", "craft:help", "settings", "quit"]
        {
            assert!(ids.contains(&id), "{id} in {ids:?}");
        }
        assert!(!ids.contains(&"new_drawing"), "the design's rows give way: {ids:?}");
        // Open asks SolidCraft's chooser, as the design's Open does.
        let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let seen = asked.clone();
        h.app.services.pick_file = Some(Box::new(move |label: &str, extensions: &[&str]| {
            seen.borrow_mut().push((label.to_owned(), extensions.iter().map(|e| (*e).to_owned()).collect::<Vec<_>>()));
            Box::pin(std::future::ready(None))
        }));
        crate::toolbar::run_file_row(&mut h.app, "craft:file.open");
        h.frames(3);
        assert_eq!(asked.borrow().len(), 1, "FieldCraft's Open opened SolidCraft's chooser once");
        assert!(!asked.borrow()[0].1.is_empty(), "with FieldCraft's file types");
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
        assert_eq!(app_hosts(&mut h.app).embedded(Craft::Electronics), Some(true));
        let ids: Vec<_> = crate::toolbar::file_rows(&h.app).into_iter().map(|row| row.id).collect();
        for id in ["craft:home", "craft:project.new", "craft:open", "craft:save", "craft:save_as", "craft:preferences", "craft:help", "quit"] {
            assert!(ids.iter().any(|each| each == id), "{id} in {ids:?}");
        }
        for icon in ["zoom_in", "zoom_out", "zoom_selection"] {
            assert!(!solidcraft_ui_kit::icons::resolve(icon).placeholder, "PCBCraft's {icon} has artwork");
        }
        assert_eq!(bar_action(&h.app, "save"), Some(false), "no project to save");
        assert_eq!(bar_action(&h.app, "undo"), Some(false));
        // Start a project from the menu: then it can be saved.
        crate::toolbar::run_file_row(&mut h.app, "craft:project.new");
        h.frames(3);
        assert_eq!(bar_action(&h.app, "save"), Some(true), "the new project can be saved");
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
        h.frames(2);
        assert!(!built(&h.app, Craft::Manufacture), "not made at startup");
        h.call("ui.workspace", serde_json::json!({"workspace": "manufacture"}));
        h.frames(3);
        let hosts = app_hosts(&mut h.app);
        assert_eq!(hosts.failed(Craft::Manufacture), None);
        assert!(built(&h.app, Craft::Manufacture), "made on first entry");
        assert_eq!(h.app.craft_workspaces.stopped[Craft::Manufacture.index()], None, "it drew without a panic");
        assert!(h.widget(tr!("ui.craft_workspace.back")).is_none(), "CamCraft's interface, not the empty state");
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

    /// Without the window's GPU, CamCraft cannot be made: Manufacture says why, offers to try
    /// again and the way back, and the rest of the window carries on.
    #[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
    #[test]
    fn manufacture_without_a_gpu_says_why() {
        let mut h = crate::scenario::Harness::new();
        assert!(h.app.plugin_shaders.render_state().is_none(), "the harness has no window GPU");
        h.call("ui.workspace", serde_json::json!({"workspace": "manufacture"}));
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
