const fs = require('fs');
const path = require('path');
const ROOT = __dirname;

const HDR = (title, unit) => `//! ${title} — real-Rust port of 9router \`${unit}\`.
//!
//! Migrated off the rust-anything JS-semantics scaffold onto the typed
//! v0.2.0 API pattern: \`src/{js,utf16,port}.rs\` are pure Rust
//! (\`serde_json\` domain) and graduated to the implementation — the
//! typed functions below delegate to \`port::\` directly.
//! \`src/wire.rs\` + \`src/napi.rs\` are the rust-anything N-API /
//! binary-wire transition glue, compiled only under the non-default
//! \`napi-compat\` feature so \`index.cjs\` keeps working during the
//! JS→Rust transition. They are slated for deletion — see the feature
//! comment in \`Cargo.toml\`.
//!
//! Boundary convention: request/response payloads are
//! \`&serde_json::Value\` because the JS originals accept arbitrary
//! parsed JSON and apply full JS coercion (\`?.\`, truthiness,
//! \`String()\`, \`Number()\`). Wire-marker objects
//! (\`{"$undefined":…}\`, \`{"$num":…}\`, \`{"$utf16":…}\`,
//! \`{"$bytes":…}\`, …) are honored by the port exactly like plain
//! JSON — recorded marker cases replay through the same boundary.
//!
//! Recorded-case verification: \`tests/recorded.rs\` replays the
//! rust-anything \`cases.jsonl\` corpus through the typed API;
//! \`tests/unit.rs\` covers the domain rules.
//!
//! ## Transition artifacts
//!
//! \`src/{js,utf16,port}.rs\` are pure Rust and ARE the implementation.
//! \`src/wire.rs\` + \`src/napi.rs\` are the rust-anything N-API /
//! binary-wire transition glue behind \`napi-compat\`.

use serde_json::Value;

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

`;

const STR_HELPER = `
/// Extract a JS string result. The port returns \`Value::String\` for
/// every recorded case; a wire marker (e.g. \`$utf16\` lone surrogates,
/// unrepresentable in \`String\`) or any other shape is surfaced as an
/// error rather than silently corrupted.
fn string_result(out: Value, f: &str) -> Result<String, String> {
    match out {
        Value::String(s) => Ok(s),
        other => Err(format!("{f}: unrepresentable result {other}")),
    }
}

/// Extract a JS boolean result (predicate-style ports always produce
/// \`Value::Bool\`).
fn bool_result(out: Value, f: &str) -> Result<bool, String> {
    match out {
        Value::Bool(b) => Ok(b),
        other => Err(format!("{f}: unrepresentable result {other}")),
    }
}
`;

const V = (n) => `&Value`;

const crates = {
  'executors-commandcode': {
    title: 'CommandCode executor error parsing',
    unit: 'open-sse/executors/commandcode.js',
    body: `
/// \`parseCommandCodeError(event)\` → normalized error object
/// (\`{statusCode, message, type}\`).
///
/// Port of \`parseCommandCodeError\`
/// (\`open-sse/executors/commandcode.js\`). \`Err\` carries the JS error
/// message.
pub fn parse_command_code_error(event: &Value) -> Result<Value, String> {
    port::parse_command_code_error(event.clone())
}
`,
  },
  'executors-gemini_web': {
    title: 'Gemini Web executor prompt builders',
    unit: 'open-sse/executors/gemini-web.js',
    helpers: STR_HELPER,
    body: `
/// \`buildGeminiPrompt(messages)\` → the assembled prompt string.
///
/// Port of \`buildGeminiPrompt\` (\`open-sse/executors/gemini-web.js\`).
pub fn build_gemini_prompt(messages: &Value) -> Result<String, String> {
    string_result(port::build_gemini_prompt(messages.clone())?, "build_gemini_prompt")
}

/// \`buildGeminiToolPrompt(effectiveMessages)\` → the tool prompt
/// string.
///
/// Port of \`buildGeminiToolPrompt\` (\`open-sse/executors/gemini-web.js\`).
pub fn build_gemini_tool_prompt(effective_messages: &Value) -> Result<String, String> {
    string_result(
        port::build_gemini_tool_prompt(effective_messages.clone())?,
        "build_gemini_tool_prompt",
    )
}
`,
  },
  'executors-perplexity_web': {
    title: 'Perplexity Web executor helpers',
    unit: 'open-sse/executors/perplexity-web.js',
    helpers: STR_HELPER,
    body: `
/// \`sessionKey(history)\` → the deterministic session key string.
///
/// Port of \`sessionKey\` (\`open-sse/executors/perplexity-web.js\`).
pub fn session_key(history: &Value) -> Result<String, String> {
    string_result(port::session_key(history.clone())?, "session_key")
}

/// \`parseOpenAIMessages(messages)\` → \`{systemMsg, history,
/// currentMsg}\`.
///
/// Port of \`parseOpenAIMessages\` (\`open-sse/executors/perplexity-web.js\`).
pub fn parse_open_ai_messages(messages: &Value) -> Result<Value, String> {
    port::parse_open_ai_messages(messages.clone())
}

/// \`formatToolsHint(tools)\` → the tools hint string.
///
/// Port of \`formatToolsHint\` (\`open-sse/executors/perplexity-web.js\`).
pub fn format_tools_hint(tools: &Value) -> Result<String, String> {
    string_result(port::format_tools_hint(tools.clone())?, "format_tools_hint")
}

/// \`buildQuery(parsed, followUpUuid, tools)\` → the assembled query
/// object.
///
/// Port of \`buildQuery\` (\`open-sse/executors/perplexity-web.js\`).
pub fn build_query(
    parsed: &Value,
    follow_up_uuid: &Value,
    tools: &Value,
) -> Result<Value, String> {
    port::build_query(parsed.clone(), follow_up_uuid.clone(), tools.clone())
}
`,
  },
  'executors-qoder': {
    title: 'Qoder executor helpers',
    unit: 'open-sse/executors/qoder.js',
    helpers: STR_HELPER,
    body: `
/// \`normalizeMessages(messages)\` → \`{messages, systemText}\`.
///
/// Port of \`normalizeMessages\` (\`open-sse/executors/qoder.js\`).
pub fn normalize_messages(messages: &Value) -> Result<Value, String> {
    port::normalize_messages(messages.clone())
}

/// \`normalizeContent(content)\` → normalized content string.
///
/// Port of \`normalizeContent\` (\`open-sse/executors/qoder.js\`).
pub fn normalize_content(content: &Value) -> Result<String, String> {
    string_result(port::normalize_content(content.clone())?, "normalize_content")
}

/// \`extractText(content)\` → extracted text string.
///
/// Port of \`extractText\` (\`open-sse/executors/qoder.js\`).
pub fn extract_text(content: &Value) -> Result<String, String> {
    string_result(port::extract_text(content.clone())?, "extract_text")
}

/// \`lastUserText(messages)\` → text of the last user message.
///
/// Port of \`lastUserText\` (\`open-sse/executors/qoder.js\`).
pub fn last_user_text(messages: &Value) -> Result<String, String> {
    string_result(port::last_user_text(messages.clone())?, "last_user_text")
}

/// \`stableHash(prefix, ...parts)\` → hex sha256 string.
///
/// The JS export is variadic (\`stableHash(prefix, ...parts)\`); the
/// port takes \`Option<Vec<Value>>\` where the wire encoding always
/// supplies the rest-args array. \`parts\` maps \`None\` to the empty
/// rest list.
///
/// Port of \`stableHash\` (\`open-sse/executors/qoder.js\`).
pub fn stable_hash(prefix: &Value, parts: Option<&[Value]>) -> Result<String, String> {
    string_result(
        port::stable_hash(prefix.clone(), parts.map(|p| p.to_vec()))?,
        "stable_hash",
    )
}

/// \`stableChatRecordId(model, messages, tools, maxTokens)\` → stable
/// record id string.
///
/// Port of \`stableChatRecordId\` (\`open-sse/executors/qoder.js\`).
pub fn stable_chat_record_id(
    model: &Value,
    messages: &Value,
    tools: &Value,
    max_tokens: &Value,
) -> Result<String, String> {
    string_result(
        port::stable_chat_record_id(
            model.clone(),
            messages.clone(),
            tools.clone(),
            max_tokens.clone(),
        )?,
        "stable_chat_record_id",
    )
}

/// \`truncate(s, n)\` → truncated string (or \`s\` itself when within
/// \`n\`).
///
/// Port of \`truncate\` (\`open-sse/executors/qoder.js\`). Returns the
/// raw \`Value\` because JS may echo back non-string \`s\`.
pub fn truncate(s: &Value, n: &Value) -> Result<Value, String> {
    port::truncate(s.clone(), n.clone())
}

/// \`isBillingBlock(inner)\` → whether the inner payload is a billing
/// block.
///
/// Port of \`isBillingBlock\` (\`open-sse/executors/qoder.js\`).
pub fn is_billing_block(inner: &Value) -> Result<bool, String> {
    bool_result(port::is_billing_block(inner.clone())?, "is_billing_block")
}
`,
  },
  'executors-windsurf': {
    title: 'Windsurf executor helpers',
    unit: 'open-sse/executors/windsurf.js',
    body: `
/// Decode a \`{"$bytes":[…]}\` marker (the recorder's \`Uint8Array\`
/// form) into raw bytes — inverse of the wire encoding the port emits
/// for \`grpcWebFrame\`'s \`Uint8Array\` return.
fn bytes_from_marker(out: Value, f: &str) -> Result<Vec<u8>, String> {
    let o = out.as_object().ok_or_else(|| {
        format!("{f}: expected {{\\"$bytes\\":…}} marker, got {out}")
    })?;
    if o.len() != 1 {
        return Err(format!("{f}: expected {{\\"$bytes\\":…}} marker, got {out}"));
    }
    let arr = o
        .get("$bytes")
        .and_then(Value::as_array)
        .ok_or_else(|| format!("{f}: malformed $bytes marker"))?;
    arr.iter()
        .map(|b| {
            b.as_u64()
                .and_then(|n| u8::try_from(n).ok())
                .ok_or_else(|| format!("{f}: $bytes element out of range"))
        })
        .collect()
}

/// \`resolveWsModelId(model)\` → the resolved model id (echoes the
/// input for unmapped models).
///
/// Port of \`resolveWsModelId\` (\`open-sse/executors/windsurf.js\`).
pub fn resolve_ws_model_id(model: &Value) -> Result<Value, String> {
    port::resolve_ws_model_id(model.clone())
}

/// \`grpcWebFrame(payload)\` → the gRPC-web frame bytes (the JS
/// original returns a \`Uint8Array\`; the typed API returns \`Vec<u8>\`).
///
/// Port of \`grpcWebFrame\` (\`open-sse/executors/windsurf.js\`).
pub fn grpc_web_frame(payload: &Value) -> Result<Vec<u8>, String> {
    bytes_from_marker(port::grpc_web_frame(payload.clone())?, "grpc_web_frame")
}

/// \`decodeCompletionChunk(buf)\` → \`{kind, …}\` decoded chunk.
///
/// Port of \`decodeCompletionChunk\` (\`open-sse/executors/windsurf.js\`).
/// \`buf\` accepts the same shapes the port does: a byte array or a
/// \`{"$bytes":[…]}\` marker.
pub fn decode_completion_chunk(buf: &Value) -> Result<Value, String> {
    port::decode_completion_chunk(buf.clone())
}
`,
  },
};

// ── translator crates: uniform Value→Value wrappers ────────────────────────
const t = (title, unit, fns) => ({
  title, unit,
  body: fns.map(([jsName, rustName, params]) => {
    const decl = params.length
      ? params.map((p) => `    ${p.snake}: &Value,`).join('\n')
      : '';
    const callArgs = params.map((p) => `${p.snake}.clone()`).join(', ');
    const sig = decl ? `pub fn ${rustName}(\n${decl}\n) -> Result<Value, String> {` : `pub fn ${rustName}() -> Result<Value, String> {`;
    return `/// Port of \`${jsName}\` (\`${unit}\`).
///
/// \`Err\` carries the JS error message.
${sig}
    port::${rustName}(${callArgs})
}
`;
  }).join('\n'),
});

const P = (snake) => ({ snake });

Object.assign(crates, {
  'openai-responses-request': t('OpenAI Responses → OpenAI request translators', 'open-sse/translator/request/openai-responses.js', [
    ['openaiResponsesToOpenAIRequest', 'openai_responses_to_open_ai_request', ['model','body','stream','credentials','entropy'].map(P)],
    ['openaiToOpenAIResponsesRequest', 'openai_to_open_ai_responses_request', ['model','body','stream','credentials','entropy'].map(P)],
  ]),
  'openai-responses-response': t('OpenAI ↔ OpenAI Responses response translators', 'open-sse/translator/response/openai-responses.js', [
    ['openaiToOpenAIResponsesResponse', 'openai_to_open_ai_responses_response', ['chunk','state'].map(P)],
    ['openaiResponsesToOpenAIResponse', 'openai_responses_to_open_ai_response', ['chunk','state','entropy'].map(P)],
  ]),
  'openai-to-antigravity': t('OpenAI → Antigravity response translator', 'open-sse/translator/response/openai-to-antigravity.js', [
    ['openaiToAntigravityResponse', 'openai_to_antigravity_response', ['chunk','state','entropy'].map(P)],
  ]),
  'openai-to-claude-request': t('OpenAI → Claude request translator', 'open-sse/translator/request/openai-to-claude.js', [
    ['openaiToClaudeRequest', 'openai_to_claude_request', ['model','body','stream','env'].map(P)],
    ['openaiToClaudeRequestForAntigravity', 'openai_to_claude_request_for_antigravity', ['model','body','stream','env'].map(P)],
  ]),
  'openai-to-claude-response': t('OpenAI → Claude response translator', 'open-sse/translator/response/openai-to-claude.js', [
    ['openaiToClaudeResponse', 'openai_to_claude_response', ['chunk','state','entropy'].map(P)],
  ]),
  'openai-to-commandcode': t('OpenAI → CommandCode request translator', 'open-sse/translator/request/openai-to-commandcode.js', [
    ['openaiToCommandCodeRequest', 'openai_to_command_code_request', ['model','body','stream','credentials','entropy'].map(P)],
  ]),
  'openai-to-cursor-request': t('OpenAI → Cursor request translator', 'open-sse/translator/request/openai-to-cursor.js', [
    ['openaiToCursorRequest', 'openai_to_cursor_request', ['model','body','stream','credentials'].map(P)],
  ]),
  'openai-to-gemini-request': t('OpenAI → Gemini request translators', 'open-sse/translator/request/openai-to-gemini.js', [
    ['openaiToGeminiRequest', 'openai_to_gemini_request', ['model','body','stream','credentials','entropy'].map(P)],
    ['openaiToGeminiCLIRequest', 'openai_to_gemini_cli_request', ['model','body','stream','credentials','entropy'].map(P)],
    ['openaiToAntigravityRequest', 'openai_to_antigravity_request', ['model','body','stream','credentials','entropy'].map(P)],
  ]),
  'openai-to-kiro-request': t('OpenAI → Kiro request translator', 'open-sse/translator/request/openai-to-kiro.js', [
    ['openaiToKiroRequest', 'openai_to_kiro_request', ['model','body','stream','credentials','entropy'].map(P)],
  ]),
  'openai-to-ollama': t('OpenAI → Ollama request translator', 'open-sse/translator/request/openai-to-ollama.js', [
    ['openaiToOllamaRequest', 'openai_to_ollama_request', ['model','body','stream'].map(P)],
  ]),
});

for (const [c, cfg] of Object.entries(crates)) {
  const out = HDR(cfg.title, cfg.unit) + (cfg.helpers || '') + '\n' + cfg.body;
  fs.writeFileSync(path.join(ROOT, c, 'src', 'lib.rs'), out);
  console.log('wrote', c);
}
