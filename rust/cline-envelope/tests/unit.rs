//! Typed unit tests for `unwrap_cline_envelope` covering the semantics of
//! `open-sse/shared/clineEnvelope.js` (see the JS wrapper, which delegates
//! to this crate).

use clineenvelope_rs::unwrap_cline_envelope;
use serde_json::json;

fn unwrap(body: serde_json::Value, provider: serde_json::Value) -> serde_json::Value {
    unwrap_cline_envelope(&body, &provider)
}

#[test]
fn unwraps_only_for_opted_in_providers() {
    let inner = json!({"choices": []});
    let body = json!({"success": true, "data": inner});
    assert_eq!(unwrap(body.clone(), json!("cline")), inner);
    assert_eq!(unwrap(body.clone(), json!("clinepass")), inner);
    // alias and unknown providers pass through
    for p in ["cl", "deepseek", "__proto__", "constructor", ""] {
        assert_eq!(unwrap(body.clone(), json!(p)), body, "provider={p}");
    }
}

#[test]
fn provider_to_property_key_coercion() {
    let inner = json!({"choices": []});
    let body = json!({"success": true, "data": inner});
    // Arrays stringify via join(","): ["cline"] -> "cline" opts in.
    assert_eq!(unwrap(body.clone(), json!(["cline"])), inner);
    assert_eq!(unwrap(body.clone(), json!(["cl", "ine"])), body);
    // Numbers/bools/objects never match the opt-in set.
    for p in [json!(1), json!(true), json!(null), json!({}), json!(["x"])] {
        assert_eq!(unwrap(body.clone(), p.clone()), body, "provider={p}");
    }
    // Falsy providers short-circuit before the lookup.
    for p in [json!(""), json!(0), json!(false), json!(null)] {
        assert_eq!(unwrap(body.clone(), p.clone()), body, "provider={p}");
    }
}

#[test]
fn envelope_guards() {
    for b in [
        json!({"success": false, "data": {"usage": {}}}),
        json!({"success": "true", "data": {"usage": {}}}),
        json!({"success": 1, "data": {"usage": {}}}),
        json!({"success": true}),
        json!({"success": true, "data": null}),
        json!({"success": true, "data": []}),
        json!({"success": true, "data": "x"}),
        json!({"success": true, "data": 0}),
        json!({}),
        json!(null),
        json!(0),
        json!(""),
        json!([1, 2]),
    ] {
        assert_eq!(unwrap(b.clone(), json!("cline")), b, "{b}");
    }
    // data may itself be an empty object
    assert_eq!(
        unwrap(json!({"success": true, "data": {}}), json!("cline")),
        json!({})
    );
    // truthy non-object bodies still pass through (no success/data props)
    assert_eq!(unwrap(json!("x"), json!("cline")), json!("x"));
    assert_eq!(unwrap(json!(true), json!("cline")), json!(true));
}
