//! #5352: the Post window is resizable, so egui grows it to its content each
//! frame. Once the declared options overflow their list, the list must not
//! take that growth: Apply keeps its place from frame to frame, and a click
//! aimed at it lands.
//!
//! Provenance: our own window law; no vendor material consulted.

use camcraft_app::commands::SetSetupPost;
use camcraft_app::post::options::OptionValue;
use camcraft_app::schema::PostRef;
use camcraft_app::setup_post_options;
use egui::accesskit::Role;
use egui::Vec2;
use egui_kittest::kittest::Queryable;

use super::post_dialog_tests::{frame, postable_face};
use crate::egui_app::test_harness::Harness;
use crate::state::CommandKind;

#[test]
fn apply_stays_put_while_a_posts_options_overflow_the_list() {
    let mut state = postable_face();
    let post = PostRef::Named("Doosan DNM".into());
    state.history.execute(&state.world,
        SetSetupPost::new(&state.world, "Setup1", Some(post.clone())).expect("own post"));
    state.pending.push_back(CommandKind::PostProgramDialog);
    state.drain_actions();
    let dlg = state.post_dialog.as_mut().expect("dialog");
    assert_eq!(dlg.post, post, "the dialog shows the setup's own post");
    dlg.values.insert("writeVersion".into(), OptionValue::Bool(true));
    // The Doosan post declares 16 options, more than the dialog's opening
    // height holds. 1100 px high, the list's cap (78% of the height) leaves the
    // window several frames of growth, as in the dialog tests beside this one.
    let mut h = Harness::builder().with_size(Vec2::new(1100.0, 1100.0)).build_ui_state(frame, state);
    h.run();
    let settled = h.get_by_role_and_label(Role::Button, "Apply").rect();
    for n in 1..=3 {
        h.run_steps(1);
        let now = h.get_by_role_and_label(Role::Button, "Apply").rect();
        assert_eq!(now, settled, "Apply moved on frame {n} after the dialog settled");
    }
    h.get_by_role_and_label(Role::Button, "Apply").click();
    h.run_steps(2);
    let doc = setup_post_options::script_document(&h.state().world);
    let key = setup_post_options::post_key(&post);
    assert_eq!(doc.for_post(&key).get("writeVersion"), Some(&OptionValue::Bool(true)), "the click on Apply applies the option");
}
