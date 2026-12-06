//! The Rust port of `open-sse/executors/kiro.js` (pure helpers).
//!
//! Ported (recorded oracle = `oracle.mjs`, a staged copy of the private
//! module-scope helpers — the executor file exports only `KiroExecutor`):
//!   `concatChunks`, `appendRepairInstruction`, `normalizeStopReason`,
//!   `stopDisposition`, `mergeStopReason`, `isEllipsisOnly`,
//!   `isShortFutureAction`, `encodeSSEError`, `orderKiroBaseUrls`
//!   (derived from `KiroExecutor.getOrderedBaseUrls`, kiro.js:293-326).
//!
//! js_only: `envPositiveInt` (process.env), `makeAbortError` (Error object),
//! `readWithTimeout`/`readResponsePrefix` (stream IO), `inspectSSEChunk`
//! (mutation-only — unverifiable via return-value diff), `KiroExecutor`
//! (EventStream/fetch orchestration).

#![forbid(unsafe_code)]

use js_bridge::js::{
    camel_to_snake_lower, cannot_create_content, disposition_of, is_primitive_marker, is_undef,
    js_is_string, js_iterate_named, js_stringify, js_to_string, js_trim, js_truthy, prop, prop_mut,
    string_or_empty, string_text, ta_byte_length, ta_from_value, ta_set,
    whitespace_hyphen_to_underscore,
};
use serde_json::{Map, Value, json};
use std::sync::LazyLock;

// ─── Regexes ────────────────────────────────────────────────────────────────
// JS `\b` is an ASCII-only word boundary; wrap each as `(?-u:\b)` so the Rust
// `regex` crate (Unicode `\b` by default) matches JS. JS `iu` flag pairs map
// to `(?i)`; the `u`-only patterns stay case-sensitive.

fn js_regex(pat: &str) -> regex::Regex {
    // INFALLIBLE: patterns are compile-time constants ported verbatim.
    regex::Regex::new(pat).expect("valid regex")
}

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
static CHINESE_RESULT_CLAUSE: LazyLock<regex::Regex> = LazyLock::new(|| {
    js_regex(r"(?:[。！？]\s*\S|(?:版本|狀態|回應|結果|部署|校驗碼)(?:是|為|等於|顯示))")
});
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

// ─── Ports ──────────────────────────────────────────────────────────────────

/// Port of `concatChunks` (`kiro.js:63`).
pub fn concat_chunks(
    chunks: serde_json::Value,
    total_bytes: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let items = js_iterate_named(&chunks, "chunks")?;
    let mut output = ta_from_value(&total_bytes)?;
    let mut offset: f64 = 0.0;
    for chunk in &items {
        ta_set(&mut output, chunk, offset)?;
        offset += ta_byte_length(chunk);
    }
    Ok(json!({ "$bytes": output }))
}

/// Port of `appendRepairInstruction` (`kiro.js:128`).
pub fn append_repair_instruction(
    body: serde_json::Value,
    kind: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // structuredClone(body || {}) — deep clone; primitives clone to themselves.
    let mut repaired = if js_truthy(&body) {
        body.clone()
    } else {
        json!({})
    };
    let instructions: [(&str, &str); 3] = [
        (
            "tool",
            "Retry the previous response because its Kiro tool_call wrapper was malformed. If you use the wrapper tool named tool_call, its input must contain a non-empty name and an arguments field.",
        ),
        (
            "ellipsis",
            "Retry the previous response because it ended with only an ellipsis. Return the complete final answer, not only ... or ….",
        ),
        (
            "short_final",
            "Retry the previous response because its final only announced a future action. Complete the check now and return the result or a concrete blocker.",
        ),
    ];
    let key = js_to_string(&kind);
    let instruction = instructions
        .iter()
        .find(|(k, _)| *k == key)
        .map(|(_, v)| *v)
        .unwrap_or("Retry the previous incomplete Kiro response.");
    // repaired?.conversationState?.currentMessage?.userInputMessage
    let msg = prop(&repaired, "conversationState")
        .and_then(|v| prop(v, "currentMessage"))
        .and_then(|v| prop(v, "userInputMessage"));
    let Some(m) = msg else {
        return Ok(repaired);
    };
    if !js_truthy(m) {
        return Ok(repaired);
    }
    let content = match prop(m, "content") {
        Some(c) if js_is_string(c) => string_text(c).unwrap_or_default(),
        _ => String::new(),
    };
    let new_content = if content.is_empty() {
        instruction.to_string()
    } else {
        format!("{}\n\n{}", content, instruction)
    };
    match m {
        // Plain object → `msg.content = …` stores the property. `$map`/`$set`/
        // `$bytes`/`$date` markers are JS objects too, but an expando never
        // survives JSON transport — inserting into the marker would corrupt
        // it, so leave those untouched.
        Value::Object(_) if !is_primitive_marker(m) => {
            let is_collection_marker = match m {
                Value::Object(o) if o.len() == 1 => {
                    o.contains_key("$map")
                        || o.contains_key("$set")
                        || o.contains_key("$bytes")
                        || o.contains_key("$buffer")
                        || o.contains_key("$date")
                }
                _ => false,
            };
            if is_collection_marker {
                return Ok(repaired);
            }
            if let Some(cs) = prop_mut(&mut repaired, "conversationState")
                && let Some(cm) = prop_mut(cs, "currentMessage")
                && let Some(uim) = prop_mut(cm, "userInputMessage")
                && let Value::Object(o) = uim
            {
                o.insert("content".to_string(), Value::String(new_content));
            }
            Ok(repaired)
        }
        // Arrays accept expandos that JSON.stringify drops — equivalent.
        Value::Array(_) => Ok(repaired),
        // Strict-mode primitive property assignment throws TypeError.
        _ => Err(cannot_create_content(m)),
    }
}

/// Port of `normalizeStopReason` (`kiro.js:139`).
pub fn normalize_stop_reason(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let raw = string_or_empty(&value);
    let reason = whitespace_hyphen_to_underscore(&camel_to_snake_lower(js_trim(&raw)));
    if ["endturn", "end_turn", "stop", "stop_sequence"].contains(&reason.as_str()) {
        return Ok(Value::String("end_turn".into()));
    }
    if ["tooluse", "tool_use", "tool_calls"].contains(&reason.as_str()) {
        return Ok(Value::String("tool_use".into()));
    }
    if ["maxtokens", "max_tokens", "max_output_tokens", "length"].contains(&reason.as_str()) {
        return Ok(Value::String("max_tokens".into()));
    }
    if reason.is_empty() {
        Ok(Value::Null)
    } else {
        Ok(Value::String(reason))
    }
}

/// Port of `stopDisposition` (`kiro.js:153`).
pub fn stop_disposition(
    stop_reason: serde_json::Value,
    has_tool_calls: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Ok(Value::String(
        disposition_of(&stop_reason, &has_tool_calls).to_string(),
    ))
}

/// Port of `mergeStopReason` (`kiro.js:164`).
pub fn merge_stop_reason(
    current: serde_json::Value,
    incoming: serde_json::Value,
) -> Result<serde_json::Value, String> {
    if !js_truthy(&incoming) {
        return Ok(current);
    }
    if !js_truthy(&current) {
        return Ok(incoming);
    }
    let severity = |reason: &Value| -> i32 {
        match disposition_of(reason, &Value::Bool(false)) {
            "terminal_refusal" => 6,
            "terminal_incomplete" => 5,
            "unknown_failure" => 4,
            "retryable_protocol_failure" => 3,
            "length" => 2,
            _ => 1,
        }
    };
    if severity(&incoming) > severity(&current) {
        Ok(incoming)
    } else {
        Ok(current)
    }
}

/// Port of `isEllipsisOnly` (`kiro.js:179`).
pub fn is_ellipsis_only(value: serde_json::Value) -> Result<serde_json::Value, String> {
    let raw = string_or_empty(&value);
    let t = js_trim(&raw);
    Ok(Value::Bool(t == "..." || t == "…"))
}

/// Port of `isShortFutureAction` (`kiro.js:183`).
pub fn is_short_future_action(value: serde_json::Value) -> Result<serde_json::Value, String> {
    // String(value || "").trim().replaceAll("’", "'")
    let raw = string_or_empty(&value);
    let text = js_trim(&raw).replace('\u{2019}', "'");
    if OBSERVED_TRAILING_FUTURE_ACTION.is_match(&text) {
        return Ok(Value::Bool(true));
    }
    if ENGLISH_FUTURE_ACTION.is_match(&text) && ENGLISH_RESULT_CLAUSE.is_match(&text) {
        return Ok(Value::Bool(false));
    }
    if CHINESE_FUTURE_ACTION.is_match(&text) && CHINESE_RESULT_CLAUSE.is_match(&text) {
        return Ok(Value::Bool(false));
    }
    // text.length is UTF-16 code units in JS; KIRO_SHORT_FINAL_MAX_CHARS = 800.
    let units = js_bridge::utf16::units(&text);
    let ok = !units.is_empty()
        && units.len() <= 800
        && SHORT_FUTURE_ACTION.is_match(&text)
        && !USER_WAIT.is_match(&text)
        && !COMPLETED_FINAL.is_match(&text)
        && !RESULT_EVIDENCE.is_match(&text);
    Ok(Value::Bool(ok))
}

/// Port of `encodeSSEError` (`kiro.js:193`).
pub fn encode_sse_error(
    code: serde_json::Value,
    message: serde_json::Value,
    details: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // { error: { message, type: "upstream_error", code, ...(details ? {details} : {}) } }
    let mut inner = Map::new();
    inner.insert("message".into(), message);
    inner.insert("type".into(), json!("upstream_error"));
    inner.insert("code".into(), code);
    if js_truthy(&details) {
        inner.insert("details".into(), details);
    }
    let mut outer = Map::new();
    outer.insert("error".into(), Value::Object(inner));
    let json_text = js_stringify(&Value::Object(outer))?.unwrap_or_else(|| "null".into());
    let sse = format!("data: {}\n\ndata: [DONE]\n\n", json_text);
    Ok(json!({ "$bytes": sse.into_bytes() }))
}

// ─── orderKiroBaseUrls support ──────────────────────────────────────────────

/// Regions per service host (kiro.js:18-22 `KIRO_SERVICE_REGIONS`).
fn service_covers(service: &str, region: &str) -> bool {
    match service {
        "q" | "runtime" => region == "us-east-1" || region == "eu-central-1",
        "codewhisperer" => region == "us-east-1",
        _ => false,
    }
}

/// Port of `orderKiroBaseUrls` (derived from `getOrderedBaseUrls`, kiro.js:293-326).
pub fn order_kiro_base_urls(
    base_urls: serde_json::Value,
    region: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // (region || "us-east-1").trim()
    let requested_region = if js_truthy(&region) {
        if !js_is_string(&region) {
            return Err("(region || \"us-east-1\").trim is not a function".into());
        }
        js_trim(&string_text(&region).unwrap_or_default()).to_string()
    } else {
        "us-east-1".to_string()
    };

    // baseUrls.filter(...) — null/undefined throw on property read; other
    // non-arrays lack .filter.
    if matches!(base_urls, Value::Null) {
        return Err("Cannot read properties of null (reading 'filter')".into());
    }
    if is_undef(&base_urls) {
        return Err("Cannot read properties of undefined (reading 'filter')".into());
    }
    let Value::Array(items) = &base_urls else {
        return Err("baseUrls.filter is not a function".into());
    };

    // u.includes("amazonaws.com") per element, in order (first failure throws).
    let mut amazon: Vec<String> = Vec::new();
    let mut others: Vec<String> = Vec::new();
    for u in items {
        if matches!(u, Value::Null) {
            return Err("Cannot read properties of null (reading 'includes')".into());
        }
        if is_undef(u) {
            return Err("Cannot read properties of undefined (reading 'includes')".into());
        }
        if !js_is_string(u) {
            return Err("u.includes is not a function".into());
        }
        let text = string_text(u).unwrap_or_default();
        if text.contains("amazonaws.com") {
            amazon.push(text);
        } else {
            others.push(text);
        }
    }

    // regionalize each amazonaws URL (kiro.js:311-317).
    let regionalize = |u: &str| -> String {
        if !u.contains("amazonaws.com") {
            return u.to_string();
        }
        let service = SERVICE_REGION_RE
            .captures(u)
            .and_then(|c| c.get(1))
            .map(|m| m.as_str())
            .unwrap_or("");
        if service.is_empty() || !service_covers(service, &requested_region) {
            return u.to_string();
        }
        // u.replace(pattern, `$1.${region}.amazonaws.com`) — $1 is the replace
        // match's own capture, which may differ from `service`.
        HOST_RE
            .replace(u, |caps: &regex::Captures| {
                format!("{}.{}.amazonaws.com", &caps[1], requested_region)
            })
            .to_string()
    };
    let amazon: Vec<String> = amazon.iter().map(|u| regionalize(u)).collect();

    let is_q = |u: &str| u.contains("://q.");
    let q: Vec<String> = amazon.iter().filter(|u| is_q(u)).cloned().collect();
    let remaining: Vec<String> = amazon.iter().filter(|u| !is_q(u)).cloned().collect();
    let out: Vec<String> = if !q.is_empty() {
        [q, remaining, others].concat()
    } else {
        [amazon, others].concat()
    };
    Ok(Value::Array(out.into_iter().map(Value::String).collect()))
}
