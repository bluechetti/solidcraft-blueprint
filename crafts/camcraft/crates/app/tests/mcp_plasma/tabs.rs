//! #4585: holding tabs on the plasma profile over MCP - the params patch
//! sets automatic and manual tabs through the undoable edit, a bad
//! number is refused by name and changes nothing, the generated cut is
//! lit once per stretch between the tabs, the plasma laws read it, the
//! project file keeps the tabs, and the post strikes the torch per
//! stretch.

use super::*;

fn auto_tabs() -> Value {
    json!({ "tabs": { "width": 2.0, "auto": { "count": 4 } } })
}

#[test]
fn plasma_mcp_sets_automatic_tabs_undoably_and_refuses_bad_numbers_by_name() {
    let dir = tmp_dir("tabs-edit");
    let mut c = plasma_job(&dir);
    let kinds = c.ok("list_operation_types", json!({})).to_string();
    assert!(kinds.contains("tabs"), "list_operation_types names the tabs");
    let before = c.params();
    c.ok("edit_operation", json!({ "name": "Plasma1", "params": auto_tabs() }));
    let p = c.params();
    assert_eq!(p["tabs"]["auto"], json!({ "count": 4 }), "{p}");
    assert_eq!(p["tabs"]["width"], json!(2.0), "{p}");
    c.ok("undo", json!({}));
    assert_eq!(c.params(), before, "one undo step clears the tabs");
    let job = c.ok("get_job", json!({}));
    let why = c.refused("edit_operation", json!({ "name": "Plasma1", "params": { "tabs": { "width": 0.0, "auto": { "count": 4 } } } }));
    assert!(why.contains("tab width"), "{why}");
    let why = c.refused("edit_operation", json!({ "name": "Plasma1", "params": { "tabs": { "width": 2.0 } } }));
    assert!(why.contains("tab"), "{why}");
    assert_eq!(c.ok("get_job", json!({})), job, "a refused edit changes nothing");
    std::fs::remove_dir_all(dir).expect("clean temporary files");
}

#[test]
fn plasma_mcp_tabbed_outline_generates_verifies_saves_reopens_and_posts_a_torch_per_stretch() {
    let dir = tmp_dir("tabs-post");
    let mut c = plasma_job(&dir);
    c.ok("edit_operation", json!({ "name": "Plasma1", "params": auto_tabs() }));
    let generated = c.ok("generate", json!({ "name": "Plasma1" }));
    assert_eq!(generated["generated"][0]["status"], json!("ok"), "{generated}");
    assert!(generated.to_string().contains("4 tab(s)"), "{generated}");
    let verified = c.ok("verify", json!({}));
    assert_eq!(verified["ok"], json!(true), "{verified}");
    assert_eq!(verified["gate"]["problems"], json!([]));
    let file = dir.join("tabs.camproj");
    c.ok("save_project", json!({ "path": file }));
    let mut d = Client::new();
    d.ok("open_project", json!({ "path": file }));
    assert_eq!(d.params(), c.params(), "the tabs round-trip the project file");
    assert_eq!(d.ok("get_job", json!({}))["operations"][0]["status"], json!("ok"), "the cached tabbed cut loads");
    let out = dir.join("tabs.nc");
    let posted = d.ok("post", json!({ "post": POST, "output": out }));
    assert!(posted["lines"].as_u64().is_some_and(|n| n > 0), "{posted}");
    let nc = std::fs::read_to_string(&out).expect("posted file");
    // The hole is lit once; the outline once per stretch between its 4 tabs.
    assert_eq!(nc.lines().filter(|line| *line == "M200").count(), 5, "{nc}");
    std::fs::remove_dir_all(dir).expect("clean temporary files");
}

/// #4585 review: one tab leaves one stretch - one torch span for the
/// outline, which does not close on itself. The record marks it held, so
/// the plasma laws read a closed, tabbed cut and the post is not blocked.
#[test]
fn plasma_mcp_outline_held_by_one_tab_verifies_reopens_and_posts() {
    let dir = tmp_dir("tabs-one");
    let mut c = plasma_job(&dir);
    c.ok("edit_operation", json!({ "name": "Plasma1", "params": { "tabs": { "width": 4.0, "auto": { "count": 1 } } } }));
    let generated = c.ok("generate", json!({ "name": "Plasma1" }));
    assert_eq!(generated["generated"][0]["status"], json!("ok"), "{generated}");
    assert!(generated.to_string().contains("1 tab(s)"), "{generated}");
    let verified = c.ok("verify", json!({}));
    assert_eq!(verified["ok"], json!(true), "{verified}");
    assert_eq!(verified["gate"]["problems"], json!([]));
    let file = dir.join("one-tab.camproj");
    c.ok("save_project", json!({ "path": file }));
    let mut d = Client::new();
    d.ok("open_project", json!({ "path": file }));
    assert_eq!(d.ok("get_job", json!({}))["operations"][0]["status"], json!("ok"), "the cached one-stretch cut loads");
    let out = dir.join("one-tab.nc");
    d.ok("post", json!({ "post": POST, "output": out }));
    let nc = std::fs::read_to_string(&out).expect("posted file");
    // The hole is lit once; the outline once, for its one stretch.
    assert_eq!(nc.lines().filter(|line| *line == "M200").count(), 2, "{nc}");
    std::fs::remove_dir_all(dir).expect("clean temporary files");
}
