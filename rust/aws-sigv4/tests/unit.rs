//! Typed domain tests for the AWS SigV4 real API, including the aws4-pinned
//! vectors used by `js/9router/tests/unit/aws-sigv4.test.js`.

use awssigv4_rs::{
    Body, Credentials, HeaderValue, SignError, SignRequest, SignedHeaders, SigningTime, escape_uri,
    sign_aws_request,
};

fn aws4_keys() -> Credentials {
    Credentials {
        access_key_id: "AKIDEXAMPLE".to_string(),
        secret_access_key: "wJalrXUtnFEMI/K7MDENG+bPxRfiCYEXAMPLEKEY".to_string(),
        session_token: None,
    }
}

fn signing_date() -> SigningTime {
    SigningTime::Utc(
        chrono::DateTime::parse_from_rfc3339("2015-08-30T12:36:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc),
    )
}

fn header(name: &str, value: &str) -> (String, HeaderValue) {
    (name.to_string(), HeaderValue::Text(value.to_string()))
}

fn request(url: &str, headers: Vec<(String, HeaderValue)>, body: &str) -> SignRequest {
    SignRequest {
        method: "POST".to_string(),
        url: url.to_string(),
        headers,
        body: Body::Bytes(body.as_bytes().to_vec()),
        region: "us-east-1".to_string(),
        service: "iam".to_string(),
        credentials: aws4_keys(),
        double_encode_path: true,
        date: signing_date(),
    }
}

fn authorization(signed: &SignedHeaders) -> &str {
    signed.get("Authorization").expect("Authorization present")
}

#[test]
fn matches_aws4_reference_plain_request() {
    let body = "Action=ListUsers&Version=2010-05-08";
    let req = request(
        "https://iam.amazonaws.com/",
        vec![
            header(
                "Content-Type",
                "application/x-www-form-urlencoded; charset=utf-8",
            ),
            header("Content-Length", "46"),
        ],
        body,
    );
    let signed = sign_aws_request(&req).expect("signs");
    assert_eq!(
        authorization(&signed),
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/iam/aws4_request, \
         SignedHeaders=content-length;content-type;host;x-amz-date, \
         Signature=414789d97de0571728e6ab2fdd08f65d55dac71ef1ed4f2975268eb4092f3b1c"
    );
    assert_eq!(signed.get("x-amz-date"), Some("20150830T123600Z"));
}

#[test]
fn matches_aws4_reference_bedrock_versioned_model() {
    let model_id = "us.anthropic.claude-sonnet-4-20250514-v1:0";
    let escaped = escape_uri(model_id);
    assert_eq!(escaped, "us.anthropic.claude-sonnet-4-20250514-v1%3A0");
    let body = r#"{"anthropic_version":"bedrock-2023-05-31","messages":[]}"#;
    let mut req = request(
        &format!(
            "https://bedrock-runtime.us-east-1.amazonaws.com/model/{escaped}/invoke-with-response-stream"
        ),
        vec![header("Content-Type", "application/json")],
        body,
    );
    req.service = "bedrock".to_string();
    let signed = sign_aws_request(&req).expect("signs");
    assert_eq!(
        authorization(&signed),
        "AWS4-HMAC-SHA256 Credential=AKIDEXAMPLE/20150830/us-east-1/bedrock/aws4_request, \
         SignedHeaders=content-type;host;x-amz-date, \
         Signature=53d28679a943780f541a376e6ae08bb2b10379169a756a881a166d63132c94ab"
    );
}

#[test]
fn session_token_is_emitted_and_signed() {
    let mut req = request("https://h/p", vec![], "");
    req.credentials.session_token = Some("FwoGZXIvYXdzEExample".to_string());
    let signed = sign_aws_request(&req).expect("signs");
    assert_eq!(
        signed.get("x-amz-security-token"),
        Some("FwoGZXIvYXdzEExample")
    );
    assert!(authorization(&signed).contains("SignedHeaders=host;x-amz-date;x-amz-security-token"));
}

#[test]
fn double_encode_path_is_not_a_noop() {
    let url = "https://h/model/us.anthropic.claude-v1%3A0/invoke";
    let single = sign_aws_request(&request(url, vec![], "")).unwrap();
    let mut req = request(url, vec![], "");
    req.double_encode_path = false;
    let doubled = sign_aws_request(&req).unwrap();
    assert_ne!(authorization(&single), authorization(&doubled));
}

#[test]
fn refuses_missing_credentials_and_query_strings() {
    let mut req = request("https://h/p", vec![], "");
    req.credentials.secret_access_key.clear();
    assert_eq!(sign_aws_request(&req), Err(SignError::MissingCredentials));

    req = request("https://h/p?b=2&a=1", vec![], "");
    assert_eq!(
        sign_aws_request(&req),
        Err(SignError::QueryString(
            "AWS SigV4 signing does not support query strings (got \"?b=2&a=1\"). Move the parameters into the request body, or add proper query canonicalisation first.".to_string()
        ))
    );
}

#[test]
fn canonicalizes_header_order_names_and_whitespace() {
    let mut req = request("https://h/p", vec![], "");
    req.headers = vec![
        header("X-Custom", " v  w "),
        header("2", "b"),
        header("1", "a"),
    ];
    let signed = sign_aws_request(&req).unwrap();
    assert!(authorization(&signed).contains("SignedHeaders=1;2;host;x-amz-date;x-custom"));
    assert_eq!(signed.get("X-Custom"), Some(" v  w "));
}

#[test]
fn host_lowercases_userinfo_dropped_default_port_elided() {
    let req = request("http://user:pw@EXAMPLE.com:80/p#frag", vec![], "");
    let signed = sign_aws_request(&req).unwrap();
    assert_eq!(signed.get("host"), Some("example.com"));
    let req = request("http://user:pw@EXAMPLE.com:8080/p#frag", vec![], "");
    assert_eq!(
        sign_aws_request(&req).unwrap().get("host"),
        Some("example.com:8080")
    );
}

#[test]
fn escapes_only_unreserved_bytes() {
    assert_eq!(escape_uri("~._-AZaz09"), "~._-AZaz09");
    assert_eq!(escape_uri("a!b'c(d)e*f"), "a%21b%27c%28d%29e%2Af");
    assert_eq!(escape_uri("a b/c?d#e"), "a%20b%2Fc%3Fd%23e");
    assert_eq!(
        escape_uri("café 中文 😀"),
        "caf%C3%A9%20%E4%B8%AD%E6%96%87%20%F0%9F%98%80"
    );
}

#[test]
fn result_key_order_matches_js_object_spread() {
    let mut req = request("https://h/p", vec![], "");
    req.headers = vec![header("Authorization", "old")];
    let signed = sign_aws_request(&req).unwrap();
    let value = signed.to_value();
    let keys = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect::<Vec<_>>();
    assert_eq!(keys, vec!["Authorization", "host", "x-amz-date"]);
    assert!(authorization(&signed).starts_with("AWS4-HMAC-SHA256 Credential="));
}
