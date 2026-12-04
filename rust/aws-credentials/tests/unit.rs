//! Typed unit tests for `open-sse/shared/awsCredentials.js`.

use awscrendentials_rs::{CredentialMode, detect_credential_mode, resolve_region};
use serde_json::{Value, json};

#[test]
fn detect_mode_profile_and_static() {
    assert_eq!(
        detect_credential_mode(&json!({
            "providerSpecificData": {"profile": "arn:aws:..."}
        })),
        CredentialMode::Profile
    );
    // Any truthy profile value.
    assert_eq!(
        detect_credential_mode(&json!({"providerSpecificData": {"profile": 1}})),
        CredentialMode::Profile
    );
    // Falsy/absent profile → static.
    for v in [
        json!(null),
        json!(0),
        json!(""),
        json!(false),
        json!({}),
        json!({"providerSpecificData": null}),
        json!({"providerSpecificData": {}}),
        json!({"providerSpecificData": {"profile": ""}}),
        json!({"providerSpecificData": {"profile": 0}}),
        json!({"providerSpecificData": {"profile": false}}),
        json!({"providerSpecificData": "x"}), // truthy psd, no profile
        json!([]),
        json!("str"),
    ] {
        assert_eq!(detect_credential_mode(&v), CredentialMode::Static, "v={v}");
    }
    assert_eq!(CredentialMode::Profile.as_str(), "profile");
    assert_eq!(CredentialMode::Static.as_str(), "static");
}

fn env(pairs: &[(&str, &str)]) -> Value {
    let mut m = serde_json::Map::new();
    for (k, v) in pairs {
        m.insert((*k).to_string(), json!(v));
    }
    Value::Object(m)
}

#[test]
fn region_candidate_order() {
    // psd.region wins over env.
    let creds = json!({"providerSpecificData": {"region": "eu-west-1"}});
    let e = env(&[("AWS_REGION", "us-west-2"), ("AWS_DEFAULT_REGION", "ap-1")]);
    assert_eq!(resolve_region(&creds, Some(&e)).unwrap(), "eu-west-1");
    // AWS_REGION wins over AWS_DEFAULT_REGION.
    let creds = json!({});
    assert_eq!(resolve_region(&creds, Some(&e)).unwrap(), "us-west-2");
    // AWS_DEFAULT_REGION next.
    let e2 = env(&[("AWS_DEFAULT_REGION", "ap-southeast-2")]);
    assert_eq!(resolve_region(&creds, Some(&e2)).unwrap(), "ap-southeast-2");
    // Built-in default.
    let e3 = env(&[]);
    assert_eq!(resolve_region(&creds, Some(&e3)).unwrap(), "us-east-1");
    // Falsy candidates skipped (empty string, 0, false).
    let creds = json!({"providerSpecificData": {"region": ""}});
    let e4 = env(&[("AWS_REGION", "")]);
    assert_eq!(resolve_region(&creds, Some(&e4)).unwrap(), "us-east-1");
}

#[test]
fn region_trim_and_validation() {
    // JS trim incl. unicode whitespace.
    let creds = json!({"providerSpecificData": {"region": "\u{00a0}us-east-2\u{3000}"}});
    assert_eq!(
        resolve_region(&creds, Some(&empty_env())).unwrap(),
        "us-east-2"
    );
    // Valid shapes.
    for r in ["us-east-1", "a", "0-9-x", &"a".repeat(31)] {
        let creds = json!({"providerSpecificData": {"region": r}});
        assert_eq!(resolve_region(&creds, Some(&empty_env())).unwrap(), r);
    }
    // Invalid shapes → error; falsy regions are skipped to the default.
    for r in [
        json!("US-EAST-1"),
        json!("us_east_1"),
        json!("-us-east-1"),
        json!("us east 1"),
        json!(&"a".repeat(32)),
        json!(""),   // falsy → skipped → default, NOT an error
        json!(5),    // truthy non-string → error
        json!(true), // truthy non-string → error
        json!(null), // falsy → skipped → default
        json!([]),   // truthy (arrays are) → error
        json!({}),   // truthy → error
    ] {
        let creds = json!({"providerSpecificData": {"region": r}});
        let res = resolve_region(&creds, Some(&empty_env()));
        match &r {
            Value::String(s) if s.is_empty() => {
                assert_eq!(res.unwrap(), "us-east-1", "v={r}");
            }
            Value::Null => {
                assert_eq!(res.unwrap(), "us-east-1", "v={r}");
            }
            _ => {
                assert!(res.is_err(), "v={r} should error");
            }
        }
    }
}

fn empty_env() -> Value {
    // Empty env object — deterministic, no process env dependence.
    env(&[])
}

#[test]
fn region_errors() {
    let creds = json!({"providerSpecificData": {"region": "BAD_REGION"}});
    let err = resolve_region(&creds, Some(&env(&[]))).unwrap_err();
    assert!(
        err.starts_with("Invalid AWS region \"BAD_REGION\" from providerSpecificData.region."),
        "{err}"
    );
    assert!(err.contains("A region looks like \"us-east-1\""));
    // Non-string truthy region → JSON.stringify in message.
    let creds = json!({"providerSpecificData": {"region": 5}});
    let err = resolve_region(&creds, Some(&env(&[]))).unwrap_err();
    assert!(
        err.contains("Invalid AWS region 5 from providerSpecificData.region."),
        "{err}"
    );
    // env-sourced error names the env var.
    let creds = json!({});
    let e = env(&[("AWS_REGION", "!!")]);
    let err = resolve_region(&creds, Some(&e)).unwrap_err();
    assert!(
        err.contains("from the AWS_REGION environment variable."),
        "{err}"
    );
    // Object region → JSON object in message.
    let creds = json!({"providerSpecificData": {"region": {"x": 1}}});
    let err = resolve_region(&creds, Some(&env(&[]))).unwrap_err();
    assert!(
        err.contains("Invalid AWS region {\"x\":1} from providerSpecificData.region."),
        "{err}"
    );
}

#[test]
fn region_edge_cases() {
    // 31 chars ok, 32 rejected.
    let ok31 = "a".repeat(31);
    let creds = json!({"providerSpecificData": {"region": ok31}});
    assert_eq!(resolve_region(&creds, Some(&env(&[]))).unwrap(), ok31);
    // Trailing/leading hyphens allowed except first char must be alnum.
    let creds = json!({"providerSpecificData": {"region": "ab-"}});
    assert_eq!(resolve_region(&creds, Some(&env(&[]))).unwrap(), "ab-");
    let creds = json!({"providerSpecificData": {"region": "a--b"}});
    assert_eq!(resolve_region(&creds, Some(&env(&[]))).unwrap(), "a--b");
    // env non-object → property reads yield undefined → default.
    let creds = json!({});
    assert_eq!(
        resolve_region(&creds, Some(&json!(5))).unwrap(),
        "us-east-1"
    );
    assert_eq!(
        resolve_region(&creds, Some(&json!("x"))).unwrap(),
        "us-east-1"
    );
    // credentials non-object → psd chain yields nothing.
    assert_eq!(
        resolve_region(&json!(null), Some(&env(&[]))).unwrap(),
        "us-east-1"
    );
}
