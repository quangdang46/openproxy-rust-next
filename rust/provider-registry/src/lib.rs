//! Provider-registry helpers — `resolveProvider`, `selectAnthropicBeta`,
//! `wantsThinkingSummaries`.
//!
//! Real-Rust port of the uncovered remainder of `open-sse/providers/`
//! (`schema.js resolveProvider`, `shared.js` beta-flag helpers),
//! migrated off the rust-anything JS-semantics scaffold.
//! Capabilities/pricing/thinkingLevels/visionPatterns are already
//! RUST_PASS in their own crates; catalogOverride is fs-backed;
//! `index.js` is module-level registry state; `mapStainlessOs`/
//! `mapStainlessArch` read os env — all stay JS-side (see `port.rs` /
//! `rust-anything.json` `js_only`).
//!
//! API boundary:
//! - `wants_thinking_summaries(body: &Value) -> bool` —
//!   `body?.thinking?.display === "summarized"`.
//! - `select_anthropic_beta(model: Option<&str>, body: Option<&Value>)
//!   -> String` — the JS `model = ""` / `body = null` defaults map to
//!   `None`; a `""` model string is also accepted (regex fails either
//!   way).
//! - `resolve_provider(entry: &Value) -> Value` —
//!   `{...PROVIDER_DEFAULTS, ...transport}` plus shallow merges of the
//!   `headers`/`auth`/`quirks`/`retry` sub-objects, reproducing JS
//!   own-key ordering (canonical array indices first).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (238 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`entry`/`transport`/`body` are `&serde_json::Value`** — plain
//!   JSON only. Wire markers (`$undefined`, `$utf16`, `$num`, …) are
//!   treated as ordinary objects; marker-aware branches of the
//!   scaffold (`{"$num":"NaN"}` falsy, `$utf16` string spread) are
//!   approximated: `$undefined` still counts as falsy, other markers
//!   spread as plain objects. Real callers pass parsed JSON.
//! - **`select_anthropic_beta` model coercion.** JS `RegExp.test`
//!   stringifies `model`; `&str`/`Option<&str>` takes the string.
//! - **Spread of exotic JS values** (functions, Maps, Sets, Dates,
//!   typed arrays beyond `$bytes`) cannot arrive over JSON.
//! - **`FETCH_CONNECT_TIMEOUT_MS`** is read from the process env at
//!   call time, exactly like `envMs` in `runtimeConfig.js`.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

use serde_json::{Map, Value, json};

// ---- shared.js beta flags -----------------------------------------------------

/// `ANTHROPIC_BETA_BASE` (`shared.js:57`) — redact-thinking is filtered
/// out by `select_anthropic_beta` when the client asked for summarized
/// thinking.
const ANTHROPIC_BETA_BASE: [&str; 9] = [
    "claude-code-20250219",
    "oauth-2025-04-20",
    "interleaved-thinking-2025-05-14",
    "context-management-2025-06-27",
    "prompt-caching-scope-2026-01-05",
    "structured-outputs-2025-12-15",
    "fast-mode-2026-02-01",
    "redact-thinking-2026-02-12",
    "token-efficient-tools-2026-03-28",
];
const ANTHROPIC_BETA_HEAVY_AGENT: [&str; 2] = ["advanced-tool-use-2025-11-20", "effort-2025-11-24"];
const ANTHROPIC_BETA_REDACT_THINKING: &str = "redact-thinking-2026-02-12";

/// Port of `wantsThinkingSummaries` (`shared.js:74`):
/// `body?.thinking?.display === "summarized"`.
pub fn wants_thinking_summaries(body: &Value) -> bool {
    body.get("thinking")
        .and_then(|t| t.get("display"))
        .and_then(Value::as_str)
        == Some("summarized")
}

/// Port of `selectAnthropicBeta` (`shared.js:78`).
///
/// `model`/`body` map the JS `= ""` / `= null` defaults: `None` is
/// `undefined`. `/^claude-(opus|sonnet)/` is a case-sensitive prefix
/// check on the already-string model.
pub fn select_anthropic_beta(model: Option<&str>, body: Option<&Value>) -> String {
    let wants = body.is_some_and(wants_thinking_summaries);
    let model = model.unwrap_or("");
    let mut flags: Vec<&str> = ANTHROPIC_BETA_BASE
        .iter()
        .copied()
        .filter(|flag| *flag != ANTHROPIC_BETA_REDACT_THINKING || !wants)
        .collect();
    if model.starts_with("claude-opus") || model.starts_with("claude-sonnet") {
        flags.extend(ANTHROPIC_BETA_HEAVY_AGENT);
    }
    flags.join(",")
}

// ---- schema.js resolveProvider -----------------------------------------------

/// `envMs("FETCH_CONNECT_TIMEOUT_MS", 60 * 1000)`
/// (`runtimeConfig.js:35,64`): `parseInt(raw, 10)` kept when finite and
/// > 0, else the default.
fn fetch_connect_timeout_ms() -> i64 {
    const DEFAULT: i64 = 60 * 1000;
    let Ok(raw) = std::env::var("FETCH_CONNECT_TIMEOUT_MS") else {
        return DEFAULT;
    };
    if raw.is_empty() {
        return DEFAULT;
    }
    // JS parseInt: optional whitespace/sign, then decimal digits prefix.
    let t = raw.trim_start();
    let (sign, digits) = match t.strip_prefix('-') {
        Some(rest) => (-1i64, rest),
        None => (1i64, t.strip_prefix('+').unwrap_or(t)),
    };
    let digit_len = digits.bytes().take_while(|b| b.is_ascii_digit()).count();
    if digit_len == 0 {
        return DEFAULT;
    }
    let n: i64 = digits[..digit_len].parse().unwrap_or(i64::MAX);
    let n = n.saturating_mul(sign);
    if n > 0 { n } else { DEFAULT }
}

/// `PROVIDER_DEFAULTS` (`schema.js:52`). `retry` is
/// `DEFAULT_RETRY_CONFIG` (`runtimeConfig.js:128`); `timeoutMs` is the
/// env-dependent constant above.
fn provider_defaults() -> Value {
    json!({
        "baseUrl": "",
        "format": "openai",
        "headers": {},
        "auth": { "header": "Authorization", "scheme": "bearer", "source": ["accessToken", "apiKey"] },
        "forceStream": false,
        "urlSuffix": "",
        "quirks": {},
        "passthroughModels": false,
        "retry": {
            "429": { "attempts": 0, "delayMs": 0 },
            "502": { "attempts": 3, "delayMs": 3000 },
            "503": { "attempts": 3, "delayMs": 2000 },
            "504": { "attempts": 2, "delayMs": 3000 }
        },
        "timeoutMs": fetch_connect_timeout_ms(),
        "executor": "default"
    })
}

/// Canonical array-index key → Some(index): JS own-key ordering puts
/// integer indices ("0".."4294967294", no leading zeros) before string
/// keys.
fn canonical_index(key: &str) -> Option<u64> {
    if key.is_empty() || key.len() > 10 || !key.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    if key.len() > 1 && key.starts_with('0') {
        return None;
    }
    let n: u64 = key.parse().ok()?;
    (n < 4_294_967_295).then_some(n)
}

/// Own enumerable string-keyed props of an object value in JS own-key
/// order (canonical indices ascending, then insertion order).
fn ordered_entries(o: &Map<String, Value>) -> Vec<(String, Value)> {
    let mut idx: Vec<(String, Value)> = Vec::new();
    let mut rest: Vec<(String, Value)> = Vec::new();
    for (k, v) in o {
        if canonical_index(k).is_some() {
            idx.push((k.clone(), v.clone()));
        } else {
            rest.push((k.clone(), v.clone()));
        }
    }
    idx.sort_by_key(|(k, _)| canonical_index(k).unwrap_or(u64::MAX));
    idx.extend(rest);
    idx
}

/// `{...v}` spread pairs over plain JSON. `undefined`/`null`/number/
/// bool contribute nothing; objects contribute own-key-ordered props;
/// arrays contribute index props; strings contribute per-UTF-16-unit
/// index props (JS string exotic-object indices).
fn spread_pairs(v: &Value) -> Vec<(String, Value)> {
    match v {
        Value::Null => Vec::new(),
        Value::Bool(_) | Value::Number(_) => Vec::new(),
        Value::String(s) => s
            .encode_utf16()
            .enumerate()
            .map(|(i, u)| {
                (
                    i.to_string(),
                    Value::String(String::from_utf16_lossy(&[u])),
                )
            })
            .collect(),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .map(|(i, x)| (i.to_string(), x.clone()))
            .collect(),
        Value::Object(o) => {
            // `{"$undefined":true}` is the JS undefined marker — spreads
            // to nothing, like the scaffold's `js::is_undefined` check.
            if o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)) {
                return Vec::new();
            }
            ordered_entries(o)
        }
    }
}

/// Shallow `{...defaults, ...transport}` for the named sub-objects
/// (headers/auth/quirks/retry), where each side may be any JSON value.
fn merge_sub_object(defaults: &Value, transport: Option<&Value>) -> Value {
    let mut pairs = spread_pairs(defaults);
    if let Some(t) = transport {
        for (k, v) in spread_pairs(t) {
            if let Some(slot) = pairs.iter_mut().find(|(ek, _)| ek == &k) {
                slot.1 = v;
            } else {
                pairs.push((k, v));
            }
        }
    }
    let mut map = Map::new();
    for (k, v) in pairs {
        map.insert(k, v);
    }
    Value::Object(map)
}

fn get_path<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    // Property access on primitives boxes; only objects yield values.
    v.as_object().and_then(|o| o.get(key))
}

/// JS falsy check over plain JSON: null, false, 0/-0, "", plus the
/// `{"$undefined":true}` wire marker (kept for recorded-corpus parity).
fn js_falsy(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !*b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f == 0.0),
        Value::String(s) => s.is_empty(),
        Value::Object(o) => {
            o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
        }
        Value::Array(_) => false,
    }
}

/// Port of `resolveProvider` (`schema.js:73`):
/// `const transport = (entry && entry.transport) || {}` then
/// `{...PROVIDER_DEFAULTS, ...transport, headers, auth, quirks, retry}`
/// where the four sub-objects are themselves shallow merges over the
/// defaults.
pub fn resolve_provider(entry: &Value) -> Value {
    // `entry && entry.transport`: falsy entry or falsy transport -> {}.
    let empty = Value::Null;
    let transport: &Value = if js_falsy(entry) {
        &empty
    } else {
        match get_path(entry, "transport") {
            Some(t) if !js_falsy(t) => t,
            _ => &empty,
        }
    };

    // {...PROVIDER_DEFAULTS, ...transport}
    let mut pairs: Vec<(String, Value)> = Vec::new();
    if let Some(o) = provider_defaults().as_object() {
        for (k, v) in o {
            pairs.push((k.clone(), v.clone()));
        }
    }
    for (k, v) in spread_pairs(transport) {
        if let Some(slot) = pairs.iter_mut().find(|(ek, _)| ek == &k) {
            slot.1 = v;
        } else {
            pairs.push((k, v));
        }
    }

    // Explicit sub-object merges; these keys already exist so they
    // update in place (defaults position retained).
    for key in ["headers", "auth", "quirks", "retry"] {
        let defaults_v = pairs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.clone())
            .unwrap_or(Value::Null);
        let merged = merge_sub_object(&defaults_v, get_path(transport, key));
        if let Some(slot) = pairs.iter_mut().find(|(k, _)| k == key) {
            slot.1 = merged;
        } else {
            pairs.push((key.to_string(), merged));
        }
    }

    let mut map = Map::new();
    for (k, v) in pairs {
        map.insert(k, v);
    }
    Value::Object(map)
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
