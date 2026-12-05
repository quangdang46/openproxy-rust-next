//! Hand-written tests for the image-provider helpers.

use image_providers::{
    IMAGE_PROVIDER_IDS, OBJECT_PROTO_KEYS, is_image_provider, size_to_aspect_ratio,
};

#[test]
fn provider_ids() {
    for id in [
        "openai",
        "gemini",
        "codex",
        "chatgpt-web",
        "gemini-web",
        "grok-web",
        "uc-web",
        "muse-web",
        "veoaifree-web",
    ] {
        assert!(is_image_provider(id), "{id} should be an image provider");
    }
    for id in ["anthropic", "OPENAI", "open ai", "", "toStringX"] {
        assert!(!is_image_provider(id), "{id} should not match");
    }
    assert!(IMAGE_PROVIDER_IDS.len() >= 20);
}

#[test]
fn prototype_members_match_like_js_in_operator() {
    for key in OBJECT_PROTO_KEYS {
        assert!(is_image_provider(key), "{key} should hit proto");
    }
}

#[test]
fn aspect_ratio_mapping() {
    assert_eq!(size_to_aspect_ratio(Some("1024x1024")), "1:1");
    assert_eq!(size_to_aspect_ratio(Some("1024x1792")), "9:16");
    assert_eq!(size_to_aspect_ratio(Some("1792x1024")), "16:9");
    assert_eq!(size_to_aspect_ratio(Some("1024x1536")), "2:3");
    assert_eq!(size_to_aspect_ratio(Some("1536x1024")), "3:2");
    // falsy / non-string / unrecognized -> "1:1"
    assert_eq!(size_to_aspect_ratio(None), "1:1");
    assert_eq!(size_to_aspect_ratio(Some("")), "1:1");
    assert_eq!(size_to_aspect_ratio(Some("512x512")), "1:1");
    assert_eq!(size_to_aspect_ratio(Some("16:9")), "1:1");
    assert_eq!(size_to_aspect_ratio(Some("1024X1024")), "1:1");
}
