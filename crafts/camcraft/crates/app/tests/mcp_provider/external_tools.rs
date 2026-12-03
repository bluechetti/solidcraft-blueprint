//! #3812: external tools in each provider's format, under names that no
//! built-in tool can have.

use super::live_tools;
use camcraft_app::mcp::external_tools::{ExternalTool, SEPARATOR, check_server_id, from_list};
use camcraft_app::mcp::provider::{Provider, ToolSet, tools_with_external};
use serde_json::{Value, json};

const PROVIDERS: [Provider; 4] =
    [Provider::Anthropic, Provider::OpenAiChat, Provider::OpenAiResponses, Provider::Gemini];

fn listed(rows: &[Value]) -> (Vec<ExternalTool>, Vec<String>) {
    from_list("solidcraft", rows).expect("a legal id")
}

#[test]
fn external_tools_map_to_every_provider_with_the_prefix() {
    let (tools, refused) = listed(&[
        json!({"name":"bare","inputSchema":{"type":"object"}}),
        json!({"name":"rich","description":"Rich.","inputSchema":{
            "$schema":"https://json-schema.org/draft/2020-12/schema",
            "type":"object",
            "$defs":{"size":{"type":["number","null"],"$comment":"mm"}},
            "properties":{"width":{"$ref":"#/$defs/size"}},
            "additionalProperties":{"type":["string","null"]}
        }}),
    ]);
    assert!(refused.is_empty(), "{refused:?}");
    for provider in PROVIDERS {
        let payload = tools_with_external(provider, ToolSet::Core, &tools);
        let rows = if provider == Provider::Gemini {
            assert_eq!(payload.len(), 1, "one functionDeclarations wrapper");
            payload[0]["functionDeclarations"].as_array().expect("rows").clone()
        } else {
            payload
        };
        let find = |name: &str| {
            let schema = |row: &Value| match provider {
                Provider::Anthropic => row["input_schema"].clone(),
                Provider::OpenAiChat => row["function"]["parameters"].clone(),
                Provider::OpenAiResponses => row["parameters"].clone(),
                Provider::Gemini => row["parametersJsonSchema"].clone(),
            };
            let body = |row: &Value| if provider == Provider::OpenAiChat { row["function"].clone() } else { row.clone() };
            let row = rows.iter().find(|r| body(r)["name"] == name).unwrap_or_else(|| panic!("{provider:?} {name}"));
            (body(row), schema(row))
        };
        let (_, bare) = find("solidcraft__bare");
        assert_eq!(bare, json!({"type":"object","properties":{}}), "{provider:?}: properties is stated");
        let (row, rich) = find("solidcraft__rich");
        assert_eq!(row["description"], "Rich.");
        assert_eq!(rich["properties"], json!({"width":{"$ref":"#/$defs/size"}}), "{provider:?}");
        if provider == Provider::Gemini {
            assert!(rich.get("$schema").is_none());
            let size = &rich["$defs"]["size"];
            assert_eq!(size["anyOf"], json!([{"type":"number"},{"type":"null"}]));
            assert_eq!(rich["additionalProperties"], json!({"anyOf":[{"type":"string"},{"type":"null"}]}));
        } else {
            assert_eq!(rich["$defs"]["size"]["type"], json!(["number", "null"]));
            assert_eq!(rich["additionalProperties"], json!({"type":["string","null"]}));
        }
        if matches!(provider, Provider::OpenAiChat | Provider::OpenAiResponses) {
            assert_eq!(row["strict"], false, "optional fields stay optional");
        }
    }
}

/// The external rows come after the built-in ones, which keep the order
/// and the names of the live `tools/list`.
#[test]
fn external_tools_follow_the_built_in_tools_in_order() {
    let live: Vec<Value> = live_tools().iter().map(|t| t["name"].clone()).collect();
    let (tools, _) = listed(&[json!({"name":"echo","inputSchema":{"type":"object"}})]);
    for provider in PROVIDERS {
        let payload = tools_with_external(provider, ToolSet::Full, &tools);
        let rows = match provider {
            Provider::Gemini => payload[0]["functionDeclarations"].as_array().expect("rows").clone(),
            _ => payload,
        };
        let names: Vec<Value> = rows
            .iter()
            .map(|r| if provider == Provider::OpenAiChat { r["function"]["name"].clone() } else { r["name"].clone() })
            .collect();
        let (last, built_in) = names.split_last().expect("rows");
        assert_eq!(built_in, live.as_slice(), "{provider:?}");
        assert_eq!(last, "solidcraft__echo", "{provider:?}");
    }
}

#[test]
fn external_names_never_shadow_a_built_in() {
    let built_in = live_tools();
    for tool in &built_in {
        let name = tool["name"].as_str().expect("name");
        assert!(!name.contains(SEPARATOR), "{name} looks like an external name");
    }
    // Every built-in name, offered by a server, gets the prefix.
    let (tools, refused) = listed(&built_in);
    assert!(refused.is_empty() && tools.len() == built_in.len(), "{refused:?}");
    for (tool, row) in tools.iter().zip(&built_in) {
        assert_eq!(tool.remote_name(), row["name"]);
        assert_eq!(tool.full_name().split_once(SEPARATOR), Some(("solidcraft", tool.remote_name())));
    }
    for id in ["", "1a", "-a", "a_b", "a__b", "a.b", "a b", "\u{e4}", &"a".repeat(33)] {
        assert!(check_server_id(id).is_err(), "{id:?}");
        assert!(from_list(id, &[]).is_err(), "{id:?}");
    }
}

#[test]
fn a_bad_external_tool_is_refused_and_hides_no_other() {
    let object = json!({"type":"object"});
    let bad = [
        json!({"inputSchema":object}),
        json!({"name":"","inputSchema":object}),
        json!({"name":"a b","inputSchema":object}),
        json!({"name":"a.b","inputSchema":object}),
        json!({"name":"n".repeat(60),"inputSchema":object}),
        json!({"name":"no_schema"}),
        json!({"name":"not_object","inputSchema":{"type":"string"}}),
        json!({"name":"top","inputSchema":{"type":"object","oneOf":[{}]}}),
        json!({"name":"props","inputSchema":{"type":"object","properties":[]}}),
        json!({"name":"remote","inputSchema":{"type":"object","properties":{"a":{"$ref":"https://example.com/s"}}}}),
        json!({"name":"dangling","inputSchema":{"type":"object","properties":{"a":{"$ref":"#/$defs/none"}}}}),
        json!("text"),
    ];
    let mut rows = vec![json!({"name":"good","inputSchema":object})];
    rows.extend(bad.iter().cloned());
    rows.push(json!({"name":"good","inputSchema":object}));
    rows.push(json!({"name":"later","inputSchema":object}));
    let (tools, refused) = listed(&rows);
    let names: Vec<_> = tools.iter().map(ExternalTool::full_name).collect();
    assert_eq!(names, ["solidcraft__good", "solidcraft__later"]);
    assert_eq!(refused.len(), bad.len() + 1, "{refused:?}");
    assert!(refused.iter().any(|r| r.contains("solidcraft__good") && r.contains("twice")), "{refused:?}");
}
