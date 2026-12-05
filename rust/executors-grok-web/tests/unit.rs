//! Typed domain tests for the three Grok web helpers.

use executors_grok_web::{
    ChatMessage, GrokVideoInput, MessageContent, MessagePart, build_grok_video_payload,
    find_grok_video_url, parse_open_ai_messages,
};
use serde_json::{Value, json};

fn video(prompt: &str, size: Option<&str>, duration: Option<Value>) -> Value {
    let mut input = GrokVideoInput {
        prompt: Some(json!(prompt)),
        ..GrokVideoInput::default()
    };
    if let Some(size) = size {
        input.size = Some(json!(size));
    }
    input.duration = duration;
    build_grok_video_payload(&input).to_value()
}

#[test]
fn video_payload_shape_and_defaults() {
    let out = video("a cat", None, None);
    assert_eq!(out["modelName"], json!("imagine-video-gen"));
    assert_eq!(out["message"], json!("a cat --mode=custom"));
    assert_eq!(out["enableImageStreaming"], json!(true));
    assert_eq!(out["enableSideBySide"], json!(true));
    assert_eq!(out["sendFinalMetadata"], json!(true));
    assert_eq!(out["responseMetadata"], json!({
        "experiments": [],
        "modelConfigOverride": {"modelMap": {}}
    }));
    assert_eq!(out["kind"], json!("CONVERSATION_KIND_IMAGINE"));
    let media = &out["mediaGenInput"]["textToVideo"];
    assert_eq!(media["prompt"], json!("a cat"));
    assert_eq!(media["aspectRatio"], json!("16:9"));
    assert_eq!(media["duration"], json!(6));
    assert_eq!(media["resolutionName"], json!("480p"));
}

#[test]
fn video_aspect_ratio_gate() {
    for size in ["16:9", "1:1", "9:16", "00:99"] {
        let out = video("x", Some(size), None);
        assert_eq!(out["mediaGenInput"]["textToVideo"]["aspectRatio"], json!(size));
    }
    // \d{1,2} rejects three digits and an empty component.
    for size in ["100:9", "1:100", "a:b", "16 :9", "16:9x"] {
        let out = video("x", Some(size), None);
        assert_eq!(out["mediaGenInput"]["textToVideo"]["aspectRatio"], json!("16:9"));
    }
}

#[test]
fn video_duration_positive_finite_only() {
    for (input, expected) in [
        (json!(12), json!(12)),
        (json!(2.5), json!(2.5)),
        (json!("7"), json!(7)),
        (json!(true), json!(1)),
        (json!(0), json!(6)),
        (json!(-1), json!(6)),
        (json!("junk"), json!(6)),
        (Value::Null, json!(6)),
    ] {
        let out = video("x", None, Some(input.clone()));
        assert_eq!(
            out["mediaGenInput"]["textToVideo"]["duration"],
            expected,
            "duration input {input}"
        );
    }
}

#[test]
fn video_prompt_passthrough() {
    let out = video("line1  line2", None, None);
    assert_eq!(out["mediaGenInput"]["textToVideo"]["prompt"], json!("line1  line2"));
    let empty = build_grok_video_payload(&GrokVideoInput::default()).to_value();
    assert_eq!(empty["message"], json!("undefined --mode=custom"));
}

#[test]
fn video_url_last_mp4_wins() {
    let text = concat!(
        "data: {\"a\":{\"u\":\"https://assets.grok.com/a.mp4?x=1\"}}\n",
        "data: {\"a\":[\"one\",{\"b\":\"/rel/path.MP4#t=2\"}]}\n",
    );
    assert_eq!(
        find_grok_video_url(text),
        Some("/rel/path.MP4#t=2")
    );
}

#[test]
fn video_url_nested_json_string_and_object_values_order() {
    // Integer-like keys visit first in ascending order; "z" visits last.
    let text = r#"{"9":"/9.mp4","2":["/a.mp4"],"1":{"x":"/1.mp4"},"z":"/c.mp4"}"#;
    assert_eq!(find_grok_video_url(text), Some("/c.mp4"));
    // A stringified JSON object nested in the tree is parsed and visited.
    let nested = r#"{"payload":"{\"u\":\"/b.mp4\"}"}"#;
    assert_eq!(find_grok_video_url(nested), Some("/b.mp4"));
    assert_eq!(find_grok_video_url("not json"), None);
    assert_eq!(find_grok_video_url("{\"a\":\"/no.mp44\"}"), None);
}

#[test]
fn messages_roles_and_last_user_passthrough() {
    let messages = vec![
        ChatMessage {
            role: Some("developer".into()),
            content: Some(MessageContent::Text("rules".into())),
        },
        ChatMessage {
            role: None,
            content: Some(MessageContent::Parts(vec![
                MessagePart {
                    part_type: Some("image".into()),
                    text: Some("ignored".into()),
                },
                MessagePart {
                    part_type: Some("text".into()),
                    text: Some("first".into()),
                },
                MessagePart {
                    part_type: Some("text".into()),
                    text: Some("second".into()),
                },
            ])),
        },
        ChatMessage {
            role: Some("assistant".into()),
            content: Some(MessageContent::Text("answer".into())),
        },
        ChatMessage {
            role: Some("user".into()),
            content: Some(MessageContent::Text("final".into())),
        },
        ChatMessage {
            role: Some("assistant".into()),
            content: Some(MessageContent::Text("  ".into())),
        },
    ];
    assert_eq!(
        parse_open_ai_messages(&messages),
        "system: rules\nuser: first second\nassistant: answer\nfinal"
    );
}

#[test]
fn messages_without_user_prefix_everything() {
    let messages = vec![ChatMessage {
        role: Some("assistant".into()),
        content: Some(MessageContent::Text("only".into())),
    }];
    assert_eq!(parse_open_ai_messages(&messages), "assistant: only");
    assert_eq!(parse_open_ai_messages(&[]), "");
}

#[test]
fn video_url_candidate_cap_is_nine() {
    let values = (0..12)
        .map(|i| format!("/v{i}.mp4"))
        .collect::<Vec<_>>()
        .join("\",\"");
    let text = format!("{{\"a\":[{values}]}}");
    // `visit` bails only when `found.len() > 9`, so 10 candidates are
    // collected; the 11th and 12th are never visited.
    assert_eq!(find_grok_video_url(&text), Some("/v9.mp4"));
}
