//! A 2D Pocket on picked DXF sketch chains, driven over the MCP tools (#1867).
//! Gate map: covers app::mcp (tools, edit, pick, features, sketch_tools,
//! post_tools, job), app::operation (area_sketch, job, generate).
//! Provenance: synthetic ASCII DXF fixtures and planar geometry.

use camcraft_app::mcp::Server;
use serde_json::{json, Map, Value};

use super::{tmp_dir, write_dxf};

const TOOL: &str = "EM-0400-2FL";

/// The small MCP client of `tests/mcp_dxf.rs`.
struct Client {
    server: Server,
    next: i64,
}

impl Client {
    fn call(&mut self, name: &str, args: Value) -> (bool, Value) {
        let id = self.next;
        self.next += 1;
        let msg = json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": name, "arguments": args } });
        let reply = self.server.handle(&msg).expect("a request gets a response");
        let result = &reply["result"];
        let is_err = result["isError"] == json!(true);
        let body = if is_err { result["content"][0]["text"].clone() } else { result["structuredContent"].clone() };
        (is_err, body)
    }

    fn ok(&mut self, name: &str, args: Value) -> Value {
        let (err, body) = self.call(name, args);
        assert!(!err, "{name} refused: {body}");
        body
    }

    fn refused(&mut self, name: &str, args: Value) -> String {
        let (err, body) = self.call(name, args);
        assert!(err, "{name} should have refused, got {body}");
        body.as_str().unwrap_or_default().to_owned()
    }
}

/// A 300 x 240 x 10 mm sheet stock and one 4 mm endmill, and no drawing yet.
fn sheet_client() -> Client {
    let mut c = Client { server: Server::new(), next: 1 };
    c.ok("set_stock", json!({ "box": { "dx": 300.0, "dy": 240.0, "dz": 10.0 } }));
    c.ok("add_tool", json!({ "catalog": TOOL }));
    c
}

/// A closed LWPOLYLINE rectangle on a layer, in mm.
fn rect(layer: &str, x0: f64, x1: f64, y0: f64, y1: f64) -> String {
    format!(
        "0\nLWPOLYLINE\n8\n{layer}\n90\n4\n70\n1\n10\n{x0}\n20\n{y0}\n10\n{x1}\n20\n{y0}\n10\n{x1}\n20\n{y1}\n10\n{x0}\n20\n{y1}\n"
    )
}

/// An open LWPOLYLINE of three points on a layer, in mm.
fn open_line(layer: &str) -> String {
    format!("0\nLWPOLYLINE\n8\n{layer}\n90\n3\n70\n0\n10\n0\n20\n0\n10\n30\n20\n0\n10\n30\n20\n20\n")
}

/// A CIRCLE on a layer, in mm.
fn circle(layer: &str, cx: f64, cy: f64, r: f64) -> String {
    format!("0\nCIRCLE\n8\n{layer}\n10\n{cx}\n20\n{cy}\n40\n{r}\n")
}

/// A complete ASCII DXF in mm ($INSUNITS 4) with the given entities.
fn drawing(entities: &[String]) -> String {
    let body: String = entities.concat();
    format!("0\nSECTION\n2\nHEADER\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n{body}0\nENDSEC\n0\nEOF\n")
}

/// A height at the top face of the stock, offset in mm.
fn stock_height(offset: f64) -> Value {
    json!({ "reference": "top_of_stock", "offset": offset })
}

/// The id of the first listed chain on a layer.
fn chain_on(list: &Value, layer: &str) -> String {
    let chains = list["chains"].as_array().expect("listed chains");
    let row = chains.iter().find(|r| r["layer"] == json!(layer)).expect("a chain on that layer");
    row["id"].as_str().expect("a chain id").to_owned()
}

/// Pocket heights: the top of the stock, and 3 mm below it. A DXF setup has no model heights.
fn pocket_params() -> Map<String, Value> {
    let mut p = Map::new();
    p.insert("clearance_z".into(), stock_height(10.0));
    p.insert("top_z".into(), stock_height(0.0));
    p.insert("bottom_z".into(), stock_height(-3.0));
    p
}

#[test]
fn over_mcp_a_picked_pocket_generates_verifies_and_posts() {
    let dir = tmp_dir("sketch-area-mcp");
    let mut c = sheet_client();
    let text = drawing(&[rect("cut", 0.0, 60.0, 0.0, 40.0), circle("holes", 30.0, 20.0, 5.0)]);
    let file = write_dxf(&dir, "pocket.dxf", &text);
    c.ok("import_dxf", json!({ "path": file.display().to_string(), "name": "pocket" }));

    // The chain ids of the rectangle and the island, as list_features prints them.
    let list = c.ok("list_features", json!({ "model": "pocket", "kinds": ["chains"] }));
    let outer = chain_on(&list, "cut");
    let island = chain_on(&list, "holes");

    c.ok("add_operation", json!({ "kind": "2D Pocket", "tool": TOOL, "source": "pocket", "name": "Pocket", "params": pocket_params() }));
    c.ok(
        "set_operation_geometry",
        json!({ "operation": "Pocket", "picks": [
            { "model": "pocket", "id": outer },
            { "model": "pocket", "id": island }
        ] }),
    );

    let generated = c.ok("generate", json!({ "name": "Pocket" }));
    assert_eq!(generated["generated"][0]["status"], json!("ok"), "{generated}");
    let report = c.ok("verify", json!({}));
    assert_eq!(report["ok"], json!(true), "a generated pocket passes verify: {report}");

    let nc = dir.join("pocket.nc");
    c.ok("post", json!({ "output": nc.display().to_string(), "post": "Fanuc" }));
    assert!(nc.exists(), "the post wrote the NC file");
}

#[test]
fn over_mcp_an_open_chain_pick_is_refused_by_name() {
    let dir = tmp_dir("sketch-area-mcp-open");
    let mut c = sheet_client();
    let text = drawing(&[rect("cut", 0.0, 60.0, 0.0, 40.0), open_line("open")]);
    let file = write_dxf(&dir, "open.dxf", &text);
    c.ok("import_dxf", json!({ "path": file.display().to_string(), "name": "open" }));

    let list = c.ok("list_features", json!({ "model": "open", "kinds": ["chains"] }));
    let open = chain_on(&list, "open");
    c.ok("add_operation", json!({ "kind": "2D Pocket", "tool": TOOL, "source": "open", "name": "Pocket", "params": pocket_params() }));

    let why = c.refused(
        "set_operation_geometry",
        json!({ "operation": "Pocket", "picks": [{ "model": "open", "id": open }] }),
    );
    assert!(why.contains("is an open chain, and a pocket needs closed chains"), "{why}");

    let why = c.refused("generate", json!({ "name": "Pocket" }));
    assert!(why.contains(". Pick closed chains or a layer to pocket"), "{why}");
    let report = c.ok("verify", json!({}));
    assert_eq!(report["ok"], json!(false), "an operation with no toolpath never passes the post gate");
}
