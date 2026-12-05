//! Domain unit tests for `escape_uri` / `sign_aws_request`.

use awssigv4_rs::{escape_uri, sign_aws_request};
use serde_json::{Value, json};

#[test]
fn escape_percent_encodes_non_unreserved() {
    assert_eq!(
        escape_uri(&json!("a!b'c(d)e*f")).unwrap(),
        "a%21b%27c%28d%29e%2Af"
    );
    assert_eq!(
        escape_uri(&json!("us.anthropic.claude-sonnet-4-v1:0")).unwrap(),
        "us.anthropic.claude-sonnet-4-v1%3A0"
    );
    assert_eq!(escape_uri(&json!("a/b?c=d")).unwrap(), "a%2Fb%3Fc%3Dd");
    assert_eq!(escape_uri(&json!("~_-.")).unwrap(), "~_-.");
    // non-string coerces like encodeURIComponent
    assert_eq!(escape_uri(&json!(5)).unwrap(), "5");
    assert_eq!(escape_uri(&json!(true)).unwrap(), "true");
}

#[test]
fn escape_lone_surrogate_marker_throws_urierror() {
    // {"$utf16":[0xD800]} — lone surrogate → URIError
    let v = json!({"$utf16": [0xD800]});
    let err = escape_uri(&v).unwrap_err();
    assert!(err.contains("URI malformed"), "{err}");
}

#[test]
fn sign_produces_authorization_and_headers() {
    let out = sign_aws_request(&json!({
        "method": "post",
        "url": "https://bedrock-runtime.us-east-1.amazonaws.com/model/x/converse-stream",
        "headers": {"content-type": "application/json"},
        "body": "{}",
        "region": "us-east-1",
        "service": "bedrock",
        "credentials": {"accessKeyId": "AKID", "secretAccessKey": "SECRET"},
        "date": {"$date": "2024-01-02T03:04:05.678Z"}
    }))
    .unwrap();
    let auth = out["Authorization"].as_str().unwrap();
    assert!(
        auth.starts_with("AWS4-HMAC-SHA256 Credential=AKID/"),
        "{auth}"
    );
    assert!(
        auth.contains("/20240102/us-east-1/bedrock/aws4_request"),
        "{auth}"
    );
    assert!(
        auth.contains("SignedHeaders=content-type;host;x-amz-date"),
        "{auth}"
    );
    assert_eq!(out["x-amz-date"], json!("20240102T030405Z"));
    assert_eq!(
        out["host"],
        json!("bedrock-runtime.us-east-1.amazonaws.com")
    );
    // no sessionToken → no security-token header
    assert!(out.get("x-amz-security-token").is_none());
}

#[test]
fn sign_session_token_adds_header() {
    let out = sign_aws_request(&json!({
        "method": "get",
        "url": "https://s3.us-east-1.amazonaws.com/bucket/key",
        "headers": {},
        "region": "us-east-1",
        "service": "s3",
        "credentials": {"accessKeyId": "AK", "secretAccessKey": "SK", "sessionToken": "TOK"},
        "date": {"$date": "2024-01-02T03:04:05.678Z"}
    }))
    .unwrap();
    assert_eq!(out["x-amz-security-token"], json!("TOK"));
    let auth = out["Authorization"].as_str().unwrap();
    assert!(
        auth.contains("SignedHeaders=host;x-amz-date;x-amz-security-token"),
        "{auth}"
    );
}

#[test]
fn sign_error_precedence() {
    // missing credentials
    let err = sign_aws_request(&json!({"method": "get", "url": "https://x.com/"})).unwrap_err();
    assert!(err.contains("accessKeyId and secretAccessKey"), "{err}");
    // query string rejected
    let err = sign_aws_request(&json!({
        "method": "get", "url": "https://x.com/?a=1",
        "credentials": {"accessKeyId": "A", "secretAccessKey": "S"},
        "date": {"$date": "2024-01-02T03:04:05.678Z"}
    }))
    .unwrap_err();
    assert!(err.contains("query strings"), "{err}");
    // null props → destructure TypeError
    let err = sign_aws_request(&Value::Null).unwrap_err();
    assert!(
        err.contains("Cannot destructure property 'method'"),
        "{err}"
    );
}
