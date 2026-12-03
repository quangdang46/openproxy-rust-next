//! JS bindings for `src/lib/`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;
pub mod utf16;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

#[allow(dead_code)]
async fn run_async<T>(f: impl std::future::Future<Output = Result<T, String>>) -> napi::Result<T> {
    use futures::FutureExt as _;
    match std::panic::AssertUnwindSafe(f).catch_unwind().await {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `isValidComboPresetName`.
#[napi(js_name = "isValidComboPresetName")]
pub fn is_valid_combo_preset_name(name: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_valid_combo_preset_name(name)?;
        Ok(out)
    })
}

/// `buildCursorPresetItems`.
#[napi(js_name = "buildCursorPresetItems")]
pub fn build_cursor_preset_items(opts: String) -> napi::Result<String> {
    run(move || {
        let opts = crate::js::from_json(&opts)?;
        let out = port::build_cursor_preset_items(opts)?;
        crate::js::to_json(&out)
    })
}

/// `buildClaudePresetItems`.
#[napi(js_name = "buildClaudePresetItems")]
pub fn build_claude_preset_items() -> napi::Result<String> {
    run(move || {
        let out = port::build_claude_preset_items()?;
        crate::js::to_json(&out)
    })
}

/// `getConsoleLogs`.
#[napi(js_name = "getConsoleLogs")]
pub fn get_console_logs() -> napi::Result<String> {
    run(move || {
        let out = port::get_console_logs()?;
        crate::js::to_json(&out)
    })
}

/// `getConsoleEmitter`.
#[napi(js_name = "getConsoleEmitter")]
pub fn get_console_emitter() -> napi::Result<String> {
    run(move || {
        let out = port::get_console_emitter()?;
        crate::js::to_json(&out)
    })
}

/// `parseGrokBuildConfig`.
#[napi(js_name = "parseGrokBuildConfig")]
pub fn parse_grok_build_config(toml: String) -> napi::Result<String> {
    run(move || {
        let toml = crate::js::from_json(&toml)?;
        let out = port::parse_grok_build_config(toml)?;
        crate::js::to_json(&out)
    })
}

/// `applyGrokBuildConfig`.
#[napi(js_name = "applyGrokBuildConfig")]
pub fn apply_grok_build_config(toml: String, arg1: String) -> napi::Result<String> {
    run(move || {
        let toml = crate::js::from_json(&toml)?;
        let arg1 = crate::js::from_json(&arg1)?;
        let out = port::apply_grok_build_config(toml, arg1)?;
        crate::js::to_json(&out)
    })
}

/// `resetGrokBuildConfig`.
#[napi(js_name = "resetGrokBuildConfig")]
pub fn reset_grok_build_config(toml: String) -> napi::Result<String> {
    run(move || {
        let toml = crate::js::from_json(&toml)?;
        let out = port::reset_grok_build_config(toml)?;
        crate::js::to_json(&out)
    })
}

/// `getGrokSubagentSlot`.
#[napi(js_name = "getGrokSubagentSlot")]
pub fn get_grok_subagent_slot(r#type: String) -> napi::Result<String> {
    run(move || {
        let r#type = crate::js::from_json(&r#type)?;
        let out = port::get_grok_subagent_slot(r#type)?;
        crate::js::to_json(&out)
    })
}

/// `resolveMimoRegionBase`.
#[napi(js_name = "resolveMimoRegionBase")]
pub fn resolve_mimo_region_base(region: String) -> napi::Result<String> {
    run(move || {
        let region = crate::js::from_json(&region)?;
        let out = port::resolve_mimo_region_base(region)?;
        crate::js::to_json(&out)
    })
}

/// `originOf`.
#[napi(js_name = "originOf")]
pub fn origin_of(request: String) -> napi::Result<String> {
    run(move || {
        let request = crate::js::from_json(&request)?;
        let out = port::origin_of(request)?;
        crate::js::to_json(&out)
    })
}

/// `beginSession`.
#[napi(js_name = "beginSession")]
pub fn begin_session(region: String) -> napi::Result<String> {
    run(move || {
        let region = crate::js::from_json(&region)?;
        let out = port::begin_session(region)?;
        crate::js::to_json(&out)
    })
}

/// `encodeSessionCookie`.
#[napi(js_name = "encodeSessionCookie")]
pub fn encode_session_cookie(sess: String) -> napi::Result<String> {
    run(move || {
        let sess = crate::js::from_json(&sess)?;
        let out = port::encode_session_cookie(sess)?;
        crate::js::to_json(&out)
    })
}

/// `decodeSessionCookie`.
#[napi(js_name = "decodeSessionCookie")]
pub fn decode_session_cookie(value: String) -> napi::Result<String> {
    run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::decode_session_cookie(value)?;
        crate::js::to_json(&out)
    })
}

/// `sessionFromRequest`.
#[napi(js_name = "sessionFromRequest")]
pub fn session_from_request(request: String) -> napi::Result<String> {
    run(move || {
        let request = crate::js::from_json(&request)?;
        let out = port::session_from_request(request)?;
        crate::js::to_json(&out)
    })
}

/// `attachSessionCookie`.
#[napi(js_name = "attachSessionCookie")]
pub fn attach_session_cookie(response: String, sess: String) -> napi::Result<String> {
    run(move || {
        let response = crate::js::from_json(&response)?;
        let sess = crate::js::from_json(&sess)?;
        let out = port::attach_session_cookie(response, sess)?;
        crate::js::to_json(&out)
    })
}

/// `clearedSessionCookie`.
#[napi(js_name = "clearedSessionCookie")]
pub fn cleared_session_cookie() -> napi::Result<String> {
    run(move || {
        let out = port::cleared_session_cookie()?;
        crate::js::to_json(&out)
    })
}

/// `readSessionIdentity`.
#[napi(js_name = "readSessionIdentity")]
pub fn read_session_identity(sess: String) -> napi::Result<String> {
    run(move || {
        let sess = crate::js::from_json(&sess)?;
        let out = port::read_session_identity(sess)?;
        crate::js::to_json(&out)
    })
}

/// `ensureServiceSession`.
#[napi(js_name = "ensureServiceSession")]
pub async fn ensure_service_session(sess: String) -> napi::Result<String> {
    run_async(async move {
        let sess = crate::js::from_json(&sess)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::ensure_service_session(sess, &mut stdout).await {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (crate::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        crate::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
    .await
}

/// `rewriteMimoBases`.
#[napi(js_name = "rewriteMimoBases")]
pub fn rewrite_mimo_bases(
    text: String,
    direction: String,
    origin: String,
    upstream_base: String,
) -> napi::Result<String> {
    run(move || {
        let text = crate::js::from_json(&text)?;
        let direction = crate::js::from_json(&direction)?;
        let origin = crate::js::from_json(&origin)?;
        let upstream_base = crate::js::from_json(&upstream_base)?;
        let out = port::rewrite_mimo_bases(text, direction, origin, upstream_base)?;
        crate::js::to_json(&out)
    })
}

/// `deRewriteUrl`.
#[napi(js_name = "deRewriteUrl")]
pub fn de_rewrite_url(
    raw_url: String,
    origin: String,
    upstream_base: String,
) -> napi::Result<String> {
    run(move || {
        let raw_url = crate::js::from_json(&raw_url)?;
        let origin = crate::js::from_json(&origin)?;
        let upstream_base = crate::js::from_json(&upstream_base)?;
        let out = port::de_rewrite_url(raw_url, origin, upstream_base)?;
        crate::js::to_json(&out)
    })
}

/// `isAccountProxyPath`.
#[napi(js_name = "isAccountProxyPath")]
pub fn is_account_proxy_path(pathname: String) -> napi::Result<String> {
    run(move || {
        let pathname = crate::js::from_json(&pathname)?;
        let out = port::is_account_proxy_path(pathname)?;
        crate::js::to_json(&out)
    })
}

/// `isMimoTakeoverPath`.
#[napi(js_name = "isMimoTakeoverPath")]
pub fn is_mimo_takeover_path(pathname: String) -> napi::Result<String> {
    run(move || {
        let pathname = crate::js::from_json(&pathname)?;
        let out = port::is_mimo_takeover_path(pathname)?;
        crate::js::to_json(&out)
    })
}

/// `takeoverUpstreamPath`.
#[napi(js_name = "takeoverUpstreamPath")]
pub fn takeover_upstream_path(pathname: String) -> napi::Result<String> {
    run(move || {
        let pathname = crate::js::from_json(&pathname)?;
        let out = port::takeover_upstream_path(pathname)?;
        crate::js::to_json(&out)
    })
}

/// `loginUpstreamFetch`.
#[napi(js_name = "loginUpstreamFetch")]
pub fn login_upstream_fetch(url: String, init: String, sess: String) -> napi::Result<String> {
    run(move || {
        let url = crate::js::from_json(&url)?;
        let init = crate::js::from_json(&init)?;
        let sess = crate::js::from_json(&sess)?;
        let out = port::login_upstream_fetch(url, init, sess)?;
        crate::js::to_json(&out)
    })
}

/// `proxyAccountRequest`.
#[napi(js_name = "proxyAccountRequest")]
pub async fn proxy_account_request(
    sess: String,
    req: String,
    origin: String,
) -> napi::Result<String> {
    run_async(async move {
        let sess = crate::js::from_json(&sess)?;
        let req = crate::js::from_json(&req)?;
        let origin = crate::js::from_json(&origin)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::proxy_account_request(sess, req, origin, &mut stdout).await {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (crate::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        crate::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
    .await
}

/// `runTakeover`.
#[napi(js_name = "runTakeover")]
pub async fn run_takeover(
    sess: String,
    upstream_url: String,
    origin: String,
) -> napi::Result<String> {
    run_async(async move {
        let mut sess = crate::js::from_json(&sess)?;
        let upstream_url = crate::js::from_json(&upstream_url)?;
        let origin = crate::js::from_json(&origin)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::run_takeover(&mut sess, upstream_url, origin, &mut stdout).await {
                Ok(out) => (serde_json::to_value(&out).map_err(|e| e.to_string())?, None),
                Err(e) => (crate::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        after.insert(
            "0".to_string(),
            serde_json::to_value(&sess).map_err(|e| e.to_string())?,
        );
        crate::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
    .await
}

/// `syncToJson`.
#[napi(js_name = "syncToJson")]
pub async fn sync_to_json() -> napi::Result<String> {
    run_async(async move {
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::sync_to_json(&mut stdout).await {
                Ok(_) => (crate::js::undefined(), None),
                Err(e) => (crate::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        crate::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
    .await
}

/// `writeAliasForTool`.
#[napi(js_name = "writeAliasForTool")]
pub fn write_alias_for_tool(tool: String, mappings: String) -> napi::Result<String> {
    run(move || {
        let tool = crate::js::from_json(&tool)?;
        let mappings = crate::js::from_json(&mappings)?;
        let mut stdout = String::new();
        let (ret, error): (serde_json::Value, Option<String>) =
            match port::write_alias_for_tool(tool, mappings, &mut stdout) {
                Ok(_) => (crate::js::undefined(), None),
                Err(e) => (crate::js::undefined(), Some(e)),
            };
        let mut after = serde_json::Map::new();
        crate::js::to_json(
            &serde_json::json!({ "ret": ret, "after": after, "error": error, "stdout": stdout }),
        )
    })
}

/// `usesAwsCredentialForm`.
#[napi(js_name = "usesAwsCredentialForm")]
pub fn uses_aws_credential_form(provider: String) -> napi::Result<String> {
    run(move || {
        let provider = crate::js::from_json(&provider)?;
        let out = port::uses_aws_credential_form(provider)?;
        crate::js::to_json(&out)
    })
}

/// `toProviderConnectionResponse`.
#[napi(js_name = "toProviderConnectionResponse")]
pub fn to_provider_connection_response(connection: String) -> napi::Result<String> {
    run(move || {
        let connection = crate::js::from_json(&connection)?;
        let out = port::to_provider_connection_response(connection)?;
        crate::js::to_json(&out)
    })
}

/// `isXaiModel`.
#[napi(js_name = "isXaiModel")]
pub fn is_xai_model(model_id: String) -> napi::Result<bool> {
    run(move || {
        let out = port::is_xai_model(model_id)?;
        Ok(out)
    })
}

/// `normalizeProviderId`.
#[napi(js_name = "normalizeProviderId")]
pub fn normalize_provider_id(provider: String) -> napi::Result<String> {
    run(move || {
        let provider = crate::js::from_json(&provider)?;
        let out = port::normalize_provider_id(provider)?;
        crate::js::to_json(&out)
    })
}

/// `normalizeProviderSpecificData`.
#[napi(js_name = "normalizeProviderSpecificData")]
pub fn normalize_provider_specific_data(
    provider: String,
    body: String,
    provider_specific_data: String,
) -> napi::Result<String> {
    run(move || {
        let provider = crate::js::from_json(&provider)?;
        let body = crate::js::from_json(&body)?;
        let provider_specific_data = crate::js::from_json(&provider_specific_data)?;
        let out = port::normalize_provider_specific_data(provider, body, provider_specific_data)?;
        crate::js::to_json(&out)
    })
}

/// `listTtsVoices`.
#[napi(js_name = "listTtsVoices")]
pub async fn list_tts_voices(
    provider: String,
    lang_filter: String,
    api_key: String,
) -> napi::Result<String> {
    run_async(async move {
        let provider = crate::js::from_json(&provider)?;
        let lang_filter = crate::js::from_json(&lang_filter)?;
        let api_key = crate::js::from_json(&api_key)?;
        let out = port::list_tts_voices(provider, lang_filter, api_key).await?;
        crate::js::to_json(&out)
    })
    .await
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

/// `isValidComboPresetName` over the binary wire.
#[napi(js_name = "isValidComboPresetNameWire")]
pub fn is_valid_combo_preset_name_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let name: String = r.string16()?;
        let out = &port::is_valid_combo_preset_name(name)?;
        w.bool(*out);
        Ok(())
    })
}

static S_BUILD_CURSOR_PRESET_ITEMS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("name", wire::Schema::Str16),
    ("models", wire::Schema::List(&wire::Schema::Str16)),
]));

/// `buildCursorPresetItems` over the binary wire.
#[napi(js_name = "buildCursorPresetItemsWire")]
pub fn build_cursor_preset_items_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let opts: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::build_cursor_preset_items(opts)?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUILD_CURSOR_PRESET_ITEMS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_BUILD_CLAUDE_PRESET_ITEMS_OUT: wire::Schema = wire::Schema::List(&wire::Schema::Obj(&[
    ("name", wire::Schema::Str16),
    ("models", wire::Schema::List(&wire::Schema::Str16)),
]));

/// `buildClaudePresetItems` over the binary wire.
#[napi(js_name = "buildClaudePresetItemsWire")]
pub fn build_claude_preset_items_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::build_claude_preset_items()?;
        w.tag(1);
        w.count(out.len());
        for x0 in out.iter() {
            wire::write_value(w, x0, S_BUILD_CLAUDE_PRESET_ITEMS_OUT.inner())?;
        }
        Ok(())
    })
}

static S_GET_CONSOLE_LOGS_OUT: wire::Schema = wire::Schema::Dyn;

/// `getConsoleLogs` over the binary wire.
#[napi(js_name = "getConsoleLogsWire")]
pub fn get_console_logs_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::get_console_logs()?;
        wire::write_value(w, out, &S_GET_CONSOLE_LOGS_OUT)?;
        Ok(())
    })
}

static S_GET_CONSOLE_EMITTER_OUT: wire::Schema = wire::Schema::Dyn;

/// `getConsoleEmitter` over the binary wire.
#[napi(js_name = "getConsoleEmitterWire")]
pub fn get_console_emitter_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::get_console_emitter()?;
        wire::write_value(w, out, &S_GET_CONSOLE_EMITTER_OUT)?;
        Ok(())
    })
}

static S_PARSE_GROK_BUILD_CONFIG_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_GROK_BUILD_CONFIG_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseGrokBuildConfig` over the binary wire.
#[napi(js_name = "parseGrokBuildConfigWire")]
pub fn parse_grok_build_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let toml: serde_json::Value = wire::read_value(r, &S_PARSE_GROK_BUILD_CONFIG_0)?;
        let out = &port::parse_grok_build_config(toml)?;
        wire::write_value(w, out, &S_PARSE_GROK_BUILD_CONFIG_OUT)?;
        Ok(())
    })
}

static S_APPLY_GROK_BUILD_CONFIG_0: wire::Schema = wire::Schema::Dyn;
static S_APPLY_GROK_BUILD_CONFIG_1: wire::Schema = wire::Schema::Dyn;
static S_APPLY_GROK_BUILD_CONFIG_OUT: wire::Schema = wire::Schema::Dyn;

/// `applyGrokBuildConfig` over the binary wire.
#[napi(js_name = "applyGrokBuildConfigWire")]
pub fn apply_grok_build_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let toml: serde_json::Value = wire::read_value(r, &S_APPLY_GROK_BUILD_CONFIG_0)?;
        let arg1: serde_json::Value = wire::read_value(r, &S_APPLY_GROK_BUILD_CONFIG_1)?;
        let out = &port::apply_grok_build_config(toml, arg1)?;
        wire::write_value(w, out, &S_APPLY_GROK_BUILD_CONFIG_OUT)?;
        Ok(())
    })
}

static S_RESET_GROK_BUILD_CONFIG_0: wire::Schema = wire::Schema::Dyn;
static S_RESET_GROK_BUILD_CONFIG_OUT: wire::Schema = wire::Schema::Dyn;

/// `resetGrokBuildConfig` over the binary wire.
#[napi(js_name = "resetGrokBuildConfigWire")]
pub fn reset_grok_build_config_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let toml: serde_json::Value = wire::read_value(r, &S_RESET_GROK_BUILD_CONFIG_0)?;
        let out = &port::reset_grok_build_config(toml)?;
        wire::write_value(w, out, &S_RESET_GROK_BUILD_CONFIG_OUT)?;
        Ok(())
    })
}

static S_GET_GROK_SUBAGENT_SLOT_0: wire::Schema = wire::Schema::Dyn;
static S_GET_GROK_SUBAGENT_SLOT_OUT: wire::Schema = wire::Schema::Dyn;

/// `getGrokSubagentSlot` over the binary wire.
#[napi(js_name = "getGrokSubagentSlotWire")]
pub fn get_grok_subagent_slot_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let r#type: serde_json::Value = wire::read_value(r, &S_GET_GROK_SUBAGENT_SLOT_0)?;
        let out = &port::get_grok_subagent_slot(r#type)?;
        wire::write_value(w, out, &S_GET_GROK_SUBAGENT_SLOT_OUT)?;
        Ok(())
    })
}

static S_RESOLVE_MIMO_REGION_BASE_0: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_MIMO_REGION_BASE_OUT: wire::Schema = wire::Schema::Dyn;

/// `resolveMimoRegionBase` over the binary wire.
#[napi(js_name = "resolveMimoRegionBaseWire")]
pub fn resolve_mimo_region_base_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = wire::read_value(r, &S_RESOLVE_MIMO_REGION_BASE_0)?;
        let out = &port::resolve_mimo_region_base(region)?;
        wire::write_value(w, out, &S_RESOLVE_MIMO_REGION_BASE_OUT)?;
        Ok(())
    })
}

static S_ORIGIN_OF_0: wire::Schema = wire::Schema::Dyn;
static S_ORIGIN_OF_OUT: wire::Schema = wire::Schema::Dyn;

/// `originOf` over the binary wire.
#[napi(js_name = "originOfWire")]
pub fn origin_of_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let request: serde_json::Value = wire::read_value(r, &S_ORIGIN_OF_0)?;
        let out = &port::origin_of(request)?;
        wire::write_value(w, out, &S_ORIGIN_OF_OUT)?;
        Ok(())
    })
}

static S_BEGIN_SESSION_0: wire::Schema = wire::Schema::Dyn;
static S_BEGIN_SESSION_OUT: wire::Schema = wire::Schema::Dyn;

/// `beginSession` over the binary wire.
#[napi(js_name = "beginSessionWire")]
pub fn begin_session_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let region: serde_json::Value = wire::read_value(r, &S_BEGIN_SESSION_0)?;
        let out = &port::begin_session(region)?;
        wire::write_value(w, out, &S_BEGIN_SESSION_OUT)?;
        Ok(())
    })
}

static S_ENCODE_SESSION_COOKIE_0: wire::Schema = wire::Schema::Dyn;
static S_ENCODE_SESSION_COOKIE_OUT: wire::Schema = wire::Schema::Dyn;

/// `encodeSessionCookie` over the binary wire.
#[napi(js_name = "encodeSessionCookieWire")]
pub fn encode_session_cookie_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sess: serde_json::Value = wire::read_value(r, &S_ENCODE_SESSION_COOKIE_0)?;
        let out = &port::encode_session_cookie(sess)?;
        wire::write_value(w, out, &S_ENCODE_SESSION_COOKIE_OUT)?;
        Ok(())
    })
}

static S_DECODE_SESSION_COOKIE_0: wire::Schema = wire::Schema::Dyn;
static S_DECODE_SESSION_COOKIE_OUT: wire::Schema = wire::Schema::Dyn;

/// `decodeSessionCookie` over the binary wire.
#[napi(js_name = "decodeSessionCookieWire")]
pub fn decode_session_cookie_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_DECODE_SESSION_COOKIE_0)?;
        let out = &port::decode_session_cookie(value)?;
        wire::write_value(w, out, &S_DECODE_SESSION_COOKIE_OUT)?;
        Ok(())
    })
}

static S_SESSION_FROM_REQUEST_0: wire::Schema = wire::Schema::Dyn;
static S_SESSION_FROM_REQUEST_OUT: wire::Schema = wire::Schema::Dyn;

/// `sessionFromRequest` over the binary wire.
#[napi(js_name = "sessionFromRequestWire")]
pub fn session_from_request_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let request: serde_json::Value = wire::read_value(r, &S_SESSION_FROM_REQUEST_0)?;
        let out = &port::session_from_request(request)?;
        wire::write_value(w, out, &S_SESSION_FROM_REQUEST_OUT)?;
        Ok(())
    })
}

static S_ATTACH_SESSION_COOKIE_0: wire::Schema = wire::Schema::Dyn;
static S_ATTACH_SESSION_COOKIE_1: wire::Schema = wire::Schema::Dyn;
static S_ATTACH_SESSION_COOKIE_OUT: wire::Schema = wire::Schema::Dyn;

/// `attachSessionCookie` over the binary wire.
#[napi(js_name = "attachSessionCookieWire")]
pub fn attach_session_cookie_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let response: serde_json::Value = wire::read_value(r, &S_ATTACH_SESSION_COOKIE_0)?;
        let sess: serde_json::Value = wire::read_value(r, &S_ATTACH_SESSION_COOKIE_1)?;
        let out = &port::attach_session_cookie(response, sess)?;
        wire::write_value(w, out, &S_ATTACH_SESSION_COOKIE_OUT)?;
        Ok(())
    })
}

static S_CLEARED_SESSION_COOKIE_OUT: wire::Schema = wire::Schema::Dyn;

/// `clearedSessionCookie` over the binary wire.
#[napi(js_name = "clearedSessionCookieWire")]
pub fn cleared_session_cookie_wire() -> napi::Result<f64> {
    wire_io(|_r, w| {
        let out = &port::cleared_session_cookie()?;
        wire::write_value(w, out, &S_CLEARED_SESSION_COOKIE_OUT)?;
        Ok(())
    })
}

static S_READ_SESSION_IDENTITY_0: wire::Schema = wire::Schema::Dyn;
static S_READ_SESSION_IDENTITY_OUT: wire::Schema = wire::Schema::Dyn;

/// `readSessionIdentity` over the binary wire.
#[napi(js_name = "readSessionIdentityWire")]
pub fn read_session_identity_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let sess: serde_json::Value = wire::read_value(r, &S_READ_SESSION_IDENTITY_0)?;
        let out = &port::read_session_identity(sess)?;
        wire::write_value(w, out, &S_READ_SESSION_IDENTITY_OUT)?;
        Ok(())
    })
}

static S_REWRITE_MIMO_BASES_0: wire::Schema = wire::Schema::Dyn;
static S_REWRITE_MIMO_BASES_1: wire::Schema = wire::Schema::Dyn;
static S_REWRITE_MIMO_BASES_2: wire::Schema = wire::Schema::Dyn;
static S_REWRITE_MIMO_BASES_OUT: wire::Schema = wire::Schema::Dyn;

/// `rewriteMimoBases` over the binary wire.
#[napi(js_name = "rewriteMimoBasesWire")]
pub fn rewrite_mimo_bases_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: serde_json::Value = wire::read_value(r, &S_REWRITE_MIMO_BASES_0)?;
        let direction: serde_json::Value = wire::read_value(r, &S_REWRITE_MIMO_BASES_1)?;
        let origin: serde_json::Value = wire::read_value(r, &S_REWRITE_MIMO_BASES_2)?;
        let upstream_base: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::rewrite_mimo_bases(text, direction, origin, upstream_base)?;
        wire::write_value(w, out, &S_REWRITE_MIMO_BASES_OUT)?;
        Ok(())
    })
}

static S_DE_REWRITE_URL_0: wire::Schema = wire::Schema::Dyn;
static S_DE_REWRITE_URL_1: wire::Schema = wire::Schema::Dyn;
static S_DE_REWRITE_URL_OUT: wire::Schema = wire::Schema::Dyn;

/// `deRewriteUrl` over the binary wire.
#[napi(js_name = "deRewriteUrlWire")]
pub fn de_rewrite_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let raw_url: serde_json::Value = wire::read_value(r, &S_DE_REWRITE_URL_0)?;
        let origin: serde_json::Value = wire::read_value(r, &S_DE_REWRITE_URL_1)?;
        let upstream_base: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::de_rewrite_url(raw_url, origin, upstream_base)?;
        wire::write_value(w, out, &S_DE_REWRITE_URL_OUT)?;
        Ok(())
    })
}

static S_IS_ACCOUNT_PROXY_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_ACCOUNT_PROXY_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `isAccountProxyPath` over the binary wire.
#[napi(js_name = "isAccountProxyPathWire")]
pub fn is_account_proxy_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pathname: serde_json::Value = wire::read_value(r, &S_IS_ACCOUNT_PROXY_PATH_0)?;
        let out = &port::is_account_proxy_path(pathname)?;
        wire::write_value(w, out, &S_IS_ACCOUNT_PROXY_PATH_OUT)?;
        Ok(())
    })
}

static S_IS_MIMO_TAKEOVER_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_IS_MIMO_TAKEOVER_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `isMimoTakeoverPath` over the binary wire.
#[napi(js_name = "isMimoTakeoverPathWire")]
pub fn is_mimo_takeover_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pathname: serde_json::Value = wire::read_value(r, &S_IS_MIMO_TAKEOVER_PATH_0)?;
        let out = &port::is_mimo_takeover_path(pathname)?;
        wire::write_value(w, out, &S_IS_MIMO_TAKEOVER_PATH_OUT)?;
        Ok(())
    })
}

static S_TAKEOVER_UPSTREAM_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_TAKEOVER_UPSTREAM_PATH_OUT: wire::Schema = wire::Schema::Dyn;

/// `takeoverUpstreamPath` over the binary wire.
#[napi(js_name = "takeoverUpstreamPathWire")]
pub fn takeover_upstream_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let pathname: serde_json::Value = wire::read_value(r, &S_TAKEOVER_UPSTREAM_PATH_0)?;
        let out = &port::takeover_upstream_path(pathname)?;
        wire::write_value(w, out, &S_TAKEOVER_UPSTREAM_PATH_OUT)?;
        Ok(())
    })
}

static S_LOGIN_UPSTREAM_FETCH_0: wire::Schema = wire::Schema::Dyn;
static S_LOGIN_UPSTREAM_FETCH_1: wire::Schema = wire::Schema::Dyn;
static S_LOGIN_UPSTREAM_FETCH_OUT: wire::Schema = wire::Schema::Dyn;

/// `loginUpstreamFetch` over the binary wire.
#[napi(js_name = "loginUpstreamFetchWire")]
pub fn login_upstream_fetch_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let url: serde_json::Value = wire::read_value(r, &S_LOGIN_UPSTREAM_FETCH_0)?;
        let init: serde_json::Value = wire::read_value(r, &S_LOGIN_UPSTREAM_FETCH_1)?;
        let sess: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::login_upstream_fetch(url, init, sess)?;
        wire::write_value(w, out, &S_LOGIN_UPSTREAM_FETCH_OUT)?;
        Ok(())
    })
}

static S_USES_AWS_CREDENTIAL_FORM_0: wire::Schema = wire::Schema::Dyn;
static S_USES_AWS_CREDENTIAL_FORM_OUT: wire::Schema = wire::Schema::Dyn;

/// `usesAwsCredentialForm` over the binary wire.
#[napi(js_name = "usesAwsCredentialFormWire")]
pub fn uses_aws_credential_form_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: serde_json::Value = wire::read_value(r, &S_USES_AWS_CREDENTIAL_FORM_0)?;
        let out = &port::uses_aws_credential_form(provider)?;
        wire::write_value(w, out, &S_USES_AWS_CREDENTIAL_FORM_OUT)?;
        Ok(())
    })
}

static S_TO_PROVIDER_CONNECTION_RESPONSE_0: wire::Schema = wire::Schema::Dyn;
static S_TO_PROVIDER_CONNECTION_RESPONSE_OUT: wire::Schema = wire::Schema::Dyn;

/// `toProviderConnectionResponse` over the binary wire.
#[napi(js_name = "toProviderConnectionResponseWire")]
pub fn to_provider_connection_response_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let connection: serde_json::Value =
            wire::read_value(r, &S_TO_PROVIDER_CONNECTION_RESPONSE_0)?;
        let out = &port::to_provider_connection_response(connection)?;
        wire::write_value(w, out, &S_TO_PROVIDER_CONNECTION_RESPONSE_OUT)?;
        Ok(())
    })
}

/// `isXaiModel` over the binary wire.
#[napi(js_name = "isXaiModelWire")]
pub fn is_xai_model_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let model_id: String = r.string16()?;
        let out = &port::is_xai_model(model_id)?;
        w.bool(*out);
        Ok(())
    })
}

static S_NORMALIZE_PROVIDER_ID_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_PROVIDER_ID_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeProviderId` over the binary wire.
#[napi(js_name = "normalizeProviderIdWire")]
pub fn normalize_provider_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: serde_json::Value = wire::read_value(r, &S_NORMALIZE_PROVIDER_ID_0)?;
        let out = &port::normalize_provider_id(provider)?;
        wire::write_value(w, out, &S_NORMALIZE_PROVIDER_ID_OUT)?;
        Ok(())
    })
}

static S_NORMALIZE_PROVIDER_SPECIFIC_DATA_0: wire::Schema = wire::Schema::Dyn;
static S_NORMALIZE_PROVIDER_SPECIFIC_DATA_OUT: wire::Schema = wire::Schema::Dyn;

/// `normalizeProviderSpecificData` over the binary wire.
#[napi(js_name = "normalizeProviderSpecificDataWire")]
pub fn normalize_provider_specific_data_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let provider: serde_json::Value =
            wire::read_value(r, &S_NORMALIZE_PROVIDER_SPECIFIC_DATA_0)?;
        let body: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let provider_specific_data: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::normalize_provider_specific_data(provider, body, provider_specific_data)?;
        wire::write_value(w, out, &S_NORMALIZE_PROVIDER_SPECIFIC_DATA_OUT)?;
        Ok(())
    })
}
