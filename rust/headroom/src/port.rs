//! The Rust port of `src/lib/headroom/`.
//!
//! Ported: `isLoopbackHeadroomUrl` (`detect.js:135`) — pure `new URL()`
//! parse + loopback host-set membership.
//!
//! js_only (stay in JS, `rust-anything.json`): every other export needs
//! process/fs/network/timer IO — `execSync`/`execFileSync`/`spawn`
//! (`findHeadroomBinary`, `findPython310`, `getInstalledHeadroomExtras`,
//! `installHeadroomExtras`, `uninstallHeadroomExtras`), `fetch`
//! (`probeProxyRunning`), `process.kill`/pid file (`isPidAlive`,
//! `getManagedPid`, `startHeadroomProxy`, `stopHeadroomProxy`,
//! `restartHeadroomProxy`), `fs` log reads (`getHeadroomLogTail`,
//! `getInstallLogTail`), and the `getHeadroomStatus` aggregate.
//! Their stubs below exist only so the generated `lib.rs` compiles.

#![forbid(unsafe_code)]

use serde_json::Value;

/// `String(v)` / template `${v}` for the JSON-representable subset that
/// `new URL()` can receive: primitives, arrays (`join(",")`, nullish →
/// `""`) and plain objects (`"[object Object]"`). `$num`/`$utf16`/`$bigint`
/// markers unwrap to their JS string forms; `$date`/`$map`/`$set`/`$bytes`
/// fall back to the object tag string — none of them can produce a
/// parseable absolute URL anyway.
fn js_to_string(v: &Value) -> String {
    fn is_nullish(v: &Value) -> bool {
        v.is_null() || crate::js::is_undefined(v)
    }
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Number(n) => n
            .as_f64()
            .map(crate::js::number_to_string)
            .unwrap_or_default(),
        Value::Array(items) => items
            .iter()
            .map(|x| {
                if is_nullish(x) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if crate::js::is_undefined(v) {
                return "undefined".into();
            }
            if o.len() == 1 {
                if let Some(units) = crate::js::string_units(v) {
                    return String::from_utf16_lossy(&units);
                }
                if let Some(n) = crate::js::as_number(v) {
                    return crate::js::number_to_string(n);
                }
                if let Some(b) = o.get("$bigint").and_then(|b| b.as_str()) {
                    return b.to_string();
                }
            }
            "[object Object]".into()
        }
    }
}

/// Port of `isLoopbackHeadroomUrl` (`src/lib/headroom/detect.js:135`).
///
/// ```js
/// try { return LOOPBACK_HOSTS.has(new URL(url).hostname) } catch { return false }
/// ```
///
/// `url` is ToString-coerced; `new URL` is the WHATWG parser (the `url`
/// crate implements the same spec: scheme required, ASCII tab/newline
/// stripped, IPv4 numbers normalized — `0x7f.1`, `0177.0.0.1`,
/// `127.1`, trailing-dot `127.0.0.1.` all → `127.0.0.1`, domains
/// lowercased/punycoded, IPv6 hostnames keep their brackets). A
/// cannot-be-a-base URL (`localhost:8787`) parses but has no host →
/// `false`, matching `hostname === ""` missing the set.
pub fn is_loopback_headroom_url(url: Value) -> Result<Value, String> {
    const LOOPBACK_HOSTS: [&str; 5] = ["localhost", "127.0.0.1", "::1", "[::1]", "0.0.0.0"];
    let s = js_to_string(&url);
    let parsed = match url::Url::parse(&s) {
        Ok(p) => p,
        Err(_) => return Ok(Value::Bool(false)),
    };
    let host = match parsed.host_str() {
        Some(h) => h,
        None => return Ok(Value::Bool(false)),
    };
    Ok(Value::Bool(LOOPBACK_HOSTS.contains(&host)))
}















/// Port of `findHeadroomBinary` (`src/lib/headroom/detect.js:52`).
pub fn find_headroom_binary() -> Result<serde_json::Value, String> {
    unimplemented!("port `findHeadroomBinary` from src/lib/headroom/detect.js")
}
/// Port of `findPython310` (`src/lib/headroom/detect.js:91`).
pub fn find_python310() -> Result<serde_json::Value, String> {
    unimplemented!("port `findPython310` from src/lib/headroom/detect.js")
}
/// Port of `probeProxyRunning` (`src/lib/headroom/detect.js:124`).
pub async fn probe_proxy_running(url: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &url;
    unimplemented!("port `probeProxyRunning` from src/lib/headroom/detect.js")
}
/// Port of `getHeadroomStatus` (`src/lib/headroom/detect.js:145`).
pub async fn get_headroom_status(url: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &url;
    unimplemented!("port `getHeadroomStatus` from src/lib/headroom/detect.js")
}
/// Port of `getInstalledHeadroomExtras` (`src/lib/headroom/detect.js:169`).
pub fn get_installed_headroom_extras(
    python: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &python;
    unimplemented!("port `getInstalledHeadroomExtras` from src/lib/headroom/detect.js")
}
/// Port of `isPidAlive` (`src/lib/headroom/process.js:35`).
pub fn is_pid_alive(pid: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &pid;
    unimplemented!("port `isPidAlive` from src/lib/headroom/process.js")
}
/// Port of `getManagedPid` (`src/lib/headroom/process.js:40`).
pub fn get_managed_pid() -> Result<serde_json::Value, String> {
    unimplemented!("port `getManagedPid` from src/lib/headroom/process.js")
}
/// Port of `startHeadroomProxy` (`src/lib/headroom/process.js:55`).
pub async fn start_headroom_proxy(
    arg0: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = &arg0;
    unimplemented!("port `startHeadroomProxy` from src/lib/headroom/process.js")
}
/// Port of `stopHeadroomProxy` (`src/lib/headroom/process.js:112`).
pub fn stop_headroom_proxy() -> Result<serde_json::Value, String> {
    unimplemented!("port `stopHeadroomProxy` from src/lib/headroom/process.js")
}
/// Port of `restartHeadroomProxy` (`src/lib/headroom/process.js:135`).
pub async fn restart_headroom_proxy(
    opts: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = &opts;
    unimplemented!("port `restartHeadroomProxy` from src/lib/headroom/process.js")
}
/// Port of `getHeadroomLogTail` (`src/lib/headroom/process.js:152`).
pub fn get_headroom_log_tail(max_lines: Option<f64>) -> Result<serde_json::Value, String> {
    let _ = &max_lines;
    unimplemented!("port `getHeadroomLogTail` from src/lib/headroom/process.js")
}
/// Port of `installHeadroomExtras` (`src/lib/headroom/process.js:166`).
pub async fn install_headroom_extras(
    extras: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = &extras;
    unimplemented!("port `installHeadroomExtras` from src/lib/headroom/process.js")
}
/// Port of `uninstallHeadroomExtras` (`src/lib/headroom/process.js:213`).
pub async fn uninstall_headroom_extras(
    extras: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    let _ = &extras;
    unimplemented!("port `uninstallHeadroomExtras` from src/lib/headroom/process.js")
}
/// Port of `getInstallLogTail` (`src/lib/headroom/process.js:254`).
pub fn get_install_log_tail(max_lines: Option<f64>) -> Result<serde_json::Value, String> {
    let _ = &max_lines;
    unimplemented!("port `getInstallLogTail` from src/lib/headroom/process.js")
}
