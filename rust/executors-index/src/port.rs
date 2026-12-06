//! The Rust port of `open-sse/executors/index.js`.
//!
//! `hasSpecializedExecutor(provider)` — `!!executors[provider]`, a property
//! lookup that also sees `Object.prototype` members (`"toString"`,
//! `"constructor"`, `"__proto__"`, … are truthy). `getExecutor` returns live
//! executor class instances and mutates `defaultCache` — stays JS-side
//! (see `js_only` in rust-anything.json).

#![forbid(unsafe_code)]

use serde_json::Value;

/// Own keys of the `executors` map literal (`open-sse/executors/index.js:38-92`).
pub const SPECIALIZED_EXECUTORS: &[&str] = &[
    "antigravity",
    "azure",
    "gemini-cli",
    "github",
    "iflow",
    "qoder",
    "qoder-cn",
    "kiro",
    "kimchi",
    "codex",
    "cursor",
    "cu",
    "vertex",
    "vertex-partner",
    "opencode",
    "opencode-go",
    "opencode-zen",
    "grok-web",
    "grok-cli",
    "gcli",
    "gb",
    "perplexity-web",
    "deepseek-web",
    "gemini-web",
    "muse-web",
    "veoaifree-web",
    "veo-free",
    "uc-web",
    "chatgpt-web",
    "ollama-local",
    "commandcode",
    "xiaomi-tokenplan",
    "xiaomi-mimo",
    "mimo-free",
    "mmf",
    "codebuddy-cn",
    "codebuddy-intl",
    "trae",
    "zed",
    "windsurf",
    "minimax-code",
    "minimax-code-global",
    "devin-cli",
    "bedrock",
    "br",
    "bedrock-xai",
    "brx",
];

/// `Object.prototype` members reachable through `executors[provider]`.
pub const OBJECT_PROTOTYPE_PROPS: &[&str] = &[
    "constructor",
    "hasOwnProperty",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toLocaleString",
    "toString",
    "valueOf",
    "__defineGetter__",
    "__defineSetter__",
    "__lookupGetter__",
    "__lookupSetter__",
    "__proto__",
];

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

/// JS `ToPropertyKey` → `ToString` for the bracket lookup `executors[provider]`.
fn to_property_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                i.to_string()
            } else if let Some(u) = n.as_u64() {
                u.to_string()
            } else {
                js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
            }
        }
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    to_property_key(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if o.len() == 1 && o.contains_key("$num") {
                let n = o
                    .get("$num")
                    .and_then(|x| x.as_str())
                    .map(|s| match s {
                        "NaN" => f64::NAN,
                        "Infinity" => f64::INFINITY,
                        "-Infinity" => f64::NEG_INFINITY,
                        "-0" => -0.0,
                        _ => s.parse::<f64>().unwrap_or(f64::NAN),
                    })
                    .unwrap_or(f64::NAN);
                js_bridge::js::number_to_string(n)
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else {
                // Plain objects/arrays without a custom toString → "[object Object]".
                "[object Object]".to_string()
            }
        }
    }
}

/// Port of `getExecutor` — js_only: returns executor class instances and
/// mutates `defaultCache`; object identity cannot cross the bridge.
pub fn get_executor(_provider: serde_json::Value) -> Result<serde_json::Value, String> {
    Err("js_only: export stays JS-side (see rust-anything.json)".into())
}

/// Port of `hasSpecializedExecutor` (`open-sse/executors/index.js:100`).
pub fn has_specialized_executor(provider: serde_json::Value) -> Result<serde_json::Value, String> {
    let key = if is_undef(&provider) {
        // ToPropertyKey(undefined) → "undefined"
        "undefined".to_string()
    } else {
        to_property_key(&provider)
    };
    Ok(Value::Bool(
        SPECIALIZED_EXECUTORS.contains(&key.as_str())
            || OBJECT_PROTOTYPE_PROPS.contains(&key.as_str()),
    ))
}
