//! Typed unit tests for `get_video_adapter`.

use video_providers::{get_video_adapter, VideoAdapter};

#[test]
fn known_providers() {
    assert_eq!(get_video_adapter("openrouter"), Some(VideoAdapter::OpenRouter));
    assert_eq!(get_video_adapter("vertex"), Some(VideoAdapter::Vertex));
}

#[test]
fn unknown_and_case_sensitive() {
    for p in ["OPENROUTER", "openrouter ", "Vertex", "prototype", "", "x"] {
        assert_eq!(get_video_adapter(p), None, "{p}");
    }
}
