//! SolidCraft's own page in place of a Craft's start page: what the Craft works on, offered from
//! the open design. All three start the same way, from the design's bodies: Manufacture and
//! Simulate take a body (the live B-rep, meshed in memory for CamCraft, as the Simulate link hands
//! it to FieldCraft), and Electronics makes its board from the body's largest flat face. Nothing
//! is taken without a click, so the page always shows which body goes in, even when the design
//! has only one. Electronics can also start a schematic or an empty board. The Crafts' own start
//! pages are never shown.

use serde_json::json;

use crate::SolveApp;
use crate::craft_workspaces::Craft;

/// What the pages remember for the window.
#[derive(Default)]
pub(crate) struct State {
    /// The page was left for the Craft's own Open (its chooser is answered while it draws).
    passed: [bool; 3],
}

/// What a click on the page asks for.
enum Pick {
    Body(String),
    Run(&'static str),
}

/// Draw the page in place of `craft` when it has nothing to work on. Returns whether it did.
pub(crate) fn page(app: &mut SolveApp, ui: &mut egui::Ui, craft: Craft) -> bool {
    let i = craft.index();
    let linking = (craft == Craft::Simulate && app.craft_workspaces.link.pending())
        || (craft == Craft::Electronics && crate::pcb_link::pending(app));
    if linking || app.craft_workspaces.start.passed[i] || app.craft_workspaces.hosts.has_work(craft) {
        return false;
    }
    let bodies = bodies(app);
    let (title, lines, runs): (&str, Vec<&str>, Vec<(&'static str, &str)>) = match craft {
        Craft::Manufacture if bodies.is_empty() => {
            (tr!("ui.craft_start.machine_none"), vec![tr!("ui.craft_start.machine_none_body")], Vec::new())
        }
        Craft::Manufacture => (tr!("ui.craft_start.machine"), vec![tr!("ui.craft_start.machine_body")], Vec::new()),
        Craft::Simulate if bodies.is_empty() => (
            tr!("ui.craft_start.simulate_none"),
            vec![tr!("ui.craft_start.simulate_none_body")],
            vec![("file.open", tr!("ui.craft_start.open_study"))],
        ),
        Craft::Simulate => (
            tr!("ui.craft_start.simulate"),
            vec![tr!("ui.craft_start.simulate_body")],
            vec![("file.open", tr!("ui.craft_start.open_study"))],
        ),
        Craft::Electronics => (
            tr!("ui.craft_start.board"),
            vec![if bodies.is_empty() { tr!("ui.craft_start.board_body") } else { tr!("ui.craft_start.board_from_body") }],
            vec![
                ("project.new", tr!("ui.craft_start.new_schematic")),
                ("new_board", tr!("ui.craft_start.new_board")),
                ("open", tr!("ui.craft_start.open_board")),
            ],
        ),
    };
    // Electronics lists the bodies with a flat face to make a board from.
    let shown: Vec<String> = if craft == Craft::Electronics {
        bodies.into_iter().filter(|b| crate::craft_send::board_face(app, std::slice::from_ref(b)).is_some()).collect()
    } else {
        bodies
    };
    match draw(app, ui, craft, title, &lines, &shown, &runs) {
        Some(Pick::Body(name)) => take(app, craft, &name),
        Some(Pick::Run(id)) => {
            if craft != Craft::Electronics {
                app.craft_workspaces.start.passed[i] = true;
            }
            app.craft_workspaces.hosts.queue(craft, id);
            ui.ctx().request_repaint();
        }
        None => {}
    }
    true
}

/// The design's bodies, as the browser lists them.
fn bodies(app: &SolveApp) -> Vec<String> {
    let world = crate::open_meshing::session_world(&app.session);
    world.bodies.iter().map(|b| b.name.clone()).filter(|n| !app.session.body_removed_later(n)).collect()
}

/// Hand body `name` to `craft`; a refusal is said in the status line.
fn take(app: &mut SolveApp, craft: Craft, name: &str) {
    let result = match craft {
        Craft::Manufacture => crate::cam_link::send(app, name, None, true).map(drop),
        Craft::Simulate => crate::craft_link::simulate(app, &json!({"body": name})).map(drop),
        Craft::Electronics => match crate::craft_send::board_face(app, &[name.to_owned()]) {
            Some((body, face)) => crate::pcb_link::board_from_face(app, &body, face).map(drop),
            None => Err(tr!("ui.craft_send.no_flat_face").to_owned()),
        },
    };
    match result {
        Ok(()) => crate::craft_keep::claim(app),
        Err(why) => app.set_status(why, true),
    }
}

/// The page: the Craft's icon, a title, what to do, a button for each body and each `runs`, and
/// the way back to Design.
fn draw(
    app: &mut SolveApp,
    ui: &mut egui::Ui,
    craft: Craft,
    title: &str,
    lines: &[&str],
    bodies: &[String],
    runs: &[(&'static str, &str)],
) -> Option<Pick> {
    let t = solidcraft_theme::Tokens::get();
    let rect = ui.max_rect();
    crate::scenario::publish_rect(&format!("craft_start:{}", craft.id()), rect);
    ui.painter().rect_filled(rect, 0, t.panel);
    let width = (t.space_24 * 18.0).min(rect.width() - 2.0 * t.space_24).max(t.space_24 * 6.0);
    let column = egui::Rect::from_center_size(rect.center(), egui::vec2(width, rect.height()));
    let mut page = ui.new_child(egui::UiBuilder::new().id_salt(("craft_start", craft.id())).max_rect(column));
    let mut picked = None;
    let mut back = false;
    page.add_space((rect.height() * 0.2).max(t.space_24));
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
        for name in bodies.iter().take(12) {
            let button = wide_button(ui, &format!("body:{name}"), name, crate::ui_kit::Button::Primary);
            if published(button, &format!("body:{name}")).clicked() {
                picked = Some(Pick::Body(name.clone()));
            }
            ui.add_space(t.space_6);
        }
        for (id, label) in runs {
            let style = if bodies.is_empty() && *id == runs[0].0 { crate::ui_kit::Button::Primary } else { crate::ui_kit::Button::Normal };
            let button = wide_button(ui, &format!("run:{id}"), label, style);
            if published(button, &format!("run:{id}")).clicked() {
                picked = Some(Pick::Run(id));
            }
            ui.add_space(t.space_6);
        }
        ui.add_space(t.space_8);
        back = wide_button(ui, "back", tr!("ui.craft_workspace.back"), crate::ui_kit::Button::Normal).clicked();
    });
    if back && let Err(reason) = crate::workspace::enter(app, "design") {
        app.set_status(reason, true);
    }
    picked
}

/// `response`, its rect published as `craft_start:<name>` for scripts and agents to click.
fn published(response: egui::Response, name: &str) -> egui::Response {
    crate::scenario::publish_target(&format!("craft_start:{name}"), response.rect);
    response
}

/// One of the page's buttons: all as wide as each other, one under the next.
fn wide_button(ui: &mut egui::Ui, id: &str, label: &str, style: crate::ui_kit::Button) -> egui::Response {
    let t = solidcraft_theme::Tokens::get();
    let width = (t.space_24 * 10.0).min(ui.available_width());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, t.control_height), egui::Sense::hover());
    crate::ui_kit::button_at(ui, &format!("craft_start_{id}"), rect, label, style)
}
