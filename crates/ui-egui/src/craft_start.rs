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
    /// The body a click picked: the page draws once saying so, then hands it over. Handing over
    /// takes a few hundred ms (a study, a CAM setup or a board made), which would otherwise pass
    /// with the page frozen and nothing said (P15).
    taking: Option<(Craft, String, bool)>,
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
    // The picked body goes in once the page has been drawn saying so.
    if let Some((c, name, drawn)) = app.craft_workspaces.start.taking.clone()
        && c == craft
        && drawn
    {
        app.craft_workspaces.start.taking = None;
        take(app, craft, &name);
        ui.ctx().request_repaint();
    }
    let taking = app.craft_workspaces.start.taking.as_ref().filter(|(c, _, _)| *c == craft).map(|(_, name, _)| name.clone());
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
    let busy = taking.as_ref().map(|body| tr!("ui.craft_start.picking", workspace = solidcraft_ui_text::tr_label(craft.label()), body = body).to_string());
    let picked = draw(app, ui, craft, title, &lines, &shown, &runs, busy.as_deref());
    if let Some(state) = app.craft_workspaces.start.taking.as_mut() {
        state.2 = true;
        ui.ctx().request_repaint();
    }
    match picked {
        Some(Pick::Body(name)) => {
            app.craft_workspaces.start.taking = Some((craft, name, false));
            ui.ctx().request_repaint();
        }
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
    busy: Option<&str>,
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
        // A body was picked: say what is being made, and take no other click meanwhile.
        if let Some(busy) = busy {
            ui.horizontal(|ui| {
                ui.add(egui::Spinner::new().size(t.font_body));
                ui.label(egui::RichText::new(busy).size(t.font_body).color(t.text));
            });
            crate::scenario::publish_rect("craft_start:busy", ui.min_rect());
            ui.add_space(t.space_8);
            ui.disable();
        }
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

#[cfg(all(test, feature = "crafts", not(target_arch = "wasm32")))]
mod tests {
    use super::*;

    /// A body picked on Simulate's page: the next frame says what is being made, with no study
    /// yet; the one after makes it (P16).
    #[test]
    fn a_picked_body_is_said_for_a_frame_before_it_goes_in() {
        let mut h = crate::scenario::Harness::new();
        let made = h.app.run("solid.box", json!({"length": 60, "width": 40, "height": 8, "corner": [0, 0, 0], "body_name": "Plate"}));
        assert!(made.is_ok(), "the plate: {made:?}");
        crate::workspace::enter(&mut h.app, "simulate").unwrap();
        h.frames(3);
        assert!(crate::scenario::rect_of("craft_start:body:Plate").is_some(), "the page offers the plate");
        let linked = |h: &mut crate::scenario::Harness| crate::craft_link::linked_design(&h.app, Craft::Simulate).is_some();
        h.app.craft_workspaces.start.taking = Some((Craft::Simulate, "Plate".into(), false));
        h.frame();
        assert!(matches!(h.app.craft_workspaces.start.taking, Some((Craft::Simulate, _, true))), "drawn saying so");
        assert!(crate::scenario::rect_of("craft_start:busy").is_some(), "the page says what is being opened");
        assert!(!linked(&mut h), "nothing made yet");
        h.frame();
        assert!(h.app.craft_workspaces.start.taking.is_none(), "handed over");
        for _ in 0..30 {
            if linked(&mut h) {
                break;
            }
            h.frame();
        }
        assert!(linked(&mut h), "then the study is made");
    }
}
