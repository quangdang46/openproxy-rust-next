//! Kiro executor response helpers — real Rust port of the nine pure helpers
//! recorded from 9router `open-sse/executors/kiro.js` (`oracle.mjs` is a
//! staged copy of the module-private helpers; the JS file itself exports only
//! `KiroExecutor`). Source lines refer to `js/9router/open-sse/executors/kiro.js`
//! at the pinned reference commit.
//!
//! ## Typed API
//!
//! - [`concat_chunks`] copies typed-array chunks into one byte buffer.
//! - [`append_repair_instruction`] appends a repair instruction to the
//!   current user turn of a cloned Kiro request body.
//! - [`normalize_stop_reason`] canonicalizes a stop reason;
//!   [`StopReason`] is the typed result (`null` → [`StopReason::None`]).
//! - [`stop_disposition`] classifies a stop reason via [`Disposition`], and
//!   [`merge_stop_reason`] keeps the more severe of two raw reasons.
//! - [`is_ellipsis_only`] / [`is_short_future_action`] detect incomplete
//!   final answers.
//! - [`encode_sse_error`] renders an upstream error as an SSE payload.
//! - [`order_kiro_base_urls`] regionalizes and orders Kiro service URLs.
//!
//! The `*_value` entry points accept `serde_json::Value` where the JS
//! original applies `String()`/`Array.isArray()`/typed-array coercions to
//! unknown values. They carry the recorded V8 error messages as `String`s;
//! real callers should use the typed functions.
//!
//! ## Documented divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - rust-anything wire markers (`{"$bytes":…}`, `{"$undefined":…}`,
//!   `{"$utf16":…}`, …) are transport artifacts. The typed API treats them
//!   as ordinary JSON; marker-bearing corpus arguments are skipped/counted
//!   in `tests/recorded.rs`. The `napi-compat` port retains full JS behavior.
//! - JS `String()` on arbitrary objects (custom `toString`/`valueOf`,
//!   prototypes) is unrepresentable in plain JSON; plain-JSON coercion is
//!   implemented for the recorded shapes.
//! - JS `text.length` counts UTF-16 code units in
//!   [`is_short_future_action`]; Rust counts code units explicitly.
//! - The executor class, stream IO, env helpers and `inspectSSEChunk`
//!   (mutation-only) stay JS — they are `js_only` in the oracle.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the JS→Rust
//! transition. See the feature comment in `Cargo.toml` for sunset criteria.

use serde_json::{Map, Value, json};
use std::sync::LazyLock;

const TOOL_REPAIR: &str = "Retry the previous response because its Kiro tool_call wrapper was malformed. If you use the wrapper tool named tool_call, its input must contain a non-empty name and an arguments field.";
const ELLIPSIS_REPAIR: &str = "Retry the previous response because it ended with only an ellipsis. Return the complete final answer, not only ... or ….";
const SHORT_FINAL_REPAIR: &str = "Retry the previous response because its final only announced a future action. Complete the check now and return the result or a concrete blocker.";
const DEFAULT_REPAIR: &str = "Retry the previous incomplete Kiro response.";
const SHORT_FINAL_MAX_UNITS: usize = 800;

fn js_regex(pat: &str) -> regex::Regex {
    // INFALLIBLE: patterns are compile-time constants ported verbatim.
    regex::Regex::new(pat).expect("valid regex")
}

// JS `\b` is ASCII-only; wrap each as `(?-u:\b)` so Rust's Unicode-aware
// regex matches JS. `iu` flags map to `(?i)`.
static SHORT_FUTURE_ACTION: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)^(?:(?:(?:現在|接著|接下來|下一步)[，,:：\s]*(?:我(?:只)?(?:會|要|將|再)?\s*)?|我只再)(?:補|查|確認|驗證|追(?:查|蹤)?|繼續|檢查|測試)|我(?:會|要|將)(?:再|重新)?(?:補(?:齊|查)?|抓取|查(?:詢)?|確認|驗證|追(?:查|蹤)?|繼續|檢查|測試)|(?:(?:next|now|then)(?-u:\b)[\s,:-]*)?(?:i(?:'ll| will| am going to| need to)|let me)\s+(?:verify|check|confirm|validate|investigate|trace|continue|follow up|test)(?-u:\b))",
    )
});
static OBSERVED_TRAILING_FUTURE_ACTION: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)^目前證據顯示[\s\S]{1,700}[。.!?；;]\s*最後補查\s+504\s+access\s+log[，,]\s*確認\s+host[／/]路徑與是否為集中流量[。.!]?$",
    )
});
static ENGLISH_FUTURE_ACTION: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)^(?:(?:next|now|then)(?-u:\b)[\s,:-]*)?(?:i(?:'ll| will| am going to| need to)|let me)\s+(?:verify|check|confirm|validate|investigate|trace|continue|follow up|test)(?-u:\b)",
    )
});
static ENGLISH_RESULT_CLAUSE: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)(?:[:;\n]|[.!?]\s+\S|(?-u:\b)(?:status|checksum|response|deployment)\s+(?:is|are|was|were|matches?|equals?|returned)(?-u:\b))",
    )
});
static CHINESE_FUTURE_ACTION: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"^(?:(?:現在|接著|接下來|下一步)[，,:：\s]*(?:我(?:只)?(?:會|要|將|再)?\s*)?|我只再|我(?:會|要|將)(?:再|重新)?)(?:補|抓取|查|確認|驗證|追|繼續|檢查|測試)",
    )
});
static CHINESE_RESULT_CLAUSE: LazyLock<regex::Regex> =
    LazyLock::new(|| js_regex(r"(?:[。！？]\s*\S|(?:版本|狀態|回應|結果|部署|校驗碼)(?:是|為|等於|顯示))"));
static USER_WAIT: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)(?:請(?:你|先)|你(?:先|需要|可以|提供|確認|批准|允許)|等待(?:你|使用者)|等你|核准|同意|授權|(?-u:\b)(?:after|when|once)\s+you(?-u:\b)|(?-u:\b)your\s+(?:approval|confirmation|permission|input)(?-u:\b)|(?-u:\b)wait(?:ing)?\s+for\s+you(?-u:\b)|(?-u:\b)please\s+(?:approve|confirm|provide|send)(?-u:\b))",
    )
});
static COMPLETED_FINAL: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)(?:已(?:經)?完成|完成(?:了|驗證|確認)|修復完成|確認無誤|驗證(?:完成|通過)|測試(?:均)?通過|結論|總結|(?-u:\b)(?:done|completed|fixed|verified|confirmed|passed|in conclusion|summary)(?-u:\b)|(?-u:\b)(?:is|are) complete(?-u:\b))",
    )
});
static RESULT_EVIDENCE: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(
        r"(?i)(?:顯示|發現|因此|成功|失敗|正常|無錯誤|沒有錯誤|(?-u:\b)(?:found|shows?|showed|because|therefore|succeeded|failed|healthy|green|no errors?)(?-u:\b))",
    )
});
static SERVICE_REGION_RE: LazyLock<regex::Regex> =
    LazyLock::new(|| js_regex(r"//([a-z]+)\.[a-z0-9-]+\.amazonaws\.com"));
static HOST_RE: LazyLock<regex::Regex> =
    LazyLock::new(|| js_regex(r"([a-z]+)\.[a-z0-9-]+\.amazonaws\.com"));

/// Canonical stop reason returned by [`normalize_stop_reason`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    None,
    EndTurn,
    ToolUse,
    MaxTokens,
    Other,
}

impl StopReason {
    /// JS string result (`null` for [`StopReason::None`]).
    pub fn as_str(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::EndTurn => Some("end_turn"),
            Self::ToolUse => Some("tool_use"),
            Self::MaxTokens => Some("max_tokens"),
            Self::Other => None,
        }
    }

    /// JS-shaped value: `null` or a string.
    pub fn to_value(self) -> Value {
        self.as_str().map(Value::from).unwrap_or(Value::Null)
    }
}

/// How a stop reason should be handled (`stopDisposition`, kiro.js:153).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Disposition {
    RetryableProtocolFailure,
    TerminalIncomplete,
    TerminalRefusal,
    Length,
    UnknownFailure,
    ToolUse,
    Complete,
}

impl Disposition {
    /// The exact JS disposition string.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::RetryableProtocolFailure => "retryable_protocol_failure",
            Self::TerminalIncomplete => "terminal_incomplete",
            Self::TerminalRefusal => "terminal_refusal",
            Self::Length => "length",
            Self::UnknownFailure => "unknown_failure",
            Self::ToolUse => "tool_use",
            Self::Complete => "complete",
        }
    }
}

/// JS `String(value || "")` on plain JSON, with JS trim (WhiteSpace,
/// LineTerminator, U+FEFF). Non-string truthy values use V8-style `ToString`.
fn js_text(value: &Value) -> String {
    if !js_truthy(value) {
        return String::new();
    }
    match value {
        Value::String(s) => js_trim(s).to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_string(n),
        Value::Array(items) => js_trim(
            &items
                .iter()
                .map(|v| match v {
                    Value::Null => String::new(),
                    other => js_to_string(other),
                })
                .collect::<Vec<_>>()
                .join(","),
        )
        .to_string(),
        Value::Object(_) => "[object Object]".to_string(),
        Value::Null => String::new(),
    }
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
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

fn js_to_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => number_string(n),
        Value::Array(items) => items
            .iter()
            .map(|x| match x {
                Value::Null => String::new(),
                other => js_to_string(other),
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

/// V8 `Number::toString` / `JSON.stringify` number formatting: shortest
/// digits with JS's decimal/exponent thresholds and `e+21` (serde_json
/// prints `1e21`).
fn number_string(n: &serde_json::Number) -> String {
    if let Some(i) = n.as_i64() {
        return i.to_string();
    }
    if let Some(u) = n.as_u64() {
        return u.to_string();
    }
    let x = n.as_f64().unwrap_or(f64::NAN);
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity" } else { "-Infinity" }.into();
    }
    if x == 0.0 || (x.fract() == 0.0 && x.abs() < 9_007_199_254_740_992.0) {
        return (x as i64).to_string();
    }
    let json = serde_json::to_string(&x).unwrap_or_default();
    let (sign, json) = json.strip_prefix('-').map_or(("", json.as_str()), |r| ("-", r));
    let (mantissa, exponent) = match json.find(['e', 'E']) {
        Some(i) => (&json[..i], json[i + 1..].parse::<i64>().unwrap_or(0)),
        None => (json, 0),
    };
    let (int, frac) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let all = format!("{int}{frac}");
    let lead = all.len() - all.trim_start_matches('0').len();
    let digits = all[lead..].trim_end_matches('0');
    let k = digits.len() as i64;
    let decimal = int.len() as i64 - lead as i64 + exponent;
    let mut out = String::with_capacity(digits.len() + 8);
    out.push_str(sign);
    if k <= decimal && decimal <= 21 {
        out.push_str(digits);
        out.extend(std::iter::repeat_n('0', (decimal - k) as usize));
    } else if 0 < decimal && decimal <= 21 {
        out.push_str(&digits[..decimal as usize]);
        out.push('.');
        out.push_str(&digits[decimal as usize..]);
    } else if -6 < decimal && decimal <= 0 {
        out.push_str("0.");
        out.extend(std::iter::repeat_n('0', (-decimal) as usize));
        out.push_str(digits);
    } else {
        let e = decimal - 1;
        out.push_str(&digits[..1]);
        if k > 1 {
            out.push('.');
            out.push_str(&digits[1..]);
        }
        out.push('e');
        out.push(if e < 0 { '-' } else { '+' });
        out.push_str(&e.abs().to_string());
    }
    out
}

fn is_string(v: &Value) -> bool {
    matches!(v, Value::String(_))
}

/// `concatChunks` (kiro.js:63): copy each chunk into `total_bytes` bytes
/// at the running `byteLength` offset. A non-iterable `chunks` value is a
/// caller error; typed callers pass `&[Vec<u8>]`.
pub fn concat_chunks(chunks: &[Vec<u8>]) -> Vec<u8> {
    let total: usize = chunks.iter().map(Vec::len).sum();
    let mut output = vec![0u8; total];
    let mut offset = 0;
    for chunk in chunks {
        output[offset..offset + chunk.len()].copy_from_slice(chunk);
        offset += chunk.len();
    }
    output
}

/// Plain-JSON entry point for [`concat_chunks`]. Returns the JS-shaped
/// `{"$bytes": …}` value; errors carry the recorded V8 messages.
pub fn concat_chunks_value(chunks: &Value, total_bytes: &Value) -> Result<Value, String> {
    let items = js_iterate(chunks, "chunks")?;
    let mut output = typed_array_bytes(total_bytes)?;
    let mut offset: f64 = 0.0;
    for chunk in &items {
        let source = typed_array_set_source(chunk)?;
        let start = to_index(&Value::from(offset))?;
        if start + source.len() > output.len() {
            return Err("offset is out of bounds".into());
        }
        output[start..start + source.len()].copy_from_slice(&source);
        offset += typed_array_byte_length(chunk);
    }
    Ok(json!({ "$bytes": output }))
}

fn js_iterate(v: &Value, name: &str) -> Result<Vec<Value>, String> {
    match v {
        Value::Array(items) => Ok(items.clone()),
        Value::String(s) => Ok(s.chars().map(|c| Value::String(c.to_string())).collect()),
        _ => Err(format!("{name} is not iterable")),
    }
}

/// `new Uint8Array(v)` bytes for the recorded shapes: arrays copy each
/// element as a byte; other primitives give that many zero bytes.
fn typed_array_bytes(v: &Value) -> Result<Vec<u8>, String> {
    match v {
        Value::Array(items) => items.iter().map(to_uint8).collect(),
        Value::Object(o) => {
            let len = to_length(o.get("length"));
            let mut out = Vec::with_capacity(len.min(1 << 20));
            for i in 0..len {
                out.push(to_uint8(o.get(&i.to_string()).unwrap_or(&Value::Null))?);
            }
            Ok(out)
        }
        _ => Ok(vec![0u8; to_index(v)?]),
    }
}

fn to_uint8(v: &Value) -> Result<u8, String> {
    match v {
        Value::Null => Ok(0),
        Value::Bool(b) => Ok(u8::from(*b)),
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            Ok(if f.is_finite() && f > 0.0 { f.trunc() as u8 } else { 0 })
        }
        Value::String(s) => s
            .trim()
            .parse::<f64>()
            .map(|f| if f.is_finite() && f > 0.0 { f.trunc() as u8 } else { 0 })
            .map_err(|_| "offset is out of bounds".into()),
        _ => Ok(0),
    }
}

fn to_number(v: &Value) -> f64 {
    match v {
        Value::Null => 0.0,
        Value::Bool(b) => f64::from(*b),
        Value::Number(n) => n.as_f64().unwrap_or(f64::NAN),
        Value::String(s) => s.trim().parse().unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

fn to_length(v: Option<&Value>) -> usize {
    match v.map(to_number).unwrap_or(f64::NAN) {
        n if n.is_nan() || n <= 0.0 => 0,
        n if n >= 9_007_199_254_740_991.0 => 9_007_199_254_740_991usize,
        n => n.trunc() as usize,
    }
}

fn to_index(v: &Value) -> Result<usize, String> {
    let n = to_number(v);
    if n.is_nan() || n < 0.0 {
        Err("offset is out of bounds".into())
    } else {
        Ok(to_length(Some(&Value::from(n))))
    }
}

/// Typed-array source bytes for `output.set(chunk, offset)`.
fn typed_array_set_source(v: &Value) -> Result<Vec<u8>, String> {
    match v {
        Value::Array(items) => items.iter().map(to_uint8).collect(),
        Value::String(s) => Ok(s.encode_utf16().collect::<Vec<_>>().iter().map(|u| *u as u8).collect()),
        Value::Null => Err("Cannot convert undefined or null to object".into()),
        _ => Ok(Vec::new()),
    }
}

fn typed_array_byte_length(v: &Value) -> f64 {
    match v {
        Value::Array(items) => items.len() as f64,
        Value::Object(o) => o.get("byteLength").map(to_number).unwrap_or(f64::NAN),
        _ => f64::NAN,
    }
}

/// Instruction kinds recognized by `appendRepairInstruction` (kiro.js:128).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RepairKind {
    Tool,
    Ellipsis,
    ShortFinal,
    Other,
}

impl RepairKind {
    /// Look up the JS `REPAIR_INSTRUCTIONS[kind]` key.
    pub fn from_name(name: &str) -> Self {
        match name {
            "tool" => Self::Tool,
            "ellipsis" => Self::Ellipsis,
            "short_final" => Self::ShortFinal,
            _ => Self::Other,
        }
    }

    /// The exact instruction text appended to the user turn.
    pub fn instruction(self) -> &'static str {
        match self {
            Self::Tool => TOOL_REPAIR,
            Self::Ellipsis => ELLIPSIS_REPAIR,
            Self::ShortFinal => SHORT_FINAL_REPAIR,
            Self::Other => DEFAULT_REPAIR,
        }
    }
}

/// `appendRepairInstruction` (kiro.js:128) on a plain-JSON request body.
/// The input is deep-cloned (JS `structuredClone`) and the instruction is
/// appended to `conversationState.currentMessage.userInputMessage.content`.
pub fn append_repair_instruction(body: Value, kind: RepairKind) -> Result<Value, String> {
    let mut repaired = if js_truthy(&body) { body } else { json!({}) };
    let instruction = kind.instruction();
    let msg = repaired
        .get("conversationState")
        .and_then(|v| v.get("currentMessage"))
        .and_then(|v| v.get("userInputMessage"));
    let Some(m) = msg else {
        return Ok(repaired);
    };
    if !js_truthy(m) {
        return Ok(repaired);
    }
    let content = match m.get("content") {
        Some(Value::String(s)) => s.as_str(),
        _ => "",
    };
    let new_content = if content.is_empty() {
        instruction.to_string()
    } else {
        format!("{content}\n\n{instruction}")
    };
    match m {
        Value::Object(_) => {
            let m = repaired
                .get_mut("conversationState")
                .and_then(|v| v.get_mut("currentMessage"))
                .and_then(|v| v.get_mut("userInputMessage"))
                .expect("the path was just read");
            if let Value::Object(o) = m {
                o.insert("content".into(), Value::String(new_content));
            }
            Ok(repaired)
        }
        // Arrays accept expandos that `JSON.stringify` drops — equivalent.
        Value::Array(_) => Ok(repaired),
        // Strict-mode primitive property assignment throws TypeError.
        _ => Err(format!(
            "Cannot create property 'content' on {} '{}'",
            js_type(m),
            js_to_string(m)
        )),
    }
}

fn js_type(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) | Value::Object(_) => "object",
    }
}

/// Plain-JSON entry point: `kind` is coerced with JS `String()`.
pub fn append_repair_instruction_value(
    body: Value,
    kind: &Value,
) -> Result<Value, String> {
    append_repair_instruction(body, RepairKind::from_name(&js_text(kind)))
}

/// `normalizeStopReason` (kiro.js:139) on an already-string reason.
pub fn normalize_stop_reason_str(reason: &str) -> StopReason {
    let trimmed = js_trim(reason);
    let mut snake = String::with_capacity(trimmed.len());
    let chars: Vec<char> = trimmed.chars().collect();
    let mut sep = false;
    for (i, c) in chars.iter().enumerate() {
        if c.is_whitespace() || *c == '-' || *c == '\u{feff}' {
            if !sep {
                snake.push('_');
                sep = true;
            }
            continue;
        }
        sep = false;
        if c.is_ascii_uppercase() && i > 0 && chars[i - 1].is_ascii_lowercase() {
            snake.push('_');
        }
        snake.extend(c.to_lowercase());
    }
    match snake.as_str() {
        "endturn" | "end_turn" | "stop" | "stop_sequence" => StopReason::EndTurn,
        "tooluse" | "tool_use" | "tool_calls" => StopReason::ToolUse,
        "maxtokens" | "max_tokens" | "max_output_tokens" | "length" => StopReason::MaxTokens,
        "" => StopReason::None,
        _ => StopReason::Other,
    }
}

/// Plain-JSON entry point: coerces with `String(value || "")` before
/// normalizing. An `Other` reason is returned verbatim as a string.
pub fn normalize_stop_reason_value(value: &Value) -> Result<Value, String> {
    let text = js_text(value);
    let reason = normalize_stop_reason_str(&text);
    Ok(match reason {
        StopReason::Other => Value::String(text),
        other => other.to_value(),
    })
}

/// `normalizeStopReason` returning the JS-shaped value for a string input.
pub fn normalize_stop_reason(value: &str) -> Value {
    normalize_stop_reason_str(value).to_value()
}

/// `stopDisposition` (kiro.js:153) over typed inputs.
pub fn stop_disposition(stop_reason: Option<&str>, has_tool_calls: bool) -> Disposition {
    let has_tool_calls = has_tool_calls || false;
    match stop_reason {
        Some("malformed_model_output" | "invalid_model_output") => {
            Disposition::RetryableProtocolFailure
        }
        Some("cancelled" | "pause_turn" | "model_context_window_exceeded") => {
            Disposition::TerminalIncomplete
        }
        Some(reason)
            if reason == "refusal"
                || REFUSAL_OR_GUARDRAIL.is_match(reason) =>
        {
            Disposition::TerminalRefusal
        }
        Some("max_tokens") => {
            if has_tool_calls {
                Disposition::TerminalIncomplete
            } else {
                Disposition::Length
            }
        }
        Some(reason) if reason != "end_turn" && reason != "tool_use" => Disposition::UnknownFailure,
        _ if has_tool_calls || stop_reason == Some("tool_use") => Disposition::ToolUse,
        _ => Disposition::Complete,
    }
}

static REFUSAL_OR_GUARDRAIL: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(r"(?:content[^\n\r\u{2028}\u{2029}]*filter|guardrail|safety|policy|blocked)")
});

/// Plain-JSON entry point for [`stop_disposition`]. JS `String()` coercion
/// on non-string stop reasons is applied; `[].includes` on string lists
/// is a strict string comparison, matching the original.
pub fn stop_disposition_value(stop_reason: &Value, has_tool_calls: &Value) -> Disposition {
    let raw = Option::<String>::from(match stop_reason {
        Value::String(s) => Some(s.clone()),
        _ => None,
    });
    let text = js_to_string(stop_reason);
    let reason = match raw {
        Some(ref s) => Some(s.as_str()),
        None if js_truthy(stop_reason) => Some(text.as_str()),
        None => None,
    };
    stop_disposition(reason, js_truthy(has_tool_calls))
}

/// Severity used by `mergeStopReason` (kiro.js:164).
pub fn disposition_severity(disposition: Disposition) -> u8 {
    match disposition {
        Disposition::TerminalRefusal => 6,
        Disposition::TerminalIncomplete => 5,
        Disposition::UnknownFailure => 4,
        Disposition::RetryableProtocolFailure => 3,
        Disposition::Length => 2,
        Disposition::ToolUse | Disposition::Complete => 1,
    }
}

/// `mergeStopReason` (kiro.js:164) on optional string reasons.
pub fn merge_stop_reason_str<'a>(current: Option<&'a str>, incoming: Option<&'a str>) -> Option<&'a str> {
    let (Some(current), Some(incoming)) = (current.filter(|s| !s.is_empty()), incoming.filter(|s| !s.is_empty())) else {
        return incoming.filter(|s| !s.is_empty()).or(current.filter(|s| !s.is_empty()));
    };
    let severity = |s: &str| disposition_severity(stop_disposition(Some(s), false));
    if severity(incoming) > severity(current) {
        Some(incoming)
    } else {
        Some(current)
    }
}

/// Plain-JSON entry point for [`merge_stop_reason_str`]: preserves the
/// original value by reference (clone) rather than coercing to a string.
pub fn merge_stop_reason_value(current: &Value, incoming: &Value) -> Value {
    let reason_text = |v: &Value| -> Option<String> {
        if !js_truthy(v) {
            None
        } else if let Value::String(s) = v {
            Some(s.clone())
        } else {
            Some(js_to_string(v))
        }
    };
    let current_reason = reason_text(current);
    let incoming_reason = reason_text(incoming);
    let keep_incoming = match (&current_reason, &incoming_reason) {
        (_, None) => false,
        (None, Some(_)) => true,
        (Some(c), Some(i)) => {
            let severity = |s: &str| disposition_severity(stop_disposition(Some(s), false));
            severity(i) > severity(c)
        }
    };
    if keep_incoming {
        incoming.clone()
    } else {
        current.clone()
    }
}

/// `isEllipsisOnly` (kiro.js:179).
pub fn is_ellipsis_only(value: &str) -> bool {
    let t = js_trim(value);
    t == "..." || t == "…"
}

/// Plain-JSON entry point for [`is_ellipsis_only`].
pub fn is_ellipsis_only_value(value: &Value) -> bool {
    is_ellipsis_only(&js_text(value))
}

/// `isShortFutureAction` (kiro.js:183). `text.length` is UTF-16 code units.
pub fn is_short_future_action(value: &str) -> bool {
    let text = value.replace('\u{2019}', "'");
    let text = js_trim(&text);
    if OBSERVED_TRAILING_FUTURE_ACTION.is_match(text) {
        return true;
    }
    if ENGLISH_FUTURE_ACTION.is_match(text) && ENGLISH_RESULT_CLAUSE.is_match(text) {
        return false;
    }
    if CHINESE_FUTURE_ACTION.is_match(text) && CHINESE_RESULT_CLAUSE.is_match(text) {
        return false;
    }
    let units = text.encode_utf16().count();
    units > 0
        && units <= SHORT_FINAL_MAX_UNITS
        && SHORT_FUTURE_ACTION.is_match(text)
        && !USER_WAIT.is_match(text)
        && !COMPLETED_FINAL.is_match(text)
        && !RESULT_EVIDENCE.is_match(text)
}

/// Plain-JSON entry point for [`is_short_future_action`].
pub fn is_short_future_action_value(value: &Value) -> bool {
    is_short_future_action(&js_text(value))
}

/// `encodeSSEError` (kiro.js:193) on plain JSON fields. Returns the
/// encoded SSE payload bytes (JS `TextEncoder.encode`) so callers own them.
/// `message`/`code`/`details` are `Value` because the JS original embeds
/// them verbatim in `JSON.stringify`.
pub fn encode_sse_error(
    code: &Value,
    message: &Value,
    details: &Value,
) -> Result<Vec<u8>, String> {
    let mut inner = Map::new();
    inner.insert("message".into(), message.clone());
    inner.insert("type".into(), json!("upstream_error"));
    inner.insert("code".into(), code.clone());
    if js_truthy(details) {
        inner.insert("details".into(), details.clone());
    }
    let mut outer = Map::new();
    outer.insert("error".into(), Value::Object(inner));
    let text = json_stringify(&Value::Object(outer))?;
    Ok(format!("data: {text}\n\ndata: [DONE]\n\n").into_bytes())
}

/// `serde_json` emits JS-compatible JSON for plain JSON values; the
/// `Result` mirrors the scaffold's `undefined`-returning stringify edge.
fn json_stringify(v: &Value) -> Result<String, String> {
    serde_json::to_string(v).map_err(|e| e.to_string())
}

/// Regions where Kiro service hostnames may be regionalized
/// (`KIRO_SERVICE_REGIONS`, kiro.js:18-22).
pub fn service_covers(service: &str, region: &str) -> bool {
    match service {
        "q" | "runtime" => region == "us-east-1" || region == "eu-central-1",
        "codewhisperer" => region == "us-east-1",
        _ => false,
    }
}

/// `orderKiroBaseUrls`: derived from `getOrderedBaseUrls` (kiro.js:293-326)
/// with `base_urls`/`region` passed explicitly.
///
/// Amazon URLs are regionalized only for covered service/region pairs,
/// `://q.` URLs are moved to the front when present, and non-Amazon URLs
/// stay in their original relative order at the end.
pub fn order_kiro_base_urls(base_urls: &[String], region: &str) -> Vec<String> {
    let requested_region = if region.is_empty() {
        "us-east-1"
    } else {
        js_trim(region)
    };

    let mut amazon = Vec::new();
    let mut others = Vec::new();
    for u in base_urls {
        if u.contains("amazonaws.com") {
            amazon.push(regionalize(u, requested_region));
        } else {
            others.push(u.clone());
        }
    }
    let q: Vec<String> = amazon
        .iter()
        .filter(|u| u.contains("://q."))
        .cloned()
        .collect();
    if q.is_empty() {
        amazon.extend(others);
        return amazon;
    }
    amazon.retain(|u| !u.contains("://q."));
    [q, amazon, others].concat()
}

fn regionalize(u: &str, region: &str) -> String {
    let service = SERVICE_REGION_RE
        .captures(u)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str())
        .unwrap_or("");
    if service.is_empty() || !service_covers(service, region) {
        return u.to_string();
    }
    // `$1` is the replace match's own capture, which may differ from
    // `service` (the match requiring `//`).
    HOST_RE
        .replace(u, |caps: &regex::Captures| {
            format!("{}.{}.amazonaws.com", &caps[1], region)
        })
        .to_string()
}

/// Plain-JSON entry point for [`order_kiro_base_urls`]. Returns the recorded
/// V8 messages for non-array/non-string inputs.
pub fn order_kiro_base_urls_value(base_urls: &Value, region: &Value) -> Result<Value, String> {
    let requested_region = if !js_truthy(region) {
        "us-east-1".to_string()
    } else if is_string(region) {
        js_trim(region.as_str().unwrap_or("")).to_string()
    } else {
        return Err("(region || \"us-east-1\").trim is not a function".into());
    };

    let items = match base_urls {
        Value::Null => return Err("Cannot read properties of null (reading 'filter')".into()),
        Value::Array(items) => items,
        _ => return Err("baseUrls.filter is not a function".into()),
    };
    for u in items {
        match u {
            Value::Null => {
                return Err("Cannot read properties of null (reading 'includes')".into());
            }
            Value::String(_) => {}
            _ => return Err("u.includes is not a function".into()),
        }
    }
    let urls: Vec<String> = items
        .iter()
        .map(|u| u.as_str().unwrap_or("").to_string())
        .collect();
    Ok(Value::Array(
        order_kiro_base_urls(&urls, &requested_region)
            .into_iter()
            .map(Value::String)
            .collect(),
    ))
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
