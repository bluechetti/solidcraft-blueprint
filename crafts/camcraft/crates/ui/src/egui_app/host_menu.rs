//! BluePrint Edition: CamCraft's right-click menus as the host's context menu. Drawn by a host,
//! the browser's row menus and the viewport's menu are SolidCraft's popup surface with its menu
//! rows, headings and separators (`solidcraft_ui_kit::Menu`); standalone, CamCraft paints its own.
//! Provenance: our own design notes.

use egui::{Pos2, Rect};

/// One line of a hosted menu.
pub(crate) enum Row {
    Heading(String),
    Separator,
    Item {
        label: String,
        enabled: bool,
        /// A check mark (a switch or the current choice), when the row has one.
        checked: Option<bool>,
        /// Why a disabled row cannot run, on hover.
        why: Option<String>,
    },
}

impl Row {
    pub(crate) fn item(label: impl Into<String>, enabled: bool) -> Row {
        Row::Item { label: label.into(), enabled, checked: None, why: None }
    }

    pub(crate) fn check(label: impl Into<String>, on: bool) -> Row {
        Row::Item { label: label.into(), enabled: true, checked: Some(on), why: None }
    }
}

/// Draw `rows` as the host's context menu with its top-left at `at`, on its own layer `id`.
/// Returns the row clicked (enabled rows only) and the menu's rect, for the caller's close law.
pub(crate) fn show(ctx: &egui::Context, id: egui::Id, at: Pos2, rows: &[Row]) -> (Option<usize>, Rect) {
    let mut chosen = None;
    let width = solidcraft_ui_kit::LIST_W;
    let area = egui::Area::new(id).fixed_pos(at).order(egui::Order::Foreground).movable(false).constrain(true).show(ctx, |ui| {
        solidcraft_ui_kit::Menu::show(ui, width, |ui| {
            for (k, row) in rows.iter().enumerate() {
                match row {
                    Row::Heading(label) => solidcraft_ui_kit::Menu::heading(ui, label),
                    Row::Separator => solidcraft_ui_kit::Menu::separator(ui),
                    Row::Item { label, enabled, checked, why } => {
                        let handle = format!("cam_menu:{k}");
                        let mut item = solidcraft_ui_kit::MenuItem::new(&handle, label, "");
                        item.enabled = *enabled;
                        item.checked = *checked;
                        item.command_label = false;
                        item.publish_handle = false;
                        let response = item.show(ui);
                        let response = match why {
                            Some(why) => solidcraft_ui_kit::BackingTooltipExt::backing_on_disabled_hover_text(response, why.as_str()),
                            None => response,
                        };
                        if response.clicked() && *enabled {
                            chosen = Some(k);
                        }
                    }
                }
            }
        });
    });
    (chosen, area.response.rect)
}

/// Whether this frame closes an open menu at `panel`: a press outside it, or Escape.
pub(crate) fn dismissed(ctx: &egui::Context, panel: Rect) -> bool {
    ctx.input(|i| {
        i.key_pressed(egui::Key::Escape)
            || (i.pointer.any_pressed() && i.pointer.interact_pos().is_none_or(|pos| !panel.contains(pos)))
    })
}
