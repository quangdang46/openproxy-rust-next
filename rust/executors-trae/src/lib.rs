//! Trae executor query flattening — real Rust port of 9router
//! `open-sse/executors/trae.js` (`flattenQuery`), recorded from
//! `rust/executors-trae-oracle-tmp/oracle.mjs`.
//!
//! `flattenQuery` turns the OpenAI-style `messages` array into the
//! JSON-encoded typed content-block string Trae's SOLO API expects
//! (`js/9router/open-sse/executors/trae.js:22-42`, called at `:179`).
//!
//! ## Typed API
//!
//! - [`Message`] / [`MessagePart`] / [`MessageRole`] describe the messages
//!   the JS helper reads: `content` (string or array of strings/text-part
//!   objects) and `role` (`"system"` / `"assistant"` / anything else).
//! - [`TraeQueryBlock`] / [`QueryData`] are the output envelope
//!   (`{type:"text",data:{content}}`).
//! - [`flatten_query`] joins per-message content with `"\n\n"`,
//!   prefixing `[System]\n` / `[Assistant]\n` for those roles, then
//!   serializes one block with V8-exact `JSON.stringify` semantics.
//! - `Message::from_value` / `MessagePart::from_value` and
//!   `flatten_query_value` accept plain JSON at the request-body edge.
//!
//! Inputs remain `serde_json::Value` at that edge because the JS original
//! accepts unknown values: `messages is not iterable` is the recorded V8
//! error for non-iterables; `m.content`/`m.role` reads on `null`/`undefined`
//! throw exactly as JS does. The typed constructors reject those with the
//! same bare messages.
//!
//! ## Divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - Wire-marker objects (`{"$undefined":…}`, `{"$utf16":…}`, `{"$map":…}`,
//!   …) are a rust-anything encoding artifact. The real API treats them as
//!   ordinary objects; marker-bearing replay cases are skipped/counted.
//!   `Map`/`Set` markers are the one exception at the body edge: they are
//!   revived as iterable message sequences because JS iterates them.
//! - JS `String(x)` of arbitrary values (objects with `toString`/`valueOf`,
//!   BigInt, Symbol) is unrepresentable in plain JSON; string coercion of
//!   plain JSON values is preserved, including V8 `Number::toString`.
//! - The `TraeExecutor` class, `STREAM_TIMEOUT_MS`, `TRAE_UA`, session
//!   creation, SSE consumption and fetch stay JS-only (`js_only` in
//!   `rust/executors-trae-oracle-tmp/oracle.mjs:5`).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the JS→Rust
//! transition. Scheduled for deletion with that feature. The real API
//! above is unsafe-free; the compat wire keeps unsafe buffer access, so
//! the crate cannot carry `#![forbid(unsafe_code)]` yet.

use serde_json::{Map, Value, json};

/// The three role branches of the JS helper
/// (`open-sse/executors/trae.js:36-38`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageRole {
    System,
    Assistant,
    /// Any other role value (including absent/`null`) — no prefix.
    Other,
    /// A non-string JS role, preserved verbatim by `to_value()`.
    Raw(Value),
}

impl MessageRole {
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::System => Some("system"),
            Self::Assistant => Some("assistant"),
            Self::Other | Self::Raw(_) => None,
        }
    }
}

/// A `content` array entry: a string, a `{text}` part, or an entry that
/// flattens to `""` (`open-sse/executors/trae.js:28-34`).
#[derive(Debug, Clone, PartialEq)]
pub enum MessagePart {
    Text(String),
    /// `String(p.text ?? "")` — plain JSON text value, verbatim.
    Object(Value),
    /// Any other array member (falsy/non-object) contributes `""`.
    Empty,
}

impl MessagePart {
    /// Decode one `content` array entry from plain JSON.
    pub fn from_value(v: &Value) -> Self {
        match v {
            Value::String(s) => Self::Text(s.clone()),
            Value::Object(_) | Value::Array(_) if js_truthy(v) => {
                // `??` keeps falsy text values (0, "", false); only
                // `null`/`undefined` fall back to "".
                Self::Object(prop(v, "text").filter(|t| !t.is_null()).cloned().unwrap_or_else(|| Value::String(String::new())))
            }
            _ => Self::Empty,
        }
    }

    /// The string this part contributes to the message content.
    pub fn text(&self) -> String {
        match self {
            Self::Text(s) => s.clone(),
            Self::Object(v) => js_string(v),
            Self::Empty => String::new(),
        }
    }

    /// JS-shaped part value (`null` for a part with no `text`).
    pub fn to_value(&self) -> Value {
        match self {
            Self::Text(s) => Value::String(s.clone()),
            Self::Object(v) => {
                let mut m = Map::new();
                m.insert("text".into(), v.clone());
                Value::Object(m)
            }
            Self::Empty => Value::Null,
        }
    }
}

/// One message read by `flattenQuery`: `content` then `role`
/// (`open-sse/executors/trae.js:24-38`).
#[derive(Debug, Clone, PartialEq)]
pub struct Message {
    pub content: MessageContent,
    pub role: MessageRole,
}

/// The JS `content` field: a string or an array of parts.
#[derive(Debug, Clone, PartialEq)]
pub enum MessageContent {
    String(String),
    Parts(Vec<MessagePart>),
    /// Absent, `null`, or an unconvertible value → `""`.
    Empty,
}

impl MessageContent {
    pub fn from_value(v: &Value) -> Self {
        match v {
            Value::String(s) => Self::String(s.clone()),
            Value::Array(a) => Self::Parts(a.iter().map(MessagePart::from_value).collect()),
            _ => Self::Empty,
        }
    }

    pub fn text(&self) -> String {
        match self {
            Self::String(s) => s.clone(),
            Self::Parts(parts) => parts.iter().map(MessagePart::text).collect(),
            Self::Empty => String::new(),
        }
    }

    pub fn to_value(&self) -> Value {
        match self {
            Self::String(s) => Value::String(s.clone()),
            Self::Parts(parts) => Value::Array(parts.iter().map(MessagePart::to_value).collect()),
            Self::Empty => Value::Null,
        }
    }
}

impl Message {
    pub fn new(content: MessageContent, role: MessageRole) -> Self {
        Self { content, role }
    }

    /// Decode a message from plain JSON. `null`/`undefined` receivers
    /// raise the same TypeError as the JS property reads at
    /// `open-sse/executors/trae.js:26` / `:36`.
    pub fn from_value(v: &Value) -> Result<Self, String> {
        let content = prop_or_type_error(v, "content")?;
        let content = content
            .map(MessageContent::from_value)
            .unwrap_or(MessageContent::Empty);
        let role = prop_or_type_error(v, "role")?;
        let role = match role {
            Some(v) if v.as_str() == Some("system") => MessageRole::System,
            Some(v) if v.as_str() == Some("assistant") => MessageRole::Assistant,
            Some(v) if v.is_null() => MessageRole::Other,
            Some(v) => MessageRole::Raw(v.clone()),
            None => MessageRole::Other,
        };
        Ok(Self::new(content, role))
    }

    /// The flattened text for this message, role prefix included.
    pub fn flatten(&self) -> String {
        let content = self.content.text();
        let prefix = match &self.role {
            MessageRole::System => "[System]\n",
            MessageRole::Assistant => "[Assistant]\n",
            MessageRole::Other => "",
            MessageRole::Raw(_) => "",
        };
        format!("{prefix}{content}")
    }

    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("content".into(), self.content.to_value());
        let role = match &self.role {
            MessageRole::System => json!("system"),
            MessageRole::Assistant => json!("assistant"),
            MessageRole::Other => Value::Null,
            MessageRole::Raw(v) => v.clone(),
        };
        m.insert("role".into(), role);
        Value::Object(m)
    }
}

/// The `{data:{content}}` member of the Trae query block.
#[derive(Debug, Clone, PartialEq)]
pub struct QueryData {
    pub content: String,
}

impl QueryData {
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("content".into(), Value::String(self.content.clone()));
        Value::Object(m)
    }
}

/// One typed content block in the query (`{type:"text",data:{…}}`).
#[derive(Debug, Clone, PartialEq)]
pub struct TraeQueryBlock {
    pub data: QueryData,
}

impl TraeQueryBlock {
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("type".into(), Value::String("text".into()));
        m.insert("data".into(), self.data.to_value());
        Value::Object(m)
    }
}

/// Flatten typed messages into the JSON-encoded Trae query string.
pub fn flatten_query(messages: &[Message]) -> String {
    let content = messages
        .iter()
        .map(Message::flatten)
        .collect::<Vec<_>>()
        .join("\n\n");
    let block = TraeQueryBlock {
        data: QueryData { content },
    };
    stringify(&Value::Array(vec![block.to_value()]))
}

/// Request-body edge: decode plain JSON messages and run [`flatten_query`].
/// Non-iterable `messages` report the recorded V8 error.
pub fn flatten_query_value(messages: &Value) -> Result<String, String> {
    let items = js_iterate(messages)?;
    let messages = items
        .iter()
        .map(Message::from_value)
        .collect::<Result<Vec<_>, _>>()?;
    Ok(flatten_query(&messages))
}

/// `obj[key]` — `null`/`undefined` throw the V8 TypeError, primitives
/// yield `undefined` (a missing property).
fn prop_or_type_error<'a>(obj: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match obj {
        Value::Object(o) => Ok(o.get(key)),
        Value::Null => Err(format!(
            "Cannot read properties of null (reading '{key}')"
        )),
        Value::String(_) if key == "length" => Ok(None),
        Value::Bool(_) | Value::Number(_) | Value::String(_) => Ok(None),
        Value::Array(_) => Ok(None),
        _ => Err(format!(
            "Cannot read properties of undefined (reading '{key}')"
        )),
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// JS `String(v)` for plain JSON values (including V8 number formatting).
fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items.iter().map(js_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// V8 `Number::toString` (what `String(number)` prints).
fn number_to_string(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 {
        return "0".into();
    }
    if x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0 {
        return (x as i64).to_string();
    }
    let json = serde_json::to_string(&x).unwrap_or_default();
    let (sign, json) = match json.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", json.as_str()),
    };
    let (mantissa, exponent) = match json.find(['e', 'E']) {
        Some(i) => (&json[..i], json[i + 1..].parse::<i64>().unwrap_or(0)),
        None => (json, 0),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{int}{frac}");
    let lead = all.len() - all.trim_start_matches('0').len();
    let digits = all[lead..].trim_end_matches('0');
    let k = digits.len() as i64;
    let n = int.len() as i64 - lead as i64 + exponent;
    let mut out = String::with_capacity(digits.len() + 8);
    out.push_str(sign);
    if k <= n && n <= 21 {
        out.push_str(digits);
        out.extend(std::iter::repeat_n('0', (n - k) as usize));
    } else if 0 < n && n <= 21 {
        out.push_str(&digits[..n as usize]);
        out.push('.');
        out.push_str(&digits[n as usize..]);
    } else if -6 < n && n <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-n) as usize));
        out.push_str(digits);
    } else {
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if n - 1 < 0 { '-' } else { '+' });
        out.push_str(&(n - 1).abs().to_string());
    }
    out
}

/// JS `JSON.stringify` — fixed output shape with only strings inside, so
/// V8's escaping rules are the only part needed here.
fn stringify(v: &Value) -> String {
    match v {
        Value::Array(items) => format!(
            "[{}]",
            items.iter().map(stringify).collect::<Vec<_>>().join(",")
        ),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{}:{}", quote(k), stringify(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::String(s) => quote(s),
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_to_string(n.as_f64().unwrap_or(f64::NAN)),
    }
}

/// `JSON.stringify` string escaping by UTF-16 units.
fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{09}' => out.push_str("\\t"),
            '\n' => out.push_str("\\n"),
            '\u{0c}' => out.push_str("\\f"),
            '\r' => out.push_str("\\r"),
            c if c < '\u{20}' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `for (const m of messages)` on plain JSON (and on the wire's
/// iterable markers, which the compat port forwards).
fn js_iterate(v: &Value) -> Result<Vec<Value>, String> {
    match v {
        Value::Array(items) => Ok(items.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        // The compat bridge revives JS `Map`/`Set` from wire markers;
        // those iterate in JS too.
        Value::Object(o) if o.len() == 1 => {
            let entries = o.get("$map").and_then(Value::as_array);
            let items = o.get("$set").and_then(Value::as_array);
            match (entries, items) {
                (Some(entries), _) => Ok(entries
                    .iter()
                    .map(|e| match e {
                        Value::Array(pair) if pair.len() >= 2 => pair[0].clone(),
                        other => other.clone(),
                    })
                    .collect()),
                (_, Some(items)) => Ok(items.clone()),
                _ => Err("messages is not iterable".into()),
            }
        }
        _ => Err("messages is not iterable".into()),
    }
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
