//! Settings › Manufacture, Simulate and Electronics: each Craft's settings as a page of
//! SolidCraft's Settings, drawn with SolidCraft's settings kit. They are kept in SolidCraft's
//! settings folder (`crafts/<workspace>`), never in the Crafts' own, and take effect at once.

use crate::SolveApp;
use crate::craft_workspaces::Craft;
use crate::ui_kit;

/// The settings page of `craft`.
pub(crate) fn page(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) {
    ui_kit::settings_page(ui, |ui| {
        let title = app.tr_label(craft.label()).to_owned();
        let intro = match craft {
            Craft::Manufacture => tr!("ui.craft_settings.manufacture_intro"),
            Craft::Simulate => tr!("ui.craft_settings.simulate_intro"),
            Craft::Electronics => tr!("ui.craft_settings.electronics_intro"),
        };
        ui_kit::settings_heading(ui, &title, intro);
        body(app, ui, craft);
    });
}

#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn body(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) {
    if craft == Craft::Simulate {
        ui_kit::settings_section(ui, "craft_link", tr!("ui.craft_settings.link"), |ui| {
            let render = app.plugin_shaders.render_state().cloned();
            let hosts = &mut app.craft_workspaces.hosts;
            if let Some(sim) = hosts.simulate_made(ui.ctx(), render.as_ref()) {
                let mut on = sim.link_auto_update();
                let r = ui_kit::checkbox(ui, tr!("ui.craft_settings.update_automatically"), &mut on);
                crate::scenario::publish_target("prefs:craft:update_automatically", r.rect);
                if r.changed() {
                    sim.set_link_auto_update(on);
                }
                ui_kit::text(ui, tr!("ui.craft_settings.update_automatically_hint"), ui_kit::Text::Note("craft_link_hint"));
            }
        });
    }
    if craft == Craft::Electronics {
        models_section(app, ui);
    }
    let render = app.plugin_shaders.render_state().cloned();
    if let Err(why) = app.craft_workspaces.hosts.settings(craft, ui, render.as_ref()) {
        ui_kit::text(ui, &why, ui_kit::Text::Note("craft_settings_unavailable"));
    }
}

/// Electronics' 3D model library: the folder Send Board to Design finds the parts' models in.
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
fn models_section(app: &mut SolveApp, ui: &mut egui::Ui) {
    ui_kit::settings_section(ui, "pcb_models", tr!("ui.pcb_models.section"), |ui| {
        let set = crate::pcb_models::library(app).unwrap_or_default();
        let mut draft = app.craft_workspaces.pcb_models.draft.clone().unwrap_or_else(|| set.clone());
        let (enter, changed) = ui_kit::text_field(ui, &mut draft, tr!("ui.pcb_models.library_hint"));
        crate::scenario::publish_target("prefs:craft:pcb_models_library", ui.min_rect());
        if changed {
            app.craft_workspaces.pcb_models.draft = Some(draft.clone());
        }
        if enter || (draft != set && !ui.ctx().memory(|m| m.focused().is_some())) {
            crate::pcb_models::set_library(app, &draft);
            app.craft_workspaces.pcb_models.draft = None;
        }
        let state = if draft.trim().is_empty() {
            tr!("ui.pcb_models.library_none").to_owned()
        } else if std::path::Path::new(draft.trim()).is_dir() {
            tr!("ui.pcb_models.library_found").to_owned()
        } else {
            tr!("ui.pcb_models.library_missing").to_owned()
        };
        ui_kit::text(ui, &state, ui_kit::Text::Note("pcb_models_state"));
        ui_kit::text(ui, tr!("ui.pcb_models.library_help"), ui_kit::Text::Note("pcb_models_help"));
    });
}

#[cfg(not(all(feature = "crafts", not(target_arch = "wasm32"))))]
fn body(_app: &mut SolveApp, ui: &mut egui::Ui, _craft: Craft) {
    ui_kit::text(ui, tr!("ui.craft_workspace.not_built"), ui_kit::Text::Note("craft_settings_unavailable"));
}

/// Where `craft` keeps its settings: `crafts/<id>` in SolidCraft's settings folder, made when
/// missing. `None` without a settings folder (they then last for the session).
#[cfg(all(feature = "crafts", not(target_arch = "wasm32")))]
pub(crate) fn dir(craft: Craft) -> Option<std::path::PathBuf> {
    let dir = solidcraft_engine::plugin::user_storage::settings_dir()?.join("crafts").join(craft.id());
    match std::fs::create_dir_all(&dir) {
        Ok(()) => Some(dir),
        Err(e) => {
            log::warn!("{}: {e}", dir.display());
            None
        }
    }
}
