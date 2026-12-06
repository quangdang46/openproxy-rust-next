//! The Rust port of `cli/hooks/` (unit `hooks/` under the `9router` package).
//!
//! Only `summarizeNpmError` is portable: every other export touches the
//! filesystem, `child_process`, the network, `process.env`/`os.homedir()`, or
//! `console` output, so it stays JS-side (`js_only` in rust-anything.json).

#![forbid(unsafe_code)]

use js_bridge::js;
use js_bridge::utf16;

/// JS `String.prototype.trim` whitespace: Unicode White_Space plus U+FEFF
/// (which Rust's `char::is_whitespace` does not include).
fn is_js_trim_ws(c: char) -> bool {
    c.is_whitespace() || c == '\u{feff}'
}

fn js_trim(s: &str) -> &str {
    let start = s
        .char_indices()
        .find(|&(_, c)| !is_js_trim_ws(c))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    let end = s
        .char_indices()
        .rev()
        .find(|&(_, c)| !is_js_trim_ws(c))
        .map(|(i, c)| i + c.len_utf8())
        .unwrap_or(start);
    &s[start..end.max(start)]
}

/// JS `text.split(/\r?\n/)`: split on `\n`, absorbing one preceding `\r`.
fn js_split_lines(s: &str) -> Vec<&str> {
    s.split('\n')
        .map(|piece| piece.strip_suffix('\r').unwrap_or(piece))
        .collect()
}

/// Port of `summarizeNpmError` (`cli/hooks/sqliteRuntime.js:85`).
///
/// `stderr = ""` default: `None` (JS `undefined`) maps to the empty string.
/// `String(stderr)` on a string is the identity. `.slice(0, 200)` is in UTF-16
/// code units, so the result goes through `js::utf16_string` to preserve a
/// possible cut surrogate pair exactly as JS would produce it.
pub fn summarize_npm_error(stderr: Option<String>) -> Result<serde_json::Value, String> {
    let text = stderr.unwrap_or_default();

    if regex::Regex::new(r"(?i)ENOTFOUND|ETIMEDOUT|EAI_AGAIN|network|getaddrinfo")
        .map_err(|e| e.to_string())?
        .is_match(&text)
    {
        return Ok(serde_json::Value::String(
            "No internet connection or registry unreachable".into(),
        ));
    }
    if regex::Regex::new(r"(?i)EACCES|EPERM|permission denied")
        .map_err(|e| e.to_string())?
        .is_match(&text)
    {
        return Ok(serde_json::Value::String(
            "Permission denied (check folder permissions)".into(),
        ));
    }
    if regex::Regex::new(r"(?i)ENOSPC|no space")
        .map_err(|e| e.to_string())?
        .is_match(&text)
    {
        return Ok(serde_json::Value::String("Not enough disk space".into()));
    }
    if regex::Regex::new(r"(?i)node-gyp|gyp ERR|python|MSBuild|Visual Studio|Xcode")
        .map_err(|e| e.to_string())?
        .is_match(&text)
    {
        return Ok(serde_json::Value::String(
            "Missing build tools (Xcode CLT / Python / VS Build Tools)".into(),
        ));
    }
    if regex::Regex::new(r"(?i)ETARGET|version[^\n\r\u{2028}\u{2029}]*not found")
        .map_err(|e| e.to_string())?
        .is_match(&text)
    {
        return Ok(serde_json::Value::String(
            "Package version not found on registry".into(),
        ));
    }

    // /npm ERR! (.+)/ — JS `.` excludes \n, \r, U+2028, U+2029.
    if let Some(caps) = regex::Regex::new(r"npm ERR! ([^\n\r\u{2028}\u{2029}]+)")
        .map_err(|e| e.to_string())?
        .captures(&text)
        && let Some(m) = caps.get(1)
    {
        let units = utf16::units(m.as_str());
        return Ok(js::utf16_string(utf16::slice_units(&units, 0, 200)));
    }

    let trimmed = js_trim(&text);
    let last_line = js_split_lines(trimmed).into_iter().rfind(|l| !l.is_empty());
    match last_line {
        Some(line) => {
            let units = utf16::units(line);
            Ok(js::utf16_string(utf16::slice_units(&units, 0, 200)))
        }
        None => Ok(serde_json::Value::String("Unknown error".into())),
    }
}
