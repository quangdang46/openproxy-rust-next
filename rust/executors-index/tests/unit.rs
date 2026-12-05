//! Hand-written tests for the specialized-executor lookup.

use executors_index::{
    OBJECT_PROTOTYPE_PROPS, SPECIALIZED_EXECUTORS, has_specialized_executor,
};

#[test]
fn specialized_ids_are_known() {
    for id in [
        "antigravity",
        "codex",
        "cursor",
        "kiro",
        "chatgpt-web",
        "uc-web",
        "bedrock-xai",
        "brx",
    ] {
        assert!(has_specialized_executor(id), "{id} should be specialized");
    }
    for id in ["openai", "anthropic", "nonexistent", "", " qoder", "QODER"] {
        assert!(!has_specialized_executor(id), "{id} should not match");
    }
}

#[test]
fn prototype_members_match_like_js_in_operator() {
    // `executors["toString"]` etc. resolve through Object.prototype —
    // truthy in JS, so `hasSpecializedExecutor` answers true.
    for key in OBJECT_PROTOTYPE_PROPS {
        assert!(has_specialized_executor(key), "{key} should hit proto");
    }
    assert!(SPECIALIZED_EXECUTORS.len() > 40);
    assert!(OBJECT_PROTOTYPE_PROPS.contains(&"__proto__"));
}
