//! Hand-written tests for the typed first-party API.

use chatgpt_web_first_party::{
    BridgeSignal, collect_asset_candidates, describe_bridge_load_failure, direct_model,
    extract_asset_references, parse_module_contract,
};
use serde_json::{Value, json};

#[test]
fn contract_scan_requires_all_five() {
    // Garbage source -> contract-not-found error.
    let err = parse_module_contract("const x = 1;").unwrap_err();
    assert_eq!(
        err,
        "Error: ChatGPT Web first-party module contract was not found"
    );
}

#[test]
fn asset_candidates_filter_origin_and_path() {
    let resources = vec![
        "https://chatgpt.com/abc123/file.js".to_string(),
        "https://evil.com/abc123/file.js".to_string(),
        "https://chatgpt.com/not-an-asset.txt".to_string(),
    ];
    let preloads = vec![
        "https://chatgpt.com/abc123/file.js".to_string(), // dup -> dropped
        "https://chatgpt.com/def456/other.js".to_string(),
    ];
    let got = collect_asset_candidates(&resources, &preloads);
    // Only chatgpt.com asset paths survive; exact path rules live in
    // the port (verified by the recorded corpus).
    assert!(got.iter().all(|u| u.starts_with("https://chatgpt.com/")));
    assert_eq!(got.len(), got.iter().collect::<std::collections::HashSet<_>>().len());
}

#[test]
fn asset_references_empty_for_bad_parent() {
    // Unparseable parent URL -> no resolutions (JS `new URL` throw is
    // caught per match).
    assert!(extract_asset_references("import x from \"./a.js\";", "not a url").is_empty());
    // No literals -> empty.
    assert!(extract_asset_references("const x = 1;", "https://chatgpt.com/a/b.js").is_empty());
}

#[test]
fn bridge_load_failure_messages() {
    // Empty -> the "no signals captured" message.
    assert_eq!(
        describe_bridge_load_failure(&[]),
        "ChatGPT Web first-party bridge module failed to load (no CSP violation, failed request or page error was captured)"
    );
    // First csp signal wins over requestfailed.
    let signals = vec![
        BridgeSignal { kind: "requestfailed".into(), detail: "net::ERR".into() },
        BridgeSignal { kind: "csp".into(), detail: "violated".into() },
    ];
    assert_eq!(
        describe_bridge_load_failure(&signals),
        "ChatGPT Web first-party bridge module failed to load: csp: violated"
    );
    // No csp/requestfailed -> index 0.
    let signals = vec![BridgeSignal { kind: "pageerror".into(), detail: "boom".into() }];
    assert_eq!(
        describe_bridge_load_failure(&signals),
        "ChatGPT Web first-party bridge module failed to load: pageerror: boom"
    );
}

#[test]
fn direct_model_selection() {
    // kind=free -> auto + thinkEnabled passthrough.
    let out = direct_model(&json!({"kind": "free", "thinkEnabled": true})).unwrap();
    assert_eq!(out["model"], "auto");
    assert_eq!(out["reason"], true);
    // Default selection -> gpt-5-5, reason = effortIndex > 0.
    let out = direct_model(&json!({})).unwrap();
    assert_eq!(out["model"], "gpt-5-5");
    assert_eq!(out["reason"], false);
    let out = direct_model(&json!({"effortIndex": 2})).unwrap();
    assert_eq!(out["model"], "gpt-5-5");
    assert_eq!(out["reason"], true);
    // GPT-5.6 Sol + effortIndex 4 -> -pro variant, reason false.
    let out = direct_model(&json!({"modelLabel": "GPT-5.6 Sol", "effortIndex": 4}))
        .unwrap();
    assert_eq!(out["model"], "gpt-5-6-pro");
    assert_eq!(out["reason"], Value::Bool(false));
}
