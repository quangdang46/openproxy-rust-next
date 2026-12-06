//! Real Rust port of `open-sse/services/minimaxCodeLease.js`
//! (auth-lease client for the MiniMax Code desktop broker).
//!
//! Ported for real: `isLeaseConnection`, `resolveMcodeDataDir`,
//! `resolveLeaseEndpoint`, `encodeFrame`, and class `FrameDecoder`
//! (pure protocol logic; verified against the recorded corpus).
//!
//! Staying JS (`js_only`, `Err` stubs): `readCapability` (fs read),
//! `requestStatus`/`requestLease` (named-pipe/unix-socket IO),
//! `createTokenManager`/`getLeaseManager`/`getLeaseToken`/
//! `invalidateLeaseToken` (async single-flight cache over socket IO).

#![forbid(unsafe_code)]

use serde_json::{Map, Value};

const SOCKET_FILE: &str = "mcode-auth-lease-v1.sock";
const CAPABILITY_FILE: &str = "mcode-auth-lease-v1.cap";
const WINDOWS_PIPE_PREFIX: &str = "\\\\.\\pipe\\mcode-auth-lease-";
const MAX_FRAME_BYTES: usize = 64 * 1024;

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if o.len() == 1 {
                if o.contains_key("$undefined") {
                    return false;
                }
                if let Some(s) = o.get("$num").and_then(Value::as_str) {
                    return !matches!(s, "NaN" | "-0");
                }
            }
            true
        }
    }
}

fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(o) => o.get(key),
        _ => None,
    }
}

/// Node `path` arg type error description (corpus-pinned wording).
fn path_received(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => format!("type boolean ({b})"),
        Value::Number(n) => format!("type number ({})", n.as_f64().unwrap_or(f64::NAN)),
        Value::String(_) => "type string".to_string(),
        Value::Array(_) => "an instance of Array".to_string(),
        Value::Object(o) => {
            let _ = o;
            "an instance of Object".to_string()
        }
    }
}

fn path_arg_err(v: &Value) -> String {
    format!(
        "The \"path\" argument must be of type string. Received {}",
        path_received(v)
    )
}

fn is_abs_posix(p: &str) -> bool {
    p.starts_with('/')
}

fn is_abs_win32(p: &str) -> bool {
    let b = p.as_bytes();
    if b.is_empty() {
        return false;
    }
    if b[0] == b'\\' || b[0] == b'/' {
        return true;
    }
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/')
}

/// POSIX `path.normalize` subset: collapse `.`/`..`/duplicate `/`.
fn posix_normalize(p: &str) -> String {
    if p.is_empty() {
        return ".".to_string();
    }
    let abs = p.starts_with('/');
    let trailing = p.ends_with('/');
    let mut out: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => match out.last() {
                Some(&"..") => {
                    if !abs {
                        out.push("..");
                    }
                }
                Some(_) => {
                    out.pop();
                }
                None => {
                    if !abs {
                        out.push("..");
                    }
                }
            },
            x => out.push(x),
        }
    }
    let mut res = if abs {
        format!("/{}", out.join("/"))
    } else {
        out.join("/")
    };
    if res.is_empty() {
        res = ".".to_string();
    }
    if trailing && !res.ends_with('/') {
        res.push('/');
    }
    res
}

/// win32 `path.normalize` subset: `\` separators, drive prefix kept.
fn win32_normalize(p: &str) -> String {
    if p.is_empty() {
        return ".".to_string();
    }
    let trailing = p.ends_with('\\') || p.ends_with('/');
    let b = p.as_bytes();
    let (prefix, rest, abs) = if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        let drive_abs = b.len() >= 3 && (b[2] == b'\\' || b[2] == b'/');
        (
            p[..2].to_string(),
            &p[if drive_abs { 3 } else { 2 }..],
            drive_abs,
        )
    } else if b[0] == b'\\' || b[0] == b'/' {
        ("\\\\".to_string(), p.trim_start_matches(['\\', '/']), true)
    } else {
        (String::new(), p, false)
    };
    let mut out: Vec<&str> = Vec::new();
    for seg in rest.split(['\\', '/']) {
        match seg {
            "" | "." => {}
            ".." => match out.last() {
                Some(&"..") => {
                    if !abs {
                        out.push("..");
                    }
                }
                Some(_) => {
                    out.pop();
                }
                None => {
                    if !abs {
                        out.push("..");
                    }
                }
            },
            x => out.push(x),
        }
    }
    let mut res = prefix;
    if abs && !res.ends_with('\\') {
        res.push('\\');
    }
    res.push_str(&out.join("\\"));
    if trailing && !res.is_empty() && !res.ends_with('\\') {
        res.push('\\');
    }
    if res.is_empty() {
        ".".to_string()
    } else {
        res
    }
}

fn strip_trailing_seps(s: &str) -> &str {
    s.trim_end_matches(['\\', '/'])
}

/// `isLeaseConnection(credentials)` — `credentials?.authType === "mcode-lease"`.
pub fn is_lease_connection(credentials: Value) -> Result<Value, String> {
    Ok(Value::Bool(
        prop(&credentials, "authType") == Some(&Value::String("mcode-lease".to_string())),
    ))
}

/// `resolveMcodeDataDir(credentials)`: per-connection override → env →
/// default `~/.minimax`.
pub fn resolve_mcode_data_dir(credentials: Value) -> Result<Value, String> {
    let override_ = prop(&credentials, "providerSpecificData")
        .and_then(|psd| prop(psd, "mcodeDataDir"));
    if let Some(Value::String(s)) = override_ {
        let t = s.trim();
        if !t.is_empty() {
            return Ok(Value::String(resolve_path(t)));
        }
    }
    if let Ok(env) = std::env::var("MINIMAX_DESKTOP_DATA_DIR") {
        let t = env.trim();
        if !t.is_empty() {
            return Ok(Value::String(resolve_path(t)));
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    Ok(Value::String(format!("{home}/.minimax")))
}

/// `path.resolve(p)` subset: absolute paths normalize; relative ones
/// resolve against cwd.
fn resolve_path(p: &str) -> String {
    if is_abs_posix(p) || is_abs_win32(p) {
        if is_abs_win32(p) && !p.starts_with('/') {
            return win32_normalize(p);
        }
        return posix_normalize(p);
    }
    let cwd = std::env::current_dir()
        .map(|d| d.to_string_lossy().replace('\\', "/"))
        .unwrap_or_default();
    posix_normalize(&format!("{cwd}/{p}"))
}

/// `resolveLeaseEndpoint(dataDir, platform?)`.
pub fn resolve_lease_endpoint(
    data_dir: Value,
    platform: Option<Value>,
) -> Result<Value, String> {
    // JS default parameter: only `undefined` (absent / $undefined
    // marker) falls back to `process.platform`; any other value is
    // compared with === "win32" as-is.
    let is_undef_plat = match &platform {
        None => true,
        Some(v) => v.as_object().is_some_and(|o| o.len() == 1 && o.contains_key("$undefined")),
    };
    let plat = if is_undef_plat {
        if cfg!(windows) {
            "win32".to_string()
        } else if cfg!(target_os = "macos") {
            "darwin".to_string()
        } else {
            "linux".to_string()
        }
    } else {
        match &platform {
            Some(Value::String(s)) => s.clone(),
            _ => String::new(),
        }
    };
    let dir_str = match &data_dir {
        Value::String(s) => s.clone(),
        _ => return Err(path_arg_err(&data_dir)),
    };
    if plat == "win32" {
        if !is_abs_win32(&dir_str) {
            return Err("dataDir must be an absolute path on Windows.".to_string());
        }
        let canonical = strip_trailing_seps(&win32_normalize(&dir_str)).to_string();
        let digest = sha256_hex16(&canonical.to_lowercase());
        let mut m = Map::new();
        m.insert(
            "transport".to_string(),
            Value::String("pipe".to_string()),
        );
        m.insert(
            "endpoint".to_string(),
            Value::String(format!("{WINDOWS_PIPE_PREFIX}{digest}")),
        );
        m.insert(
            "capabilityFile".to_string(),
            Value::String(format!("{canonical}\\run\\{CAPABILITY_FILE}")),
        );
        return Ok(Value::Object(m));
    }
    if !is_abs_posix(&dir_str) {
        return Err("dataDir must be an absolute path.".to_string());
    }
    let canonical = strip_trailing_seps(&posix_normalize(&dir_str)).to_string();
    let mut m = Map::new();
    m.insert(
        "transport".to_string(),
        Value::String("unix".to_string()),
    );
    m.insert(
        "endpoint".to_string(),
        Value::String(format!("{canonical}/run/{SOCKET_FILE}")),
    );
    m.insert(
        "capabilityFile".to_string(),
        Value::String(format!("{canonical}/run/{CAPABILITY_FILE}")),
    );
    Ok(Value::Object(m))
}

fn sha256_hex16(s: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(s.as_bytes());
    let out = h.finalize();
    out.iter().take(8).map(|b| format!("{b:02x}")).collect()
}

/// `readCapability(dataDir)` — fs read; stays JS.
pub fn read_capability(data_dir: Value) -> Result<Value, String> {
    let _ = &data_dir;
    Err("js_only: readCapability — fs.readFileSync of the capability file; stays JS".to_string())
}

/// `encodeFrame(value)`: JSON + 4-byte BE length prefix, bounds-checked.
/// Returns the wire marker `{"$buffer": [...]}` like the scaffold.
pub fn encode_frame(value: Value) -> Result<Value, String> {
    let payload = serde_json::to_string(&value)
        .map_err(|e| format!("TypeError: {e}"))?
        .into_bytes();
    if payload.is_empty() || payload.len() > MAX_FRAME_BYTES {
        return Err("Frame payload out of bounds.".to_string());
    }
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    frame.extend_from_slice(&payload);
    Ok(serde_json::json!({
        "$buffer": frame.iter().map(|b| Value::from(*b)).collect::<Vec<_>>()
    }))
}

/// `requestStatus` — socket IO; stays JS.
pub async fn request_status(
    data_dir: Value,
    timeout_ms: Option<f64>,
) -> Result<Value, String> {
    let _ = (&data_dir, timeout_ms);
    Err("js_only: requestStatus — named-pipe/unix socket IO; stays JS".to_string())
}

/// `requestLease` — socket IO; stays JS.
pub async fn request_lease(
    data_dir: Value,
    min_validity_ms: Option<Value>,
    timeout_ms: Option<f64>,
) -> Result<Value, String> {
    let _ = (&data_dir, &min_validity_ms, timeout_ms);
    Err("js_only: requestLease — named-pipe/unix socket IO; stays JS".to_string())
}

/// `createTokenManager` — async single-flight cache over socket IO; stays JS.
pub fn create_token_manager(arg0: Option<Value>) -> Result<Value, String> {
    let _ = &arg0;
    Err("js_only: createTokenManager — async lease cache over socket IO; stays JS".to_string())
}

/// `getLeaseManager` — module-level manager cache over socket IO; stays JS.
pub fn get_lease_manager(data_dir: Value, log: Value) -> Result<Value, String> {
    let _ = (&data_dir, &log);
    Err("js_only: getLeaseManager — module manager cache over socket IO; stays JS".to_string())
}

/// `getLeaseToken` — socket IO; stays JS.
pub async fn get_lease_token(credentials: Value, log: Value) -> Result<Value, String> {
    let _ = (&credentials, &log);
    Err("js_only: getLeaseToken — socket IO via lease manager; stays JS".to_string())
}

/// `invalidateLeaseToken` — mutates the module lease cache; stays JS.
pub fn invalidate_lease_token(
    credentials: Value,
    reason: Value,
    log: Value,
) -> Result<Value, String> {
    let _ = (&credentials, &reason, &log);
    Err("js_only: invalidateLeaseToken — module lease cache mutation; stays JS".to_string())
}

/// Port of class `FrameDecoder` (buffered length-prefixed JSON frames).
pub struct FrameDecoder {
    buffer: Vec<u8>,
}

impl FrameDecoder {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            buffer: Vec::new(),
        })
    }

    /// `push(chunk)` → array of decoded frames so far-available.
    /// `chunk` crosses the wire as `{"$buffer": [...]}`/`{"$bytes": [...]}`.
    pub fn push(&mut self, chunk: Value) -> Result<Value, String> {
        let bytes = chunk_bytes(&chunk)?;
        self.buffer.extend_from_slice(&bytes);
        let mut frames = Vec::new();
        loop {
            if self.buffer.len() < 4 {
                break;
            }
            let payload_len =
                u32::from_be_bytes([self.buffer[0], self.buffer[1], self.buffer[2], self.buffer[3]])
                    as usize;
            if payload_len == 0 || payload_len > MAX_FRAME_BYTES {
                return Err("Broker sent an invalid frame length.".to_string());
            }
            if self.buffer.len() < 4 + payload_len {
                break;
            }
            let payload: Vec<u8> = self.buffer.drain(..4 + payload_len).skip(4).collect();
            let text = String::from_utf8(payload)
                .map_err(|_| "Broker sent a non-JSON frame.".to_string())?;
            let v: Value = serde_json::from_str(&text)
                .map_err(|_| "Broker sent a non-JSON frame.".to_string())?;
            frames.push(v);
        }
        Ok(Value::Array(frames))
    }
}

fn chunk_bytes(chunk: &Value) -> Result<Vec<u8>, String> {
    if let Some(s) = chunk.as_str() {
        return Ok(s.as_bytes().to_vec());
    }
    // `Buffer.from(array)` applies ToUint8 per element: numbers wrap
    // mod 256, everything else becomes 0 (corpus: ["a", 1] -> [0, 1]).
    let to_bytes = |arr: &[Value]| -> Vec<u8> {
        arr.iter()
            .map(|n| n.as_u64().map(|x| (x % 256) as u8).unwrap_or(0))
            .collect()
    };
    for tag in ["$buffer", "$bytes"] {
        if let Some(arr) = prop(chunk, tag).and_then(Value::as_array) {
            return Ok(to_bytes(arr));
        }
    }
    if let Some(arr) = chunk.as_array() {
        return Ok(to_bytes(arr));
    }
    // Node `Buffer.from(chunk)` ERR_INVALID_ARG_TYPE (corpus-pinned).
    let received = match chunk {
        Value::Null => "null".to_string(),
        Value::Bool(b) => format!("type boolean ({b})"),
        Value::Number(n) => format!("type number ({})", n.as_f64().unwrap_or(f64::NAN)),
        Value::Array(_) => "an instance of Array".to_string(),
        _ => "an instance of Object".to_string(),
    };
    Err(format!(
        "The first argument must be of type string or an instance of Buffer, ArrayBuffer, or Array or an Array-like Object. Received {received}"
    ))
}
