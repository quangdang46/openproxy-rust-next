//! The Rust port of `src/lib/oauth/utils/`.
//!
//! Only the deterministic, IO-free exports are ported (see `rust-anything.json`
//! `js_only` for the rest): `generateCodeChallenge` (SHA-256 → base64url) and
//! the `ui.js` chalk print helpers, which degrade to plain text when stdout is
//! not a TTY (chalk level 0 — verified against the recorded stdout).

#![forbid(unsafe_code)]

use serde_json::Value;
use sha2::Digest;

fn marker<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    let o = v.as_object()?;
    (o.len() == 1).then(|| o.get(key)).flatten()
}

fn js_typeof(v: &Value) -> &'static str {
    match v {
        Value::Null => "object",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "object",
        Value::Object(_) => {
            if js_bridge::js::string_units(v).is_some() {
                "string"
            } else if js_bridge::js::as_number(v).is_some() {
                "number"
            } else if marker(v, "$bigint").is_some() {
                "bigint"
            } else if js_bridge::js::is_undefined(v) {
                "undefined"
            } else {
                "object"
            }
        }
    }
}

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn is_nullish(v: &Value) -> bool {
    v.is_null() || is_undef(v)
}

/// `String(v)` / template `${v}` for the JSON-representable subset, as UTF-16
/// units so lone surrogates survive until the final (lossy) UTF-8 write —
/// `stdout` is a Rust `String` and cannot hold them anyway.
fn js_to_string_units(v: &Value) -> Option<Vec<u16>> {
    match js_typeof(v) {
        "undefined" => Some("undefined".encode_utf16().collect()),
        "object" => {
            if v.is_null() {
                Some("null".encode_utf16().collect())
            } else if let Some(units) = js_bridge::js::string_units(v) {
                Some(units)
            } else if marker(v, "$date").is_some() {
                Some("Invalid Date".encode_utf16().collect())
            } else if marker(v, "$map").is_some() {
                Some("[object Map]".encode_utf16().collect())
            } else if marker(v, "$set").is_some() {
                Some("[object Set]".encode_utf16().collect())
            } else if marker(v, "$bigint").is_some() {
                marker(v, "$bigint")
                    .and_then(|b| b.as_str())
                    .map(|s| s.encode_utf16().collect())
            } else if marker(v, "$bytes").is_some() || marker(v, "$buffer").is_some() {
                let bytes = marker(v, "$bytes")
                    .or_else(|| marker(v, "$buffer"))
                    .and_then(|b| b.as_array())
                    .cloned()
                    .unwrap_or_default();
                Some(
                    bytes
                        .iter()
                        .map(|b| {
                            js_bridge::js::as_number(b)
                                .map(|n| {
                                    if !n.is_finite() {
                                        0u8
                                    } else {
                                        n.trunc().rem_euclid(256.0) as u8
                                    }
                                })
                                .unwrap_or(0)
                                .to_string()
                        })
                        .collect::<Vec<_>>()
                        .join(",")
                        .encode_utf16()
                        .collect(),
                )
            } else {
                match v {
                    Value::Array(items) => {
                        // Array#toString = join(",") — null/undefined → "".
                        let mut out = String::new();
                        for (i, x) in items.iter().enumerate() {
                            if i > 0 {
                                out.push(',');
                            }
                            if !is_nullish(x) {
                                out.push_str(&js_to_string(x));
                            }
                        }
                        Some(out.encode_utf16().collect())
                    }
                    Value::Object(_) => Some("[object Object]".encode_utf16().collect()),
                    _ => None,
                }
            }
        }
        "number" => Some(
            js_bridge::js::number_to_string(js_bridge::js::as_number(v).unwrap_or(f64::NAN))
                .encode_utf16()
                .collect(),
        ),
        "boolean" => Some(
            if matches!(v, Value::Bool(true)) {
                "true"
            } else {
                "false"
            }
            .encode_utf16()
            .collect(),
        ),
        "string" => Some(js_bridge::js::string_units(v).unwrap_or_default()),
        "bigint" => marker(v, "$bigint")
            .and_then(|b| b.as_str())
            .map(|s| s.encode_utf16().collect()),
        _ => None,
    }
}

fn js_to_string(v: &Value) -> String {
    js_to_string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

/// Node's `ERR_INVALID_ARG_TYPE` "Received …" tail for `Hash.update(data)`
/// when `data` is not string/Buffer/TypedArray/DataView.
fn invalid_data_received(v: &Value) -> String {
    match js_typeof(v) {
        "undefined" => "Received undefined".to_string(),
        "object" => {
            if v.is_null() {
                "Received null".to_string()
            } else if matches!(v, Value::Array(_)) {
                "Received an instance of Array".to_string()
            } else {
                "Received an instance of Object".to_string()
            }
        }
        "boolean" => format!(
            "Received type boolean ({})",
            if matches!(v, Value::Bool(true)) {
                "true"
            } else {
                "false"
            }
        ),
        "number" => {
            let n = js_bridge::js::as_number(v).unwrap_or(f64::NAN);
            // util.inspect prints -0 as "-0" (String(-0) is "0").
            let s = if n == 0.0 && n.is_sign_negative() {
                "-0".to_string()
            } else {
                js_bridge::js::number_to_string(n)
            };
            format!("Received type number ({s})")
        }
        "bigint" => {
            let digits = marker(v, "$bigint").and_then(|b| b.as_str()).unwrap_or("");
            format!("Received type bigint ({digits}n)")
        }
        // INFALLIBLE: `update_bytes` accepts every string, so
        // `invalid_data_received` is only reached for non-strings.
        "string" => unreachable!("strings are valid `data`"),
        _ => "Received an instance of Object".to_string(),
    }
}

/// The raw bytes `crypto.createHash().update(data)` consumes: UTF-8 for
/// strings (Node replaces lone surrogates with U+FFFD, as `from_utf16_lossy`
/// does), the element bytes for Buffer/TypedArray/DataView markers.
fn update_bytes(v: &Value) -> Option<Vec<u8>> {
    match js_typeof(v) {
        "string" => Some(
            String::from_utf16_lossy(&js_bridge::js::string_units(v).unwrap_or_default()).into_bytes(),
        ),
        "object" => {
            if v.is_null() {
                return None;
            }
            marker(v, "$bytes")
                .or_else(|| marker(v, "$buffer"))
                .map(|bytes| {
                    bytes
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .map(|b| {
                                    js_bridge::js::as_number(b)
                                        .map(|n| {
                                            if !n.is_finite() {
                                                0u8
                                            } else {
                                                n.trunc().rem_euclid(256.0) as u8
                                            }
                                        })
                                        .unwrap_or(0)
                                })
                                .collect()
                        })
                        .unwrap_or_default()
                })
        }
        _ => None,
    }
}

/// RFC 4648 base64url without padding — Node's `digest("base64url")`.
fn base64url_encode(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[(n >> 18) as usize & 63] as char);
        out.push(T[(n >> 12) as usize & 63] as char);
        if chunk.len() > 1 {
            out.push(T[(n >> 6) as usize & 63] as char);
        }
        if chunk.len() > 2 {
            out.push(T[n as usize & 63] as char);
        }
    }
    out
}

// ---- ported exports ------------------------------------------------------------

/// Port of `generateCodeChallenge` (`src/lib/oauth/utils/pkce.js:15`).
pub fn generate_code_challenge(verifier: Value) -> Result<Value, String> {
    let bytes = update_bytes(&verifier).ok_or_else(|| {
        format!(
            "TypeError: The \"data\" argument must be of type string or an instance of Buffer, TypedArray, or DataView. {}",
            invalid_data_received(&verifier)
        )
    })?;
    let digest = sha2::Sha256::digest(&bytes);
    Ok(Value::String(base64url_encode(&digest)))
}

/// Port of `success` (`src/lib/oauth/utils/ui.js:8`).
///
/// `chalk.green` is the identity when stdout is not a TTY (chalk level 0),
/// which is how `record`/`diff` run it; `console.log` appends one `\n`.
pub fn success(message: Value, stdout: &mut String) -> Result<(), String> {
    stdout.push_str("\n\u{2713} ");
    stdout.push_str(&js_to_string(&message));
    stdout.push_str("\n\n");
    Ok(())
}

/// Port of `error` (`src/lib/oauth/utils/ui.js:12`).
pub fn error(message: Value, stdout: &mut String) -> Result<(), String> {
    stdout.push_str("\n\u{2717} ");
    stdout.push_str(&js_to_string(&message));
    stdout.push_str("\n\n");
    Ok(())
}

/// Port of `info` (`src/lib/oauth/utils/ui.js:16`).
pub fn info(message: Value, stdout: &mut String) -> Result<(), String> {
    stdout.push('\n');
    stdout.push_str(&js_to_string(&message));
    stdout.push_str("\n\n");
    Ok(())
}

/// Port of `warn` (`src/lib/oauth/utils/ui.js:20`).
pub fn warn(message: Value, stdout: &mut String) -> Result<(), String> {
    stdout.push_str("\n\u{26a0} ");
    stdout.push_str(&js_to_string(&message));
    stdout.push_str("\n\n");
    Ok(())
}

/// Port of `gray` (`src/lib/oauth/utils/ui.js:24`).
pub fn gray(message: Value, stdout: &mut String) -> Result<(), String> {
    stdout.push_str(&js_to_string(&message));
    stdout.push('\n');
    Ok(())
}

/// Port of `printSection` (`src/lib/oauth/utils/ui.js:32`) — same shape as
/// `info` (`chalk.blue` is also the identity without color).
pub fn print_section(title: Value, stdout: &mut String) -> Result<(), String> {
    stdout.push('\n');
    stdout.push_str(&js_to_string(&title));
    stdout.push_str("\n\n");
    Ok(())
}

/// Port of `printKeyValue` (`src/lib/oauth/utils/ui.js:36`).
///
/// `isSuccess` only selects between `chalk.green`/`chalk.gray`, both the
/// identity without color, so it does not affect the bytes written.
pub fn print_key_value(
    key: Value,
    value: Value,
    _is_success: Option<bool>,
    stdout: &mut String,
) -> Result<(), String> {
    stdout.push_str("  ");
    stdout.push_str(&js_to_string(&key));
    stdout.push_str(": ");
    stdout.push_str(&js_to_string(&value));
    stdout.push('\n');
    Ok(())
}

/// Port of `printList` (`src/lib/oauth/utils/ui.js:41`).
pub fn print_list(
    items: Value,
    is_success: Option<bool>,
    stdout: &mut String,
) -> Result<(), String> {
    if is_nullish(&items) {
        let name = if items.is_null() { "null" } else { "undefined" };
        return Err(format!(
            "TypeError: Cannot read properties of {name} (reading 'forEach')"
        ));
    }
    let Value::Array(list) = &items else {
        return Err("TypeError: items.forEach is not a function".to_string());
    };
    let symbol = if is_success.unwrap_or(false) {
        '\u{2713}'
    } else {
        '\u{2717}'
    };
    for item in list {
        stdout.push_str("  ");
        stdout.push(symbol);
        stdout.push(' ');
        stdout.push_str(&js_to_string(item));
        stdout.push('\n');
    }
    Ok(())
}

// ---- js_only stubs -------------------------------------------------------------

/// Port of `showBanner` (`src/lib/oauth/utils/banner.js:8`) — js_only: figlet /
/// gradient-string / chalk-animation are not installed deps; the module cannot
/// even be imported, so it cannot be recorded.
pub fn show_banner(_stdout: &mut String) -> Result<(), String> {
    Err("js_only: banner deps (figlet/gradient-string/chalk-animation) not installed".into())
}

/// Port of `showSimpleBanner` (`src/lib/oauth/utils/banner.js:22`) — js_only,
/// same reason as `showBanner`.
pub fn show_simple_banner(_stdout: &mut String) -> Result<(), String> {
    Err("js_only: banner deps (figlet/gradient-string/chalk-animation) not installed".into())
}

/// Port of `showSuccess` (`src/lib/oauth/utils/banner.js:34`) — js_only:
/// chalkAnimation + setTimeout animation.
pub async fn show_success(_message: Value) -> Result<Value, String> {
    Err("js_only: chalkAnimation + setTimeout".into())
}

/// Port of `showLoading` (`src/lib/oauth/utils/banner.js:47`) — js_only:
/// setInterval spinner returning a `{stop}` handle.
pub fn show_loading(_text: Value, _stdout: &mut String) -> Result<Value, String> {
    Err("js_only: setInterval spinner + returned handle".into())
}

/// Port of `detectIdeInstalled` (`src/lib/oauth/utils/ideDetect.js:47`) —
/// js_only: fs.access + child_process which/where.
pub async fn detect_ide_installed(_provider_id: Value) -> Result<Value, String> {
    Err("js_only: fs + child_process IDE detection".into())
}

/// Port of `generateCodeVerifier` (`src/lib/oauth/utils/pkce.js:8`) — js_only:
/// crypto.randomBytes, nondeterministic.
pub fn generate_code_verifier(_bytes: Option<f64>) -> Result<Value, String> {
    Err("js_only: crypto.randomBytes nondeterministic".into())
}

/// Port of `generatePKCE` (`src/lib/oauth/utils/pkce.js:29`) — js_only:
/// nondeterministic (randomBytes verifier + state).
pub fn generate_pkce(_bytes: Option<f64>) -> Result<Value, String> {
    Err("js_only: crypto.randomBytes nondeterministic".into())
}

/// Port of `waitForCallback` (`src/lib/oauth/utils/server.js:104`) — js_only:
/// setTimeout + promise carrying `__onCallback`.
pub async fn wait_for_callback(_timeout_ms: Option<f64>) -> Result<Value, String> {
    Err("js_only: setTimeout + callback promise".into())
}

/// Port of `registerCodexSession` (`src/lib/oauth/utils/server.js:142`) —
/// js_only: module-level Map + Date.now().
pub fn register_codex_session(_arg0: Value) -> Result<Value, String> {
    Err("js_only: module Map + Date.now()".into())
}

/// Port of `getCodexSessionStatus` (`src/lib/oauth/utils/server.js:156`) —
/// js_only: reads pendingExchanges Map (cross-call state).
pub fn get_codex_session_status(_state: Value) -> Result<Value, String> {
    Err("js_only: module Map state".into())
}

/// Port of `startCodexProxy` (`src/lib/oauth/utils/server.js:194`) — js_only:
/// http.createServer + dynamic imports.
pub fn start_codex_proxy(_app_port: Value) -> Result<Value, String> {
    Err("js_only: http server proxy".into())
}

/// Port of `registerXaiSession` (`src/lib/oauth/utils/server.js:310`) —
/// js_only: module-level Map + Date.now().
pub fn register_xai_session(_arg0: Value) -> Result<Value, String> {
    Err("js_only: module Map + Date.now()".into())
}

/// Port of `getXaiSessionStatus` (`src/lib/oauth/utils/server.js:321`) —
/// js_only: reads xaiPendingExchanges Map.
pub fn get_xai_session_status(_state: Value) -> Result<Value, String> {
    Err("js_only: module Map state".into())
}

/// Port of `startXaiProxy` (`src/lib/oauth/utils/server.js:338`) — js_only:
/// http.createServer + token exchange.
pub fn start_xai_proxy(_app_port: Value) -> Result<Value, String> {
    Err("js_only: http server proxy".into())
}

/// Port of `registerTraeSession` (`src/lib/oauth/utils/server.js:447`) —
/// js_only: module-level traeSession + Date.now().
pub fn register_trae_session(_arg0: Value) -> Result<Value, String> {
    Err("js_only: module state + Date.now()".into())
}

/// Port of `getTraeSessionStatus` (`src/lib/oauth/utils/server.js:452`) —
/// js_only: reads traeSession.
pub fn get_trae_session_status(_state: Value) -> Result<Value, String> {
    Err("js_only: module state".into())
}

/// Port of `registerWindsurfSession` (`src/lib/oauth/utils/server.js:551`) —
/// js_only: module-level windsurfSession + Date.now().
pub fn register_windsurf_session(_arg0: Value) -> Result<Value, String> {
    Err("js_only: module state + Date.now()".into())
}

/// Port of `getWindsurfSessionStatus` (`src/lib/oauth/utils/server.js:556`) —
/// js_only: reads windsurfSession.
pub fn get_windsurf_session_status(_state: Value) -> Result<Value, String> {
    Err("js_only: module state".into())
}

/// Port of `startWindsurfProxy` (`src/lib/oauth/utils/server.js:565`) —
/// js_only: http.createServer proxy.
pub fn start_windsurf_proxy() -> Result<Value, String> {
    Err("js_only: http server proxy".into())
}

/// Port of `registerZedSession` (`src/lib/oauth/utils/server.js:651`) —
/// js_only: module-level Map + Date.now().
pub fn register_zed_session(_arg0: Value) -> Result<Value, String> {
    Err("js_only: module Map + Date.now()".into())
}

/// Port of `getZedSessionStatus` (`src/lib/oauth/utils/server.js:662`) —
/// js_only: reads zedPendingExchanges Map.
pub fn get_zed_session_status(_state: Value) -> Result<Value, String> {
    Err("js_only: module Map state".into())
}

/// Port of `startZedProxy` (`src/lib/oauth/utils/server.js:671`) — js_only:
/// http.createServer + DB write.
pub fn start_zed_proxy(
    _preferred_port: Option<f64>,
    _stdout: &mut String,
) -> Result<Value, String> {
    Err("js_only: http server proxy".into())
}

/// Port of `stopZedProxy` (`src/lib/oauth/utils/server.js:785`) — js_only:
/// closes http server + clears timer.
pub fn stop_zed_proxy(_stdout: &mut String) -> Result<(), String> {
    Err("js_only: http server teardown".into())
}

/// Port of `registerXiaomiMimoSession` (`src/lib/oauth/utils/server.js:803`) —
/// js_only: module-level Map + Date.now().
pub fn register_xiaomi_mimo_session(_arg0: Value) -> Result<Value, String> {
    Err("js_only: module Map + Date.now()".into())
}

/// Port of `getXiaomiMimoSessionStatus` (`src/lib/oauth/utils/server.js:813`) —
/// js_only: reads xiaomiMimoPendingExchanges Map.
pub fn get_xiaomi_mimo_session_status(_state: Value) -> Result<Value, String> {
    Err("js_only: module Map state".into())
}

/// Port of `stopXiaomiMimoProxy` (`src/lib/oauth/utils/server.js:963`) —
/// js_only: closes http server + clears timer.
pub fn stop_xiaomi_mimo_proxy(_stdout: &mut String) -> Result<(), String> {
    Err("js_only: http server teardown".into())
}

/// Port of `spinner` (`src/lib/oauth/utils/ui.js:28`) — js_only: returns an
/// ora() spinner object (non-JSON handle).
pub fn spinner(_text: Value) -> Result<Value, String> {
    Err("js_only: ora() spinner object".into())
}

/// Port of `resolveZedCredentialsUrl` (`src/lib/oauth/utils/zedCredentials.js:17`)
/// — js_only: fs.access/readFile of Zed settings.json.
pub async fn resolve_zed_credentials_url() -> Result<Value, String> {
    Err("js_only: fs IO".into())
}

/// Port of `readZedSystemId` (`src/lib/oauth/utils/zedCredentials.js:70`) —
/// js_only: fs + better-sqlite3/sqlite3 CLI.
pub async fn read_zed_system_id() -> Result<Value, String> {
    Err("js_only: fs + sqlite IO".into())
}

/// Port of `readZedIdeCredentials` (`src/lib/oauth/utils/zedCredentials.js:115`)
/// — js_only: secret-tool / security / powershell keyring IO.
pub async fn read_zed_ide_credentials() -> Result<Value, String> {
    Err("js_only: OS keyring IO".into())
}
