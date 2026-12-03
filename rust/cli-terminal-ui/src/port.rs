//! The Rust port — every export is `js_only`.
//!
//! `startTerminalUI` stays JS-side (`js_only` in `rust-anything.json`): CLI terminal UI — `api` client calls and interactive menus. `renderHeader` is pure but not exported, so nothing portable crosses the bridge.
//! The stubs exist so the generated bindings compile.

#![forbid(unsafe_code)]


/// Port of `startTerminalUI` (`cli/src/cli/terminalUI.js:66`).
pub async fn start_terminal_ui(port: f64) -> Result<serde_json::Value, String> {
    let _ = &port;
    unimplemented!("port `startTerminalUI` from cli/src/cli/terminalUI.js")
}
