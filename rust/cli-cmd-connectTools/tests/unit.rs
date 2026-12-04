//! Typed unit tests for `resolve_tools`, `tool_infos`, `CLAUDE_MODELS`
//! and `strip_trailing_commas` covering the semantics of
//! `cli/src/cli/commands/connectTools.js`.

use cli_cmd_connectTools::{
    CLAUDE_MODELS, TOOL_IDS, ToolInfo, resolve_tools, strip_trailing_commas, tool_infos,
};
use serde_json::json;

fn ids(tools: &[ToolInfo]) -> Vec<&'static str> {
    tools.iter().map(|t| t.id).collect()
}

#[test]
fn resolves_all_tools_in_declaration_order() {
    let tools = resolve_tools(&json!(["all"])).unwrap();
    assert_eq!(ids(&tools), TOOL_IDS.to_vec());
    assert_eq!(tools.len(), 9);
    // Spot-check projections.
    let omp = tools.iter().find(|t| t.id == "omp").unwrap();
    assert_eq!(omp.needs_model, Some(false));
    assert_eq!(omp.route, None);
    let codex = tools.iter().find(|t| t.id == "codex").unwrap();
    assert_eq!(codex.route, Some("codex-settings"));
    assert_eq!(codex.name, "OpenAI Codex CLI");
}

#[test]
fn string_list_iterates_code_points() {
    // A string iterates as code points: "" yields nothing; any non-empty
    // string hits unknown single-char tool ids.
    assert_eq!(resolve_tools(&json!("")).unwrap(), vec![]);
    let err = resolve_tools(&json!("p")).unwrap_err();
    assert!(err.starts_with("Unknown tool \"p\""), "{err}");
    // Multi-char strings fail on the FIRST char.
    let err = resolve_tools(&json!("pi")).unwrap_err();
    assert!(err.starts_with("Unknown tool \"p\""), "{err}");
}

#[test]
fn coercion_trim_case_and_aliases() {
    // String()/trim()/toLowerCase() per element.
    let tools = resolve_tools(&json!(["  CLAUDE  ", "claude-code", "KILO"])).unwrap();
    assert_eq!(ids(&tools), vec!["claude", "kilo"]);
    // Output order is TOOLS declaration order: droid, kilo, pi, omp.
    assert_eq!(
        ids(
            &resolve_tools(&json!(["factory", "kilocode", "oh-my-pi", "pi-coding-agent"]))
                .unwrap()
        ),
        vec!["droid", "kilo", "pi", "omp"]
    );
    let tools = resolve_tools(&json!(["factory", "kilocode", "oh-my-pi", "pi-coding-agent"]))
        .unwrap();
    assert_eq!(tools[2].id, "pi");
    assert_eq!(tools[2].route, Some("pi-settings"));
    assert_eq!(tools[3].id, "omp");
    assert_eq!(tools[3].needs_model, Some(false));
}

#[test]
fn non_string_elements_coerce() {
    // numbers/bools/null/objects all String()-coerce; none are tools.
    let err = resolve_tools(&json!([1])).unwrap_err();
    assert_eq!(
        err,
        "Unknown tool \"1\". Supported: claude, codex, opencode, droid, crush, kilo, cline, pi, omp, all"
    );
    let err = resolve_tools(&json!([true])).unwrap_err();
    assert!(err.starts_with("Unknown tool \"true\""), "{err}");
    let err = resolve_tools(&json!([null])).unwrap_err();
    assert!(err.starts_with("Unknown tool \"null\""), "{err}");
    let err = resolve_tools(&json!([{}])).unwrap_err();
    assert!(err.starts_with("Unknown tool \"[object Object]\""), "{err}");
    // arrays inside the list join with commas.
    let err = resolve_tools(&json!([["a", "b"]])).unwrap_err();
    assert!(err.starts_with("Unknown tool \"a,b\""), "{err}");
    // [null] inside → "" → skipped as empty.
    assert_eq!(resolve_tools(&json!([[null]])).unwrap(), vec![]);
}

#[test]
fn empty_and_dedupe() {
    assert_eq!(resolve_tools(&json!([])).unwrap(), vec![]);
    assert_eq!(resolve_tools(&json!(["", "   "])).unwrap(), vec![]);
    // duplicates collapse; "all" dedupes against explicit ids.
    let tools = resolve_tools(&json!(["pi", "pi", "all", "PI"])).unwrap();
    assert_eq!(ids(&tools), TOOL_IDS.to_vec());
}

#[test]
fn non_iterable_inputs_error() {
    for v in [json!(0), json!(null), json!(true), json!({}), json!(1.5)] {
        assert_eq!(resolve_tools(&v).unwrap_err(), "list is not iterable", "{v}");
    }
}

#[test]
fn tool_metadata() {
    assert_eq!(tool_infos().len(), 9);
    assert_eq!(CLAUDE_MODELS.len(), 4);
    assert_eq!(CLAUDE_MODELS[0].flag, "fable");
    assert_eq!(CLAUDE_MODELS[3].env_key, "ANTHROPIC_DEFAULT_HAIKU_MODEL");
}

#[test]
fn strips_trailing_commas() {
    assert_eq!(strip_trailing_commas("{\"a\":1,}"), "{\"a\":1}");
    assert_eq!(strip_trailing_commas("[1,2, ]"), "[1,2 ]");
    assert_eq!(strip_trailing_commas("{\"a\":\"x,}\"}"), "{\"a\":\"x,}\"}");
    assert_eq!(strip_trailing_commas("{\"a\":\"\\\"}\",}"), "{\"a\":\"\\\"}\"}");
    assert_eq!(strip_trailing_commas("plain"), "plain");
    // ",}" is a trailing-comma match → the comma is dropped.
    assert_eq!(strip_trailing_commas("{,}"), "{}");
    // A comma NOT before }/] survives.
    assert_eq!(strip_trailing_commas("{\"a\":1,\"b\":2}"), "{\"a\":1,\"b\":2}");
}
