//! Real Rust port of the six pure helpers of 9router
//! `open-sse/executors/devin-cli.js` (recorded from the staged
//! `rust/executors-devin_cli/oracle.mjs`, verbatim copies of the module-scope
//! functions). The JS file now delegates these helpers to this crate; the
//! executor class, env/fs probes and ACP subprocess orchestration stay JS.
//!
//! ## Typed API
//!
//! - [`rpc`] builds the ACP JSON-RPC request line
//!   (`devin-cli.js:68-72`): `{"jsonrpc":"2.0",…}` plus a trailing newline.
//!   `id` is omitted in JS when it is `undefined`; a plain JSON `null` is a
//!   real id and is emitted as `"id":null`.
//! - [`to_mcp_tool_name`] / [`from_mcp_tool_name`] add/strip the `mcp_`
//!   prefix (`devin-cli.js:119-127`).
//! - [`extract_client_tool_results`] walks messages and returns the
//!   `mcp_<name>` → tool-result map (`devin-cli.js:152-171`).
//! - [`build_prompt_text`] flattens a conversation to one prompt string
//!   (`devin-cli.js:252-303`).
//! - [`extract_result_text`] picks text out of the final ACP result
//!   (`devin-cli.js:752-754`).
//!
//! Inputs stay `serde_json::Value` at the request-body edge: the JS original
//! accepts unknown values (`String()`/`JSON.stringify`/`for..of` coercion)
//! and the recorded TypeErrors for `null`/`undefined` receivers are part of
//! the contract. Outputs are typed Rust values; `to_value()` methods produce
//! the JS result shape when a `Value` is needed.
//!
//! ## Divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - Wire-marker objects (`{"$undefined":…}`, `{"$utf16":…}`, `{"$map":…}`,
//!   …) are a rust-anything encoding artifact. The real API treats them as
//!   ordinary JSON objects; marker cases are skipped/counted in replay.
//! - JS `String()` on objects with custom `toString`/`valueOf`, BigInt,
//!   Symbol and `-0`/`NaN` number markers is unrepresentable in plain JSON;
//!   plain-JSON `String()` (including V8 number formatting) is preserved.
//! - JS `Map` identity keys are compared by JSON shape here; the corpus
//!   never keys tool ids on objects.
//! - The executor class, `resolveDevinBin`, `ensureClientToolsScript`,
//!   `buildClientToolsMcp`, `CLIENT_TOOLS_MCP_SCRIPT` and
//!   `resolveWorkspaceCwd` stay JS (fs/env/spawn — `js_only` in
//!   `docs/migration/incoming/executors-devin_cli.md`).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default `napi-compat`
//! feature so `index.cjs` keeps working during the transition. The real API
//! above is unsafe-free; the compat wire retains unsafe buffer access, so
//! the crate cannot carry `#![forbid(unsafe_code)]` yet.
//!
//! Verification: `tests/recorded.rs` replays all 271 recorded cases through
//! the typed API; `tests/unit.rs` covers typed domain semantics the corpus
//! under-covers. Final test execution is owner-run.

use serde_json::{Map, Value};

const MCP_TOOL_PREFIX: &str = "mcp_";

/// A JSON-RPC request line for the Devin ACP stdio bridge.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RpcRequest {
    pub method: String,
    pub params: String,
    /// JS `id !== undefined`; a JSON `null` counts as present.
    pub id: Option<String>,
}

impl RpcRequest {
    /// Build from request-body JSON, preserving V8 `JSON.stringify` shape.
    pub fn new(method: &Value, params: &Value, id: Option<&Value>) -> Result<Self, String> {
        Ok(Self {
            method: stringify(method)?,
            params: stringify(params)?,
            id: id.filter(|v| !is_undef(v)).map(stringify).transpose()?,
        })
    }

    /// The newline-terminated ACP request line.
    pub fn to_line(&self) -> String {
        let mut out = format!(
            "{{\"jsonrpc\":\"2.0\",\"method\":{},\"params\":{}",
            self.method, self.params
        );
        if let Some(id) = &self.id {
            out.push_str(",\"id\":");
            out.push_str(id);
        }
        out.push_str("}\n");
        out
    }
}

/// `rpc` (`devin-cli.js:68`) over plain request-body JSON.
pub fn rpc(method: &Value, params: &Value, id: Option<&Value>) -> Result<String, String> {
    RpcRequest::new(method, params, id).map(|r| r.to_line())
}

/// `toMcpToolName` (`devin-cli.js:119`) over plain JSON; `None` is JS
/// `undefined`, modeled as a receiver TypeError.
pub fn to_mcp_tool_name(name: Option<&Value>) -> Result<String, String> {
    let s = require_string(name, "name", "startsWith")?;
    if s.starts_with(MCP_TOOL_PREFIX) {
        Ok(s.to_string())
    } else {
        Ok(format!("{MCP_TOOL_PREFIX}{s}"))
    }
}

/// `fromMcpToolName` (`devin-cli.js:122`) over plain JSON.
pub fn from_mcp_tool_name(name: Option<&Value>) -> Result<String, String> {
    let s = require_string(name, "name", "startsWith")?;
    Ok(s.strip_prefix(MCP_TOOL_PREFIX).unwrap_or(s).to_string())
}

/// The tool ids discovered while walking assistant messages, in insertion
/// order; a repeated id replaces its name (JS `Map.set`).
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ToolIdIndex(Vec<(Value, String)>);

impl ToolIdIndex {
    pub fn set(&mut self, id: &Value, name: &str) -> Result<(), String> {
        let mcp = to_mcp_tool_name(Some(&Value::String(name.to_string())))?;
        if let Some(entry) = self.0.iter_mut().find(|(key, _)| same_key(key, id)) {
            entry.1 = mcp;
        } else {
            self.0.push((id.clone(), mcp));
        }
        Ok(())
    }

    pub fn get(&self, id: &Value) -> Option<&str> {
        self.0
            .iter()
            .find(|(key, _)| same_key(key, id))
            .map(|(_, name)| name.as_str())
    }
}

/// Tool results keyed by MCP tool name — the JS `results` plain object.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ClientToolResults(Map<String, Value>);

impl ClientToolResults {
    pub fn insert(&mut self, name: &str, content: Value) {
        self.0.insert(name.to_string(), content);
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        self.0.get(name)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn to_value(&self) -> Value {
        Value::Object(self.0.clone())
    }
}

/// `extractClientToolResults` (`devin-cli.js:152`) over plain JSON messages.
pub fn extract_client_tool_results(messages: &Value) -> Result<ClientToolResults, String> {
    let mut ids = ToolIdIndex::default();
    let mut results = ClientToolResults::default();
    for m in iterate(messages, "messages")? {
        if matches!(m, Value::Null) {
            continue; // m?.role
        }
        let role = prop(&m, "role");
        if strict_eq(role, "assistant") {
            if let Some(Value::Array(calls)) = prop(&m, "tool_calls") {
                for tc in calls {
                    if matches!(tc, Value::Null) {
                        continue; // tc?.function?.name || tc?.name
                    }
                    let name = first_truthy(&[
                        prop(tc, "function").and_then(|f| prop(f, "name")),
                        prop(tc, "name"),
                    ]);
                    if let (Some(id), Some(name)) = (first_truthy(&[prop(tc, "id")]), name)
                        && let Some(name) = name.as_str()
                    {
                        ids.set(id, name)?;
                    }
                }
            }
            if let Some(Value::Array(content)) = prop(&m, "content") {
                for block in content {
                    if strict_eq(prop(block, "type"), "tool_use")
                        && let (Some(id), Some(name)) =
                            (first_truthy(&[prop(block, "id")]), first_truthy(&[prop(block, "name")]))
                        && let Some(name) = name.as_str()
                    {
                        ids.set(id, name)?;
                    }
                }
            }
        }
        if strict_eq(role, "tool")
            && let Some(id) = first_truthy(&[prop(&m, "tool_call_id")])
            && let Some(name) = ids.get(id)
        {
            results.insert(name, content_string_or_json(prop(&m, "content"))?);
        }
        if strict_eq(role, "user")
            && let Some(Value::Array(content)) = prop(&m, "content")
        {
            for block in content {
                if strict_eq(prop(block, "type"), "tool_result")
                    && let Some(id) = first_truthy(&[prop(block, "tool_use_id")])
                    && let Some(name) = ids.get(id)
                {
                    results.insert(name, content_string_or_json(prop(block, "content"))?);
                }
            }
        }
    }
    Ok(results)
}

/// `[System]` / `[Assistant]` / `[Tool]` / `[User]` prompt section.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PromptSection {
    pub label: &'static str,
    pub text: String,
}

impl PromptSection {
    pub fn render(&self) -> String {
        format!("[{}]\n{}", self.label, self.text)
    }
}

/// `buildPromptText` (`devin-cli.js:252`) over plain JSON messages.
pub fn build_prompt_text(messages: &Value) -> Result<String, String> {
    let mut sections = Vec::new();
    for m in iterate(messages, "messages")? {
        prop_or_type_error(&m, "role")?;
        let role = first_truthy(&[prop(&m, "role")])
            .map(js_string)
            .unwrap_or_else(|| "user".to_string());
        let mut text = message_text(&m, &role)?;
        if text.trim().is_empty() {
            continue;
        }
        let label = match role.as_str() {
            "system" => "System",
            "assistant" => "Assistant",
            "tool" => "Tool",
            _ => "User",
        };
        sections.push(PromptSection {
            label,
            text: std::mem::take(&mut text),
        });
    }
    let joined = sections
        .iter()
        .map(PromptSection::render)
        .collect::<Vec<_>>()
        .join("\n\n");
    Ok(if joined.is_empty() {
        "(empty)".to_string()
    } else {
        joined
    })
}

/// `extractResultText` (`devin-cli.js:752`) — first string of
/// `content` / `text` / `message.content`, else the joined assistant
/// contents of `messages`, else `""`.
pub fn extract_result_text(result: Option<&Value>) -> Result<String, String> {
    let result = match result {
        Some(v @ Value::Object(_)) => v,
        Some(Value::Null) => return Err("Cannot read properties of null (reading 'content')".into()),
        None => return Err("Cannot read properties of undefined (reading 'content')".into()),
        Some(primitive) => primitive, // JS boxes primitives; property reads yield undefined
    };
    for key in ["content", "text"] {
        if let Some(v) = prop(result, key)
            && let Value::String(s) = v
        {
            return Ok(s.clone());
        }
    }
    if let Some(msg) = prop(result, "message")
        && !is_falsy(msg)
        && let Some(Value::String(s)) = prop(msg, "content")
    {
        return Ok(s.clone());
    }
    if let Some(Value::Array(msgs)) = prop(result, "messages") {
        let mut parts = Vec::new();
        for m in msgs {
            prop_or_type_error(m, "role")?;
            if strict_eq(prop(m, "role"), "assistant") {
                let content = first_truthy(&[prop(m, "content")])
                    .map(js_string)
                    .unwrap_or_default();
                parts.push(content);
            }
        }
        return Ok(parts.join("\n"));
    }
    Ok(String::new())
}

// ─── Plain-JSON semantics (the JS-semantics scaffold stays in `port.rs`) ───

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None, // JS primitives box; no own property of interest
    }
}

fn prop_or_type_error<'a>(v: &'a Value, key: &str) -> Result<Option<&'a Value>, String> {
    match v {
        Value::Null => Err(format!("Cannot read properties of null (reading '{key}')")),
        v => Ok(prop(v, key)),
    }
}

fn is_undef(v: &Value) -> bool {
    v.as_object().is_some_and(|o| {
        o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true))
    })
}

fn is_falsy(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Bool(b) => !b,
        Value::Number(n) => n.as_f64().is_none_or(|n| n == 0.0 || n.is_nan()),
        Value::String(s) => s.is_empty(),
        _ => false,
    }
}

fn require_string<'a>(v: Option<&'a Value>, name: &str, method: &str) -> Result<&'a str, String> {
    match v {
        None => Err(format!(
            "Cannot read properties of undefined (reading '{method}')"
        )),
        Some(Value::Null) => Err(format!(
            "Cannot read properties of null (reading '{method}')"
        )),
        Some(Value::String(s)) => Ok(s),
        Some(_) => Err(format!("{name}.{method} is not a function")),
    }
}

fn strict_eq(v: Option<&Value>, s: &str) -> bool {
    v.and_then(Value::as_str) == Some(s)
}

fn first_truthy<'a>(values: &[Option<&'a Value>]) -> Option<&'a Value> {
    values.iter().flatten().copied().find(|v| !is_falsy(v))
}

fn same_key(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Null, Value::Null) => true,
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::String(x), Value::String(y)) => x == y,
        _ => false,
    }
}

fn js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".into(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

fn content_string_or_json(content: Option<&Value>) -> Result<Value, String> {
    match content {
        Some(Value::String(s)) => Ok(Value::String(s.clone())),
        other => Ok(Value::String(
            stringify(other.filter(|v| !matches!(v, Value::Null)).unwrap_or(&Value::String(String::new())))?,
        )),
    }
}

fn iterate(v: &Value, label: &str) -> Result<Vec<Value>, String> {
    match v {
        Value::Array(items) => Ok(items.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err(format!("{label} is not iterable")),
    }
}

/// V8 `JSON.stringify` over plain JSON, with insertion order from
/// `preserve_order` and exact number/string escaping.
fn stringify(v: &Value) -> Result<String, String> {
    match v {
        Value::Array(items) => Ok(format!(
            "[{}]",
            items
                .iter()
                .map(stringify)
                .collect::<Result<Vec<_>, _>>()?
                .join(",")
        )),
        Value::Object(o) => Ok(format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| Ok(format!("{}:{}", quote(k), stringify(v)?)))
                .collect::<Result<Vec<_>, String>>()?
                .join(",")
        )),
        Value::String(s) => Ok(quote(s)),
        Value::Null => Ok("null".into()),
        Value::Bool(b) => Ok(b.to_string()),
        Value::Number(n) => Ok(js_bridge::js::number_to_string(
            n.as_f64().unwrap_or(f64::NAN),
        )),
    }
}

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

fn message_text(m: &Value, role: &str) -> Result<String, String> {
    let mut text = String::new();
    match prop(m, "content") {
        Some(Value::String(s)) => text.push_str(s),
        Some(Value::Array(parts)) => {
            for p in parts {
                if matches!(p, Value::Null) || !matches!(p, Value::Object(_)) {
                    continue;
                }
                if strict_eq(prop(p, "type"), "text") {
                    text.push_str(
                        &first_truthy(&[prop(p, "text")])
                            .map(js_string)
                            .unwrap_or_default(),
                    );
                } else if strict_eq(prop(p, "type"), "tool_use") {
                    let name = prop(p, "name").map(js_string).unwrap_or_else(|| "undefined".into());
                    let id = prop(p, "id").map(js_string).unwrap_or_else(|| "undefined".into());
                    let input = stringify(
                        prop(p, "input")
                            .filter(|v| !matches!(v, Value::Null))
                            .unwrap_or(&Value::Object(Map::new())),
                    )?;
                    text.push_str(&format!("\n[Tool call {name} id={id}]\n{input}\n"));
                } else if strict_eq(prop(p, "type"), "tool_result") {
                    let c = content_string_or_json(prop(p, "content"))?;
                    let c = c.as_str().map(str::to_string).unwrap_or_else(|| js_string(&c));
                    let id = prop(p, "tool_use_id")
                        .map(js_string)
                        .unwrap_or_else(|| "undefined".into());
                    text.push_str(&format!("\n[Tool result id={id}]\n{c}\n"));
                }
            }
        }
        _ => {}
    }
    if role == "assistant"
        && let Some(Value::Array(calls)) = prop(m, "tool_calls")
        && !calls.is_empty()
    {
        let mut parts = Vec::new();
        for tc in calls {
            prop_or_type_error(tc, "function")?;
            let name = first_truthy(&[
                prop(tc, "function").and_then(|f| prop(f, "name")),
                prop(tc, "name"),
            ])
            .map(js_string)
            .unwrap_or_else(|| "tool".into());
            let empty = Value::Object(Map::new());
            let args = first_truthy(&[
                prop(tc, "function").and_then(|f| prop(f, "arguments")),
                prop(tc, "arguments"),
            ])
            .unwrap_or(&empty);
            let arg_str = match args {
                Value::String(s) => s.clone(),
                other => stringify(other)?,
            };
            let id = prop(tc, "id").map(js_string).unwrap_or_else(|| "undefined".into());
            parts.push(format!("[Tool call {name} id={id}]\n{arg_str}"));
        }
        let mut segments = Vec::new();
        if !text.is_empty() {
            segments.push(std::mem::take(&mut text));
        }
        segments.extend(parts);
        text = segments.join("\n\n");
    }
    if role == "tool" {
        let c = match prop(m, "content") {
            Some(Value::String(s)) => s.clone(),
            Some(other) => stringify(other)?,
            None => stringify(&Value::String(String::new()))?,
        };
        let id = first_truthy(&[prop(m, "tool_call_id")])
            .map(js_string)
            .unwrap_or_default();
        text = format!("[Tool result id={id}]\n{c}");
    }
    Ok(text)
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
