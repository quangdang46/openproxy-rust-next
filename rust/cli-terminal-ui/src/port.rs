//! Pure core ported from `cli/src/cli/terminalUI.js`
//! (`renderHeader` text shaping + header placeholder); the SWR
//! cache/refresh and `startTerminalUI` menu loop stay JS.
//!
//! The `keys`/`tunnel` inputs are the already-fetched API results
//! (parameters), matching `refreshHeaderBg` success/failure
//! fallbacks (`keys || []`, `tunnel || {}`).

#![forbid(unsafe_code)]

use serde_json::{json, Value};
/// ANSI palette (`terminalUI.js:8-14`).
pub mod colors {
    pub const RESET: &str = "\u{1b}[0m";
    pub const GREEN: &str = "\u{1b}[32m";
    pub const RED: &str = "\u{1b}[31m";
    pub const DIM: &str = "\u{1b}[2m";
    pub const CYAN: &str = "\u{1b}[36m";
}

/// `renderHeader(port, keys, tunnel)` (`terminalUI.js:21-38`):
/// tunnel-on when `tunnel.enabled === true` and `publicUrl`
/// present; keys list with first key inline, rest indented.
pub fn render_header(port: i64, keys: &Value, tunnel: &Value) -> String {
    let tunnel_on = tunnel.get("enabled") == Some(&Value::Bool(true))
        && tunnel.get("publicUrl").is_some_and(|u| !u.is_null() && u != &Value::Bool(false)
            && !(u.is_string() && u.as_str().unwrap().is_empty()));
    let mut lines: Vec<String> = Vec::new();
    if tunnel_on {
        let public_url = tunnel.get("publicUrl").and_then(Value::as_str).unwrap_or("");
        let short_id = tunnel.get("shortId").cloned().unwrap_or(Value::Null);
        lines.push(format!("Endpoint: {}{public_url}/v1{}", colors::GREEN, colors::RESET));
        lines.push(format!("Tunnel:   {green}ON{reset} {dim}({short}){reset}",
            green = colors::GREEN, reset = colors::RESET, dim = colors::DIM,
            short = js_string(&short_id)));
    } else {
        lines.push(format!("Endpoint: http://localhost:{port}/v1"));
        lines.push(format!("Tunnel:   {}OFF{}{} (local only){}", colors::RED, colors::RESET, colors::DIM, colors::RESET));
    }
    let key_list: Vec<&Value> = keys.as_array().map(|a| a.iter().collect()).unwrap_or_default();
    if key_list.is_empty() {
        lines.push(format!("Key:      {dim}No API keys yet{reset}", dim = colors::DIM, reset = colors::RESET));
    } else {
        for (i, k) in key_list.iter().enumerate() {
            let key = k.get("key").cloned().unwrap_or(Value::Null);
            if i == 0 {
                lines.push(format!("Key:      {cyan}{}{reset}", js_string(&key), cyan = colors::CYAN, reset = colors::RESET));
            } else {
                lines.push(format!("          {cyan}{}{reset}", js_string(&key), cyan = colors::CYAN, reset = colors::RESET));
            }
        }
    }
    lines.join("\n")
}

fn js_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        other => serde_json::to_string(other).unwrap_or_default(),
    }
}

/// First-render placeholder (`terminalUI.js:59`): the literal
/// three-line `...` header shown before the first refresh.
pub fn placeholder_header(port: i64) -> String {
    format!("Endpoint: http://localhost:{port}/v1\nTunnel:   {}...{}\nKey:      {}...{}",
        colors::DIM, colors::RESET, colors::DIM, colors::RESET)
}

/// `startTerminalUI` — menu loop IO; stays JS.
pub async fn start_terminal_ui(port: f64) -> Result<Value, String> {
    let _ = port;
    Err("js_only: startTerminalUI stays in JS (TTY/menu IO)".to_string())
}
