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
        v.is_null() || js_bridge::js::is_undefined(v)
    }
    match v {
        Value::String(s) => s.clone(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Number(n) => n
            .as_f64()
            .map(js_bridge::js::number_to_string)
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
            if js_bridge::js::is_undefined(v) {
                return "undefined".into();
            }
            if o.len() == 1 {
                if let Some(units) = js_bridge::js::string_units(v) {
                    return String::from_utf16_lossy(&units);
                }
                if let Some(n) = js_bridge::js::as_number(v) {
                    return js_bridge::js::number_to_string(n);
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
