//! Pure cores ported from `cli/src/cli/menus/*.js` (static
//! provider tables from `providers.js`, `getAuthType`,
//! `countConnectionsByProvider`, `buildProviderHeader`,
//! `formatModel`, `formatComboLabel`, and the `displayApiKeys`
//! box text from `apiKeys.js`); the five interactive menu loops
//! and all prompts/API calls stay JS. `maskKey`/`formatDate`/
//! `getRelativeTime` used by the box text are already ported in
//! `rust/cli-utils` — here they arrive as formatted strings
//! (parameters), so the box shaping is the only new logic.

#![forbid(unsafe_code)]

use serde_json::{json, Value};
/// `COLORS` (`providers.js:9-14`, subset used by the header).
pub mod colors {
    pub const RESET: &str = "\u{1b}[0m";
    pub const CYAN: &str = "\u{1b}[36m";
    pub const DIM: &str = "\u{1b}[2m";
}

/// `OAUTH_PROVIDERS` (`providers.js:147-157`): id -> alias.
pub const OAUTH_PROVIDERS: &[(&str, &str)] = &[
    ("claude", "cc"), ("codex", "cx"), ("gemini-cli", "gc"), ("github", "gh"),
    ("antigravity", "ag"), ("iflow", "if"), ("qwen", "qw"), ("kiro", "kr"), ("glm", "glm"),
];

/// `APIKEY_PROVIDERS` (`providers.js:159-167`): ids.
pub const APIKEY_PROVIDERS: &[&str] = &["openrouter", "glm", "minimax", "kimi", "openai", "anthropic", "gemini"];

/// `PROVIDER_MODELS` (`providers.js:17-140`): alias -> model ids,
/// verbatim from the JS static table.
pub const PROVIDER_MODELS: &[(&str, &[&str])] = &[
    ("cc", &["claude-opus-4-5-20251101", "claude-sonnet-4-5-20250929", "claude-haiku-4-5-20251001"]),
    ("cx", &["gpt-5.2-codex", "gpt-5.2", "gpt-5.1-codex-max", "gpt-5.1-codex", "gpt-5.1-codex-mini", "gpt-5.1", "gpt-5-codex", "gpt-5-codex-mini"]),
    ("gc", &["gemini-3-flash-preview", "gemini-3-pro-preview", "gemini-2.5-pro", "gemini-2.5-flash", "gemini-2.5-flash-lite"]),
    ("qw", &["qwen3-coder-plus", "qwen3-coder-flash", "vision-model"]),
    ("if", &["qwen3-coder-plus", "kimi-k2", "kimi-k2-thinking", "deepseek-r1", "deepseek-v3.2-chat", "deepseek-v3.2-reasoner", "minimax-m2", "glm-4.7"]),
    ("ag", &["gemini-3.8-flash-high", "gemini-3.8-flash-medium", "gemini-3.8-flash-low", "gemini-3.7-flash-high", "gemini-3.7-flash-medium", "gemini-3.7-flash-low", "gemini-3.6-flash-high", "gemini-3.6-flash-medium", "gemini-3.6-flash-low", "gemini-3-flash-agent", "gemini-3.5-flash-low", "gemini-3.5-flash-extra-low", "gemini-pro-agent", "gemini-3.1-pro-low", "claude-sonnet-5-5", "claude-sonnet-5-5-low", "claude-sonnet-5-5-medium", "claude-sonnet-5-5-high", "claude-opus-5-5", "claude-opus-5-5-low", "claude-opus-5-5-medium", "claude-opus-5-5-high", "claude-sonnet-4-6", "claude-opus-4-6-thinking", "gpt-oss-120b-medium", "gemini-3-flash"]),
    ("gh", &["gpt-5", "gpt-5-mini", "gpt-5.1-codex", "gpt-5.1-codex-max", "gpt-4.1", "claude-4.5-sonnet", "claude-4.5-opus", "claude-4.5-haiku", "gemini-3-pro", "gemini-3-flash", "gemini-2.5-pro", "grok-code-fast-1"]),
    ("kr", &["claude-sonnet-5", "claude-sonnet-4.5", "claude-haiku-4.5"]),
    ("openai", &["gpt-4o", "gpt-4o-mini", "gpt-4-turbo", "o1", "o1-mini"]),
    ("anthropic", &["claude-sonnet-4-20250514", "claude-opus-4-20250514", "claude-3-5-sonnet-20241022"]),
    ("gemini", &["gemini-3.8-flash", "gemini-3.7-flash", "gemini-3.6-flash", "gemini-3.5-flash-lite", "gemini-3-pro-preview", "gemini-2.5-pro", "gemini-2.5-flash", "gemini-2.5-flash-lite"]),
    ("openrouter", &["auto"]),
    ("glm", &["glm-4.7", "glm-4.6v"]),
    ("kimi", &["kimi-latest"]),
    ("minimax", &["MiniMax-M2.1"]),
];

/// `getAuthType` (`providers.js:169-171`): oauth ids -> "oauth".
pub fn get_auth_type(provider_id: &str) -> &'static str {
    if OAUTH_PROVIDERS.iter().any(|(id, _)| *id == provider_id) { "oauth" } else { "apikey" }
}

/// `ALL_PROVIDERS[providerId].alias || providerId`
/// (`providers.js:270-271`): oauth table first, api-key table
/// has no alias field (falls back to the id), unknown -> id.
pub fn provider_alias(provider_id: &str) -> String {
    OAUTH_PROVIDERS.iter().find(|(id, _)| *id == provider_id)
        .map(|(_, alias)| alias.to_string())
        .unwrap_or_else(|| provider_id.to_string())
}

/// `countConnectionsByProvider` (`providers.js:178-185`):
/// `conn.provider || conn.providerId` counted in order.
pub fn count_connections_by_provider(connections: &[Value]) -> Value {
    let mut out = serde_json::Map::new();
    for conn in connections {
        let pid = first_truthy_str(conn, &["provider", "providerId"]);
        let key = pid.unwrap_or_else(|| "undefined".to_string());
        let entry = out.entry(key).or_insert_with(|| json!(0));
        if let Some(n) = entry.as_i64() { *entry = json!(n + 1); }
    }
    Value::Object(out)
}

fn first_truthy_str(obj: &Value, keys: &[&str]) -> Option<String> {
    for k in keys {
        if let Some(v) = obj.get(*k) {
            let truthy = match v {
                Value::Null | Value::Bool(false) => false,
                Value::String(s) => !s.is_empty(),
                Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
                _ => true,
            };
            if truthy {
                return Some(match v {
                    Value::String(s) => s.clone(),
                    Value::Bool(b) => b.to_string(),
                    Value::Number(n) => n.to_string(),
                    other => serde_json::to_string(other).unwrap_or_default(),
                });
            }
        }
    }
    None
}

/// `buildProviderHeader` (`providers.js:269-290`): alias line +
/// first-5 models line (or the no-models line).
pub fn build_provider_header(provider_id: &str) -> String {
    let alias = provider_alias(provider_id);
    let mut lines = vec![format!("Alias: {}{}{}", colors::CYAN, alias, colors::RESET)];
    let ids: &[&str] = PROVIDER_MODELS.iter().find(|(a, _)| *a == alias.as_str())
        .map(|(_, ids)| *ids).unwrap_or(&[]);
    if !ids.is_empty() {
        let model_list = ids[..ids.len().min(5)].iter()
            .map(|id| format!("{alias}/{id}")).collect::<Vec<_>>().join(", ");
        let more = if ids.len() > 5 { format!(" (+{} more)", ids.len() - 5) } else { String::new() };
        lines.push(format!("Models: {}{}{}{}", colors::DIM, model_list, more, colors::RESET));
    } else {
        lines.push(format!("Models: {}No models configured{}", colors::DIM, colors::RESET));
    }
    lines.join("\n")
}

/// `formatModel` (`combos.js:12-19`): string passthrough; object
/// -> `id || name || provider/model || JSON`; else `String(model)`.
pub fn format_model(model: &Value) -> String {
    match model {
        Value::String(s) => s.clone(),
        Value::Object(_) => {
            for k in ["id", "name"] {
                if let Some(v) = model.get(k) {
                    if let Some(s) = v.as_str().filter(|s| !s.is_empty()) { return s.to_string(); }
                }
            }
            let p = model.get("provider");
            let m = model.get("model");
            match (p, m) {
                (Some(Value::String(ps)), Some(Value::String(ms))) => format!("{ps}/{ms}"),
                _ => serde_json::to_string(model).unwrap_or_default(),
            }
        }
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::Array(_) => serde_json::to_string(model).unwrap_or_default(),
    }
}

/// `formatComboLabel` (`combos.js:200-210`): `"name: models"`,
/// models chain truncated to 40 chars (37 + "...").
pub fn format_combo_label(combo: &Value) -> String {
    let name = combo.get("name").and_then(Value::as_str).unwrap_or("");
    let chain = combo.get("models").and_then(Value::as_array)
        .map(|arr| arr.iter().map(format_model).collect::<Vec<_>>().join(" \u{2192} "))
        .unwrap_or_default();
    let display = if chain.chars().count() > 40 {
        let kept: String = chain.chars().take(37).collect();
        format!("{kept}...")
    } else { chain };
    format!("{name}: {display}")
}

/// `displayApiKeys` box text (`apiKeys.js:14-53`) over
/// already-formatted fields: each key is
/// `{name, masked_key, created, last_used: Option<String>}`.
pub fn display_api_keys_box(keys: &[Value]) -> Vec<String> {
    let mut lines = vec![
        "\u{250c}\u{2500}".to_string() + &"\u{2500}".repeat(55) + "\u{2510}",
        "\u{2502}  \u{1f511} API Keys Management                                 \u{2502}".to_string(),
        "\u{251c}\u{2500}".to_string() + &"\u{2500}".repeat(55) + "\u{251d}",
        "\u{2502}                                                          \u{2502}".to_string(),
    ];
    // Rebuild exact fixed lines from the JS literals.
    lines[0] = "┌─────────────────────────────────────────────────────────┐".to_string();
    lines[1] = "│  🔑 API Keys Management                                 │".to_string();
    lines[2] = "├─────────────────────────────────────────────────────────┤".to_string();
    lines[3] = "│                                                          │".to_string();
    if keys.is_empty() {
        lines.push("│  No API keys found.                                     │".to_string());
    } else {
        let n = keys.len().to_string();
        lines.push(format!("│  Your API Keys ({n}):{}│", " ".repeat(42usize.saturating_sub(n.len()))));
        for (i, key) in keys.iter().enumerate() {
            let name = key.get("name").and_then(Value::as_str).unwrap_or("");
            let idx = (i + 1).to_string();
            lines.push("│                                                          │".to_string());
            lines.push(format!("│  {idx}. {name}{}│", " ".repeat(52usize.saturating_sub(idx.len() + name.len()))));
            let masked = key.get("masked_key").and_then(Value::as_str).unwrap_or("");
            lines.push(format!("│     Key: {masked}{}│", " ".repeat(47usize.saturating_sub(masked.len()))));
            let created = key.get("created").and_then(Value::as_str).unwrap_or("");
            lines.push(format!("│     Created: {created}{}│", " ".repeat(43usize.saturating_sub(created.len()))));
            match key.get("last_used").and_then(Value::as_str) {
                Some(last) => lines.push(format!("│     Last used: {last}{}│", " ".repeat(41usize.saturating_sub(last.len())))),
                None => lines.push("│     Last used: Never                                    │".to_string()),
            }
        }
    }
    lines.push("│                                                          │".to_string());
    lines.push("│  Actions:                                               │".to_string());
    lines.push("│  1. Create New API Key                                  │".to_string());
    lines.push("│  2. View Full Key (by number)                           │".to_string());
    lines.push("│  3. Copy Key to Clipboard (by number)                   │".to_string());
    lines.push("│  4. Delete Key (by number)                              │".to_string());
    lines.push("│  0. ← Back to Main Menu                                 │".to_string());
    lines.push("└─────────────────────────────────────────────────────────┘".to_string());
    lines
}

/// Interactive menu loops — TTY/API IO; stay JS.
pub async fn show_api_keys_menu(port: f64, breadcrumb: Option<Vec<String>>) -> Result<Value, String> {
    let _ = (port, &breadcrumb);
    Err("js_only: showApiKeysMenu stays in JS (TTY IO)".to_string())
}
pub async fn show_cli_tools_menu(port: f64, breadcrumb: Option<Vec<String>>) -> Result<Value, String> {
    let _ = (port, &breadcrumb);
    Err("js_only: showCliToolsMenu stays in JS (TTY IO)".to_string())
}
pub async fn show_combos_menu(breadcrumb: Option<Vec<String>>) -> Result<Value, String> {
    let _ = &breadcrumb;
    Err("js_only: showCombosMenu stays in JS (TTY IO)".to_string())
}
pub async fn show_providers_menu(breadcrumb: Option<Vec<String>>) -> Result<Value, String> {
    let _ = &breadcrumb;
    Err("js_only: showProvidersMenu stays in JS (TTY IO)".to_string())
}
pub async fn show_settings_menu(breadcrumb: Option<Vec<String>>) -> Result<Value, String> {
    let _ = &breadcrumb;
    Err("js_only: showSettingsMenu stays in JS (TTY IO)".to_string())
}
