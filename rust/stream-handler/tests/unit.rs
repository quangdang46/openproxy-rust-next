use stream_handler::{status_line, DISCONNECT_ABORT_DELAY_MS, STREAM_STALL_TIMEOUT_MS};

#[test]
fn constants_and_line() {
    assert_eq!(STREAM_STALL_TIMEOUT_MS, 360_000);
    assert_eq!(DISCONNECT_ABORT_DELAY_MS, 500);
    assert_eq!(status_line("📊", "openai", "gpt-x", "done", 123), "📊 openai/gpt-x \u{b7} done \u{b7} 123ms");
}
