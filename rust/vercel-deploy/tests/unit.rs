use serde_json::json;
use vercel_deploy::{deploy_payload, deploy_url, error_body, fallback_project_name, poll_failed_message, poll_verdict, relay_function_code, upstream_error_body, validate_input, PollVerdict};

#[test]
fn input_validation() {
    assert_eq!(validate_input(&json!({}), 0).unwrap_err(), (400, json!({"error": "Vercel API token is required"})));
    let (tok, name) = validate_input(&json!({"vercelToken": "t", "projectName": "  relay-x "}), 0).unwrap();
    assert_eq!((tok.as_str(), name.as_str()), ("t", "relay-x"));
    assert_eq!(fallback_project_name(1296), "relay-100");
    assert_eq!(fallback_project_name(0), "relay-0");
}

#[test]
fn payload_and_verdicts() {
    let p = deploy_payload("relay-x");
    assert_eq!(p["name"], "relay-x");
    assert_eq!(p["files"][0]["file"], "api/relay.js");
    assert_eq!(p["files"][0]["data"], relay_function_code());
    assert_eq!(p["files"][1]["data"], "{\"name\":\"relay-x\",\"version\":\"1.0.0\"}");
    assert!(relay_function_code().contains("x-relay-target"));
    assert_eq!(upstream_error_body(&json!({"error": {"message": "bad token"}})), json!({"error": "bad token"}));
    assert_eq!(upstream_error_body(&json!({})), json!({"error": "Failed to create Vercel deployment"}));
    assert_eq!(poll_verdict(Some("READY")), PollVerdict::Ready);
    assert_eq!(poll_verdict(Some("ERROR")), PollVerdict::Failed);
    assert_eq!(poll_verdict(Some("BUILDING")), PollVerdict::Pending);
    assert_eq!(poll_failed_message("CANCELED"), "Deployment failed: CANCELED");
    assert_eq!(deploy_url("x.vercel.app"), "https://x.vercel.app");
    assert_eq!(error_body(None), (500, json!({"error": "Deploy failed"})));
}
