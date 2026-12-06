//! The Rust port of `src/cli/utils/` (package `9router`, CJS).
//!
//! Ported: `comboModelId`, `showBox`, `showMenu`, `showTable`, `showStatus`,
//! `showHeader`, `truncate`, `maskKey`, `formatDate`, `formatNumber`,
//! `formatBytes`, `getRelativeTime`, `getPidFilePath`.
//! js_only (see `rust-anything.json`): clipboard/endpoint/input/modelSelector
//! (child_process, HTTP client, readline/TTY) and the launcherProcess IO
//! helpers (fs, net, process.kill, execFileSync, timers).
//!
//! Caveats:
//! - JS `Date` local-time getters are reproduced as UTC: the recorder pins
//!   `TZ=UTC`, and the port has no tz database. Date strings without an
//!   explicit zone that JS parses as *local* time are treated as UTC — correct
//!   under `record`/`diff`/`gate`, divergent on non-UTC hosts if ever enabled.
//! - `path.join` is reproduced with POSIX semantics (`/`); on Windows the JS
//!   original would emit `\`.

#![forbid(unsafe_code)]

use serde_json::Value;

// ---------- JS value helpers ----------

fn undef() -> Value {
    js_bridge::js::undefined()
}

fn is_undef(v: &Value) -> bool {
    js_bridge::js::is_undefined(v)
}

fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        _ => {
            if is_undef(v) {
                false
            } else if let Some(n) = js_bridge::js::as_number(v) {
                n != 0.0 && !n.is_nan()
            } else {
                true
            }
        }
    }
}

/// JS `ToString` for the values these helpers see (`String(x)`, template
/// literals, `String(cell || "")`).
fn js_to_string(v: &Value) -> String {
    if is_undef(v) {
        return "undefined".to_string();
    }
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if is_undef(x) || matches!(x, Value::Null) {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                return js_bridge::js::number_to_string(n);
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                return String::from_utf16_lossy(&units);
            }
            "[object Object]".to_string()
        }
    }
}

/// The JS string a `serde_json::Value` carries, when it is one (`String`,
/// `$utf16` marker). `None` for non-strings — `path.join` throws there.
fn js_string_arg(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(_) => js_bridge::js::string_units(v).map(|u| String::from_utf16_lossy(&u)),
        _ => None,
    }
}

// ---------- UTF-16 string ops (JS `.length`, `substring`, `padEnd`) ----------

/// JS `String.prototype.substring(start, end)` on UTF-16 units: arguments are
/// `ToIntegerOrInfinity`'d (NaN → 0, trunc toward zero), negatives clamp to 0,
/// swapped when start > end, clamped to length.
fn js_substring(units: &[u16], start: f64, end: f64) -> String {
    let len = units.len() as f64;
    let to_int = |x: f64| -> f64 { if x.is_nan() { 0.0 } else { x.trunc() } };
    let mut a = to_int(start).clamp(0.0, len);
    let mut b = to_int(end).clamp(0.0, len);
    if a > b {
        std::mem::swap(&mut a, &mut b);
    }
    String::from_utf16_lossy(js_bridge::utf16::slice_units(units, a as usize, b as usize))
}

/// JS `String.prototype.padEnd(targetLength)`: pads with U+0020 to the given
/// UTF-16 length; `targetLength` is `ToLength`'d (trunc, clamp ≥ 0).
fn js_pad_end(s: &str, target: f64) -> String {
    let len = js_bridge::utf16::units(s).len() as f64;
    let want = if target.is_nan() || target <= 0.0 {
        0.0
    } else {
        target.trunc()
    };
    let pad = (want - len).max(0.0) as usize;
    if pad == 0 {
        return s.to_string();
    }
    format!("{}{}", s, " ".repeat(pad))
}

/// JS `String.prototype.repeat(count)`: count is `ToIntegerOrInfinity` (NaN → +0,
/// so `repeat(NaN)` is `""`); negative or non-finite throws
/// `RangeError: Invalid count value`; V8 also throws
/// `RangeError: Invalid string length` past its max string length — approximated
/// by a 1 GiB cap (inputs that large cannot be produced by these callers anyway).
fn js_repeat(unit: &str, count: f64) -> Result<String, String> {
    if count.is_nan() {
        // ToIntegerOrInfinity(NaN) → +0.
        return Ok(String::new());
    }
    if count < 0.0 || count.is_infinite() {
        return Err(format!(
            "RangeError: Invalid count value: {}",
            js_bridge::js::number_to_string(count)
        ));
    }
    let n = count.trunc() as u64;
    if n > 0x3FFF_FFFF {
        // Past V8's max string length the error changes (see fn doc).
        return Err("RangeError: Invalid string length".to_string());
    }
    let mut out = String::with_capacity(unit.len() * n as usize);
    for _ in 0..n {
        out.push_str(unit);
    }
    Ok(out)
}

// ---------- ANSI / box constants (display.js:5-22) ----------

const C_RESET: &str = "\x1b[0m";
const C_SUCCESS: &str = "\x1b[32m";
const C_ERROR: &str = "\x1b[31m";
const C_WARNING: &str = "\x1b[33m";
const C_INFO: &str = "\x1b[36m";
const C_DIM: &str = "\x1b[2m";
const C_BOLD: &str = "\x1b[1m";
const C_BRIGHT: &str = "\x1b[1m";
const C_CYAN: &str = "\x1b[36m";

fn color_for(t: &str) -> &'static str {
    match t {
        "success" => C_SUCCESS,
        "error" => C_ERROR,
        "warning" => C_WARNING,
        "info" => C_INFO,
        "dim" => C_DIM,
        "bold" | "bright" => C_BOLD,
        "cyan" => C_CYAN,
        _ => C_INFO, // `COLORS[type] || COLORS.info` — unknown falls back to info.
    }
}

fn utf16_len(s: &str) -> usize {
    js_bridge::utf16::units(s).len()
}

fn console_line(stdout: &mut String, s: &str) {
    stdout.push_str(s);
    stdout.push('\n');
}

// ---------- ports ----------

/// Port of `copyToClipboard` (`src/cli/utils/clipboard.js:8`) — js_only:
/// `execSync("pbcopy"|"clip"|"xclip"|"xsel")` is child_process IO.
pub fn copy_to_clipboard(_text: String) -> Result<bool, String> {
    Err("js_only: copyToClipboard shells out to pbcopy/clip/xclip — stays JS".to_string())
}

/// Port of `comboModelId` (`src/cli/utils/comboModelId.js:1`).
pub fn combo_model_id(model: serde_json::Value) -> Result<serde_json::Value, String> {
    // `typeof model === "string"` → return it.
    if let Value::String(s) = &model {
        return Ok(Value::String(s.clone()));
    }
    // `model?.fullModel` — string and truthy (non-empty).
    if let Some(v) = model.as_object().and_then(|m| m.get("fullModel"))
        && let Value::String(s) = v
        && !s.is_empty()
    {
        return Ok(Value::String(s.clone()));
    }
    // `typeof model?.provider === "string" && typeof model?.model === "string"`.
    if let Some(obj) = model.as_object() {
        let p = obj.get("provider");
        let m = obj.get("model");
        if let (Some(Value::String(ps)), Some(Value::String(ms))) = (p, m) {
            return Ok(Value::String(format!("{ps}/{ms}")));
        }
    }
    Ok(Value::Null)
}

/// Port of `showBox` (`src/cli/utils/display.js:32`).
pub fn show_box(
    title: String,
    content: String,
    width: Option<f64>,
    stdout: &mut String,
) -> Result<(), String> {
    // `width = 60` default.
    let width = width.unwrap_or(60.0);
    let inner_width = width - 4.0;
    let lines: Vec<&str> = content.split('\n').collect();

    // Top border: "┌" + "─"*2 + " title " + "─"*max(0, innerWidth - title.length - 3) + "┐"
    let title_len = utf16_len(&title) as f64;
    let fill = (inner_width - title_len - 3.0).max(0.0);
    let top = format!(
        "┌{} {} {}{}",
        js_repeat("─", 2.0)?,
        title,
        js_repeat("─", fill)?,
        "┐"
    );
    console_line(stdout, &top);

    // `line.padEnd(innerWidth)` — UTF-16 length.
    for line in lines {
        let padded = js_pad_end(line, inner_width);
        console_line(stdout, &format!("│ {} │", padded));
    }

    // "└" + "─"*(innerWidth+2) + "┘" — negative count throws RangeError in JS.
    let bottom = format!("└{}┘", js_repeat("─", inner_width + 2.0)?);
    console_line(stdout, &bottom);
    Ok(())
}

/// Port of `showMenu` (`src/cli/utils/display.js:64`).
pub fn show_menu(
    title: String,
    items: Vec<String>,
    footer: Option<String>,
    stdout: &mut String,
) -> Result<(), String> {
    console_line(stdout, &format!("\n{C_BOLD}{title}{C_RESET}"));
    console_line(
        stdout,
        &format!(
            "{}{}{}",
            C_DIM,
            js_repeat("─", utf16_len(&title) as f64)?,
            C_RESET
        ),
    );
    for (i, item) in items.iter().enumerate() {
        console_line(stdout, &format!("  {C_INFO}{}.{C_RESET} {}", i + 1, item));
    }
    // `if (footer)` — empty string is falsy.
    if let Some(f) = &footer
        && !f.is_empty()
    {
        console_line(stdout, &format!("\n{C_DIM}{f}{C_RESET}"));
    }
    console_line(stdout, "");
    Ok(())
}

/// JS `rows.length` for the `!headers.length || !rows.length` guard: arrays and
/// strings have a magic length, objects read the `length` property, `null` /
/// `undefined` throw a TypeError, and other primitives yield `undefined`
/// (falsy → early return).
fn js_length_prop(v: &Value) -> Result<Option<Value>, String> {
    if is_undef(v) {
        return Err(
            "TypeError: Cannot read properties of undefined (reading 'length')".to_string(),
        );
    }
    match v {
        Value::Null => {
            Err("TypeError: Cannot read properties of null (reading 'length')".to_string())
        }
        Value::Array(a) => Ok(Some(Value::from(a.len()))),
        Value::String(s) => Ok(Some(Value::from(utf16_len(s)))),
        Value::Object(o) => Ok(o.get("length").cloned()),
        _ => Ok(None),
    }
}

/// JS `row[i]`: strings index UTF-16 code units (plain or `$utf16` marker),
/// arrays index, objects read the decimal key, primitives give `undefined`;
/// `null`/`undefined` throw `TypeError: Cannot read properties of …`.
fn js_index(row: &Value, i: usize) -> Result<Option<Value>, String> {
    if is_undef(row) {
        return Err(format!(
            "TypeError: Cannot read properties of undefined (reading '{i}')"
        ));
    }
    if let Some(units) = js_bridge::js::string_units(row) {
        return Ok(units.get(i).map(|&u| js_bridge::js::utf16_string(&[u])));
    }
    match row {
        Value::Null => Err(format!(
            "TypeError: Cannot read properties of null (reading '{i}')"
        )),
        Value::Array(a) => Ok(a.get(i).cloned()),
        Value::Object(o) => Ok(o.get(&i.to_string()).cloned()),
        _ => Ok(None),
    }
}

/// `String(x || "")` — falsy → `""`, truthy → JS `ToString`.
fn cell_text(v: Option<Value>) -> String {
    match v {
        Some(x) if js_truthy(&x) => js_to_string(&x),
        _ => String::new(),
    }
}

/// Port of `showTable` (`src/cli/utils/display.js:83`). `rows` stays a `Value`
/// because JS reads `rows.length` and calls `rows.map`/`rows.forEach` — non-array
/// values either early-return (falsy `length`) or throw TypeErrors.
pub fn show_table(
    headers: Vec<String>,
    rows: Value,
    stdout: &mut String,
) -> Result<serde_json::Value, String> {
    // `if (!headers.length || !rows.length) return;` — headers is always an
    // array here; `rows.length` follows JS property semantics.
    if headers.is_empty() {
        return Ok(undef());
    }
    let rows_len = js_length_prop(&rows)?;
    match rows_len {
        Some(l) if js_truthy(&l) => {}
        _ => return Ok(undef()),
    }
    // Past the guard `rows.map`/`rows.forEach` run — only arrays have them.
    let Value::Array(rows_arr) = &rows else {
        return Err("TypeError: rows.map is not a function".to_string());
    };

    // `String(row[i] || "").length` per cell — UTF-16 units. `row[i]` throws on
    // null/undefined rows; other non-arrays index as objects/primitives.
    let mut col_widths: Vec<f64> = Vec::with_capacity(headers.len());
    for (i, h) in headers.iter().enumerate() {
        let mut data_max = f64::NEG_INFINITY;
        for row in rows_arr {
            let s = cell_text(js_index(row, i)?);
            data_max = data_max.max(utf16_len(&s) as f64);
        }
        col_widths.push((utf16_len(h) as f64).max(data_max));
    }

    let header_row = headers
        .iter()
        .enumerate()
        .map(|(i, h)| js_pad_end(h, col_widths[i]))
        .collect::<Vec<_>>()
        .join(" │ ");
    console_line(stdout, &format!("{C_BOLD}{header_row}{C_RESET}"));

    let separator = col_widths
        .iter()
        .map(|w| js_repeat("─", *w).unwrap_or_default())
        .collect::<Vec<_>>()
        .join("─┼─");
    console_line(stdout, &format!("{C_DIM}{separator}{C_RESET}"));

    // `rows.forEach(row => row.map(...))` — `row.map` throws on non-arrays.
    for row in rows_arr {
        if is_undef(row) {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'map')".to_string(),
            );
        }
        let Value::Array(cells) = row else {
            if matches!(row, Value::Null) {
                return Err("TypeError: Cannot read properties of null (reading 'map')".to_string());
            }
            return Err("TypeError: row.map is not a function".to_string());
        };
        let row_str = cells
            .iter()
            .enumerate()
            .map(|(i, cell)| {
                let s = cell_text(Some(cell.clone()));
                // JS `colWidths[i]` is `undefined` for cells past the header
                // count → `padEnd(undefined)` leaves the string unchanged.
                js_pad_end(&s, col_widths.get(i).copied().unwrap_or(f64::NAN))
            })
            .collect::<Vec<_>>()
            .join(" │ ");
        console_line(stdout, &row_str);
    }
    Ok(undef())
}

/// Port of `showStatus` (`src/cli/utils/display.js:114`).
pub fn show_status(
    message: String,
    r#type: Option<String>,
    stdout: &mut String,
) -> Result<(), String> {
    // `type = "info"` default; `COLORS[type] || COLORS.info`, `symbols[type] || symbols.info`.
    let t = r#type.as_deref().unwrap_or("info");
    let symbol = match t {
        "success" => "✓",
        "error" => "✗",
        "warning" => "⚠",
        _ => "ℹ",
    };
    let color = color_for(t);
    console_line(stdout, &format!("{color}{symbol} {message}{C_RESET}"));
    Ok(())
}

/// Port of `showHeader` (`src/cli/utils/display.js:140`).
pub fn show_header(title: String, subtitle: String, stdout: &mut String) -> Result<(), String> {
    console_line(stdout, &format!("\n{}", "=".repeat(60)));
    console_line(stdout, &format!("  {C_BRIGHT}{C_CYAN}{title}{C_RESET}"));
    if !subtitle.is_empty() {
        console_line(stdout, &format!("  {C_DIM}{subtitle}{C_RESET}"));
    }
    console_line(stdout, &format!("{}\n", "=".repeat(60)));
    Ok(())
}

/// Port of `getEndpoint` (`src/cli/utils/endpoint.js:13`) — js_only:
/// `api.getTunnelStatus()` is an HTTP call to the local server.
pub async fn get_endpoint(_port: f64) -> Result<serde_json::Value, String> {
    Err("js_only: getEndpoint calls api.getTunnelStatus (HTTP) — stays JS".to_string())
}

/// Port of `getEndpointColored` (`src/cli/utils/endpoint.js:27`) — js_only.
pub async fn get_endpoint_colored(_port: f64) -> Result<String, String> {
    Err("js_only: getEndpointColored calls getEndpoint (HTTP) — stays JS".to_string())
}

/// Port of `truncate` (`src/cli/utils/format.js:7`).
pub fn truncate(text: String, max_length: f64) -> Result<String, String> {
    let units = js_bridge::utf16::units(&text);
    // `!text || text.length <= maxLength` → return text unchanged.
    if units.is_empty() || (units.len() as f64) <= max_length {
        return Ok(text);
    }
    // `text.substring(0, maxLength - 3) + "..."` — UTF-16 units.
    Ok(format!(
        "{}...",
        js_substring(&units, 0.0, max_length - 3.0)
    ))
}

/// Port of `maskKey` (`src/cli/utils/format.js:19`). Returns the result as UTF-16
/// code units: `substring` can split a surrogate pair, so the JS string may be
/// ill-formed — a Rust `String` cannot hold it (the wire path emits tag 4).
pub fn mask_key(key: String) -> Result<Vec<u16>, String> {
    let units = js_bridge::utf16::units(&key);
    if units.is_empty() || units.len() < 8 {
        return Ok("***".encode_utf16().collect());
    }
    let len = units.len();
    let mut out = Vec::with_capacity(len);
    out.extend_from_slice(&units[..4]);
    out.extend(std::iter::repeat_n(b'*' as u16, len - 8));
    out.extend_from_slice(&units[len - 4..]);
    Ok(out)
}

// ---------- JS Date ----------

/// ECMAScript time range: `abs(ms) <= 8.64e15`.
const MAX_DATE_MS: f64 = 8_640_000_000_000_000.0;

/// Howard Hinnant's `days_from_civil` — days since 1970-01-01, proleptic
/// Gregorian calendar, astronomical year numbering (year 0 = 1 BC).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

/// Inverse of `days_from_civil` → (year, month, day).
fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// `new Date(v)` → ms since epoch, `None` where JS gives Invalid Date.
fn js_date_ms(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => js_time_clip(n.as_f64()?),
        Value::Bool(b) => js_time_clip(if *b { 1.0 } else { 0.0 }),
        Value::Null => js_time_clip(0.0),
        Value::String(s) => parse_js_date_str(s),
        Value::Array(_) => {
            // ToPrimitive → Array.prototype.toString (`,`-join) → parse as string.
            parse_js_date_str(&js_to_string(v))
        }
        Value::Object(_) => {
            if let Some(n) = js_bridge::js::as_number(v) {
                return js_time_clip(n);
            }
            if let Some(units) = js_bridge::js::string_units(v) {
                return parse_js_date_str(&String::from_utf16_lossy(&units));
            }
            if is_undef(v) {
                return None; // ToNumber(undefined) = NaN → Invalid Date
            }
            // Plain object → ToPrimitive → "[object Object]" → Date.parse fails.
            None
        }
    }
}

/// `TimeClip`: ToIntegerOrInfinity then range-check ±8.64e15.
fn js_time_clip(t: f64) -> Option<f64> {
    if !t.is_finite() {
        return None;
    }
    let t = t.trunc();
    if t.abs() > MAX_DATE_MS {
        return None;
    }
    Some(t)
}

struct Cursor<'a> {
    s: &'a [u8],
    i: usize,
}

impl<'a> Cursor<'a> {
    fn new(s: &'a str) -> Self {
        Self {
            s: s.as_bytes(),
            i: 0,
        }
    }
    fn peek(&self) -> Option<u8> {
        self.s.get(self.i).copied()
    }
    fn eat(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn digits(&mut self, max: usize) -> Option<(i64, usize)> {
        let start = self.i;
        let mut v: i64 = 0;
        let mut n = 0;
        while n < max
            && let Some(c) = self.peek()
            && c.is_ascii_digit()
        {
            v = v * 10 + (c - b'0') as i64;
            self.i += 1;
            n += 1;
        }
        if n == 0 {
            None
        } else {
            Some((v, self.i - start))
        }
    }
    fn skip_spaces(&mut self) {
        while self.peek() == Some(b' ') {
            self.i += 1;
        }
    }
    fn done(&self) -> bool {
        self.i >= self.s.len()
    }
}

/// Parse `HH:MM[:SS[.fff]]` plus optional zone (`Z` or `±HH[:MM]`/`±HHMM`/`±HH`).
/// Returns (ms_of_day, tz_offset_ms) where offset is what must be *subtracted*
/// to get UTC (e.g. +05:30 → +19800000). `None` offset → caller treats as local
/// (UTC under the recorder's `TZ=UTC`).
fn parse_time_part(c: &mut Cursor) -> Option<(i64, Option<i64>)> {
    let (hh, _) = c.digits(2)?;
    if !c.eat(b':') {
        return None;
    }
    let (mm, _) = c.digits(2)?;
    let mut ss = 0i64;
    let mut ms = 0i64;
    if c.eat(b':') {
        let (s, _) = c.digits(2)?;
        ss = s;
        if c.eat(b'.') {
            // Fractional seconds: take up to 3 digits, pad right to ms.
            let mut frac = 0i64;
            let mut n = 0;
            while n < 3
                && let Some(ch) = c.peek()
                && ch.is_ascii_digit()
            {
                frac = frac * 10 + (ch - b'0') as i64;
                c.i += 1;
                n += 1;
            }
            while n < 3 {
                frac *= 10;
                n += 1;
            }
            // Extra digits beyond ms are truncated, not rounded (V8 does the same).
            while let Some(ch) = c.peek() {
                if ch.is_ascii_digit() {
                    c.i += 1;
                } else {
                    break;
                }
            }
            ms = frac;
        }
    }
    // Optional zone.
    let mut tz: Option<i64> = None;
    match c.peek() {
        Some(b'Z') | Some(b'z') => {
            c.i += 1;
            tz = Some(0);
        }
        Some(b'+') | Some(b'-') => {
            let sign = if c.peek() == Some(b'+') { 1i64 } else { -1i64 };
            c.i += 1;
            let (zh, _) = c.digits(2)?;
            let mut off_min = zh * 60;
            if c.eat(b':') {
                let (zm, _) = c.digits(2)?;
                off_min += zm;
            } else {
                // ±HHMM or ±HH
                if let Some((rest, nd)) = c.digits(2)
                    && nd == 2
                {
                    off_min += rest;
                }
            }
            tz = Some(sign * off_min * 60_000);
        }
        _ => {}
    }
    // V8 rejects hour > 24, minute/second > 59; hour==24 requires mm==ss==0.
    if hh > 24 || mm > 59 || ss > 59 || (hh == 24 && (mm != 0 || ss != 0)) {
        return None;
    }
    let t = ((hh * 60 + mm) * 60 + ss) * 1000 + ms;
    Some((t, tz))
}

/// ISO-style and numeric date forms: `YYYY`, `YYYY-MM`, `YYYY-MM-DD`,
/// `YYYY/MM/DD`, `M/D/YYYY`, `M/D/YY` (and `.` separators), optional
/// `T`/space time and zone. Returns UTC ms, or `None` for Invalid Date.
///
/// Local-vs-UTC date-only rules don't matter numerically here: the port has
/// no tz database and treats every *local* component as UTC, which is what the
/// recorder's `TZ=UTC` makes the JS original do too.
fn parse_iso_like(s: &str) -> Option<f64> {
    let mut c = Cursor::new(s);
    let mut sign = 1i64;
    if c.peek() == Some(b'+') {
        c.i += 1;
    } else if c.peek() == Some(b'-') {
        sign = -1;
        c.i += 1;
    }
    let (first, fdigits) = c.digits(6)?;

    let mut year: i64;
    let mut month = 1i64;
    let mut day = 1i64;

    if c.done() {
        // Bare year: V8 only accepts the 4-digit form here.
        if fdigits != 4 || sign != 1 {
            return None;
        }
        year = first;
    } else {
        let sep = c.peek()?;
        if !matches!(sep, b'-' | b'/' | b'.') {
            return None;
        }
        c.i += 1;
        let (second, _) = c.digits(2)?;
        // Two-component `YYYY-MM` (also `YYYY/MM`, `YYYY.MM`): day = 1.
        // Anything else needs the third component after the same separator.
        if !c.eat(sep) {
            // Only a month component — `-` is the ISO form; `/` and `.` are
            // treated the same way by V8's fallback.
            if sep == b'-' || fdigits >= 4 || first > 31 {
                year = sign * first;
                month = second;
            } else {
                // `M/D` without a year — not a form V8 reliably parses.
                return None;
            }
        } else {
            // Third component: up to 4 digits (a 4-digit year in `M/D/YYYY`,
            // or a day in `Y-M-D` / `Y/M/D`).
            let (third, _) = c.digits(4)?;
            if sep == b'-' {
                // ISO `YYYY-MM-DD`.
                year = sign * first;
                month = second;
                day = third;
            } else if fdigits >= 4 || first > 31 {
                // `YYYY/M/D`.
                year = sign * first;
                month = second;
                day = third;
            } else {
                // US `M/D/Y` — first was the month, third the year.
                month = first;
                day = second;
                year = third;
                if year < 100 {
                    year += if year < 50 { 2000 } else { 1900 };
                }
            }
        }
    }

    // Optional time: 'T'/'t' or whitespace, then HH:MM[:SS[.fff]] + zone.
    let mut time_ms: i64 = 0;
    let mut tz_off: Option<i64> = None;
    if !c.done() {
        if c.eat(b'T') || c.eat(b't') {
            // 'T' separator — a time part must follow.
            let (t, tz) = parse_time_part(&mut c)?;
            time_ms = t;
            tz_off = tz;
        } else if c.peek() == Some(b' ') {
            c.skip_spaces();
            if !c.done() {
                let (t, tz) = parse_time_part(&mut c)?;
                time_ms = t;
                tz_off = tz;
            }
        } else {
            return None;
        }
    }
    if !c.done() {
        return None;
    }
    if !(1..=12).contains(&month) {
        return None;
    }
    // `day` may overflow into the next month (V8 normalizes, e.g. Feb 30).
    let ms = days_from_civil(year, month, day) * 86_400_000 + time_ms - tz_off.unwrap_or(0);
    if ms.abs() as f64 > MAX_DATE_MS {
        return None;
    }
    Some(ms as f64)
}

/// Month-name forms: `Jan 15 2024`, `15 Jan 2024`, `January 15, 2024`, … → local.
fn parse_month_name(s: &str) -> Option<f64> {
    const MONTHS: [&str; 12] = [
        "january",
        "february",
        "march",
        "april",
        "may",
        "june",
        "july",
        "august",
        "september",
        "october",
        "november",
        "december",
    ];
    let month_of = |tok: &str| -> Option<i64> {
        let t = tok.to_lowercase();
        if t.len() < 3 {
            return None;
        }
        MONTHS
            .iter()
            .position(|m| m.starts_with(&t))
            .map(|i| i as i64 + 1)
    };
    let tokens: Vec<&str> = s
        .split([' ', ',', '\t'])
        .filter(|t| !t.is_empty())
        .collect();
    if tokens.len() != 3 {
        return None;
    }
    let (month, day, year) = if let Some(m) = month_of(tokens[0]) {
        // "Mon D YYYY"
        let d: i64 = tokens[1].parse().ok()?;
        let y: i64 = tokens[2].parse().ok()?;
        (m, d, y)
    } else {
        let m = month_of(tokens[1])?;
        // "D Mon YYYY"
        let d: i64 = tokens[0].parse().ok()?;
        let y: i64 = tokens[2].parse().ok()?;
        (m, d, y)
    };
    let year = if (0..100).contains(&year) {
        year + if year < 50 { 2000 } else { 1900 }
    } else {
        year
    };
    if !(1..=12).contains(&month) || day < 1 {
        return None;
    }
    let ms = days_from_civil(year, month, day) * 86_400_000;
    if ms.abs() as f64 > MAX_DATE_MS {
        return None;
    }
    Some(ms as f64)
}

/// V8's legacy `Date.parse` fallback, narrowed to the forms the recordings
/// exercise: a trailing `-N`, `,N`, ` N` (or a bare 1–2 digit string) with
/// `1 <= N <= 12` is a *month*; day defaults to 1 and the year to 2001.
/// Verified against Node: `"key_name-1"`, `"a,1"`, `"foo-12"` →
/// `2001-01-01`/`2001-02-01`/`2001-12-01` local; `"key_name-13"` → Invalid.
/// Other legacy forms (`"1/2"` M/D, `"dec-25"`, `"n-32"` → 2032, `"123"`) are
/// NOT covered — documented UNKNOWN.
fn parse_v8_legacy(s: &str) -> Option<f64> {
    let bytes = s.as_bytes();
    // Exactly one ASCII-digit run in the whole string, at the end, 1–2 digits:
    // `"key_name-1key_name-1"` has two runs and V8 rejects it.
    let mut runs = 0usize;
    let mut run_start = 0usize;
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i].is_ascii_digit() {
            if runs == 0 {
                run_start = i;
            }
            runs += 1;
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    if runs != 1 {
        return None;
    }
    let digits = &s[run_start..];
    if digits.len() > 2 || run_start + digits.len() != bytes.len() {
        return None;
    }
    let n: i64 = digits.parse().ok()?;
    if !(1..=12).contains(&n) {
        return None;
    }
    if run_start > 0 && !matches!(bytes[run_start - 1], b'-' | b',' | b' ') {
        return None;
    }
    // Local components → UTC ms (recorder runs `TZ=UTC` semantics in the port).
    let ms = days_from_civil(2001, n, 1) * 86_400_000;
    Some(ms as f64)
}

/// `Date.parse` subset — see module docs for the uncovered V8 fallback forms.
fn parse_js_date_str(s: &str) -> Option<f64> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    parse_iso_like(s)
        .or_else(|| parse_month_name(s))
        .or_else(|| parse_v8_legacy(s))
}

/// `formatDate` (`src/cli/utils/format.js:33`): local `YYYY-MM-DD HH:mm:ss`.
/// Local getters are reproduced as UTC (see module docs).
pub fn format_date(date: serde_json::Value) -> Result<String, String> {
    let Some(ms) = js_date_ms(&date) else {
        return Ok("Invalid Date".to_string());
    };
    // floor-div for negative ms.
    let days = (ms / 86_400_000.0).floor() as i64;
    let rem = ms - days as f64 * 86_400_000.0;
    let (y, m, d) = civil_from_days(days);
    let hh = (rem / 3_600_000.0) as i64;
    let mm = ((rem % 3_600_000.0) / 60_000.0) as i64;
    let ss = ((rem % 60_000.0) / 1000.0) as i64;
    Ok(format!(
        "{}-{:02}-{:02} {:02}:{:02}:{:02}",
        y, m, d, hh, mm, ss
    ))
}

/// ECMAScript `Number.prototype.toFixed`-style exact helpers are not needed
/// here; `toLocaleString("en-US")` rounds the *shortest round-trip decimal
/// representation* half away from zero at 3 fraction digits (verified against
/// Node: `0.1425` → `"0.143"` though the stored double is < 0.1425).
fn decompose_shortest(ax: f64) -> (String, i64) {
    // `{:e}` → "d[.ddd]e<exp>" — Ryu shortest round-trip digits, same as JS.
    let s = format!("{:e}", ax);
    let (mant, exp) = s.split_once('e').unwrap_or((s.as_str(), "0"));
    let exp10: i64 = exp.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    let digits = digits.trim_start_matches('0').to_string();
    let digits = if digits.is_empty() {
        "0".to_string()
    } else {
        digits
    };
    // value = digits_int × 10^(exp10 - frac_len); the decimal point sits after
    // `L + exp10 - frac_len` digits of `digits`.
    let frac_len = mant.find('.').map(|i| mant.len() - i - 1).unwrap_or(0);
    let point_pos = digits.len() as i64 + exp10 - frac_len as i64;
    (digits, point_pos)
}

/// `num.toLocaleString("en-US")`: grouping `,`, max 3 fraction digits
/// (trailing zeros stripped), half-up on the shortest repr, `∞`/`-∞`/`NaN`,
/// `-0` keeps its sign.
fn js_to_locale_enus(x: f64) -> String {
    if x.is_nan() {
        return "NaN".to_string();
    }
    if x.is_infinite() {
        return if x > 0.0 { "∞" } else { "-∞" }.to_string();
    }
    let neg = x.is_sign_negative();
    let ax = x.abs();
    if ax == 0.0 {
        return if neg { "-0" } else { "0" }.to_string();
    }
    let (digits, point_pos) = decompose_shortest(ax);
    let l = digits.len() as i64;
    let pp = point_pos;
    // digit at 10^(-1-k) after the decimal point, k = 0,1,2,…
    let frac_digit = |k: i64| -> u8 {
        let idx = pp + k;
        if idx < 0 || idx >= l {
            0
        } else {
            digits.as_bytes()[idx as usize] - b'0'
        }
    };
    // Kept fraction: 3 digits; round up when the 4th is ≥ 5.
    let mut frac = [frac_digit(0), frac_digit(1), frac_digit(2)];
    let mut int_carry = frac_digit(3) >= 5;
    if int_carry {
        for d in frac.iter_mut().rev() {
            if *d == 9 {
                *d = 0;
            } else {
                *d += 1;
                int_carry = false;
                break;
            }
        }
    }
    // Integer digits: positions j = pp-1 down to 0 (pp<=0 → "0").
    let mut int_digits: Vec<u8> = Vec::new();
    if pp > 0 {
        for j in (0..pp).rev() {
            let idx = pp - 1 - j;
            int_digits.push(if idx >= 0 && idx < l {
                digits.as_bytes()[idx as usize]
            } else {
                b'0'
            });
        }
    } else {
        int_digits.push(b'0');
    }
    if int_carry {
        // Increment the integer decimal string.
        let mut i = int_digits.len();
        loop {
            if i == 0 {
                int_digits.insert(0, b'1');
                break;
            }
            i -= 1;
            if int_digits[i] == b'9' {
                int_digits[i] = b'0';
            } else {
                int_digits[i] += 1;
                break;
            }
        }
    }
    let int_str: String = int_digits.iter().map(|b| *b as char).collect();
    // Group with commas from the right.
    let grouped = if int_str.len() <= 3 {
        int_str
    } else {
        let mut g = String::new();
        for (i, ch) in int_str.chars().enumerate() {
            if i > 0 && (int_str.len() - i).is_multiple_of(3) {
                g.push(',');
            }
            g.push(ch);
        }
        g
    };
    // Fraction: strip trailing zeros; empty → no decimal point.
    let mut frac_len = 3;
    while frac_len > 0 && frac[frac_len - 1] == 0 {
        frac_len -= 1;
    }
    let mut body = grouped;
    if frac_len > 0 {
        body.push('.');
        for d in &frac[..frac_len] {
            body.push((b'0' + d) as char);
        }
    }
    if neg { format!("-{body}") } else { body }
}

/// Port of `formatNumber` (`src/cli/utils/format.js:54`).
pub fn format_number(num: f64) -> Result<String, String> {
    // `typeof num !== "number" || isNaN(num)` → "0".
    if num.is_nan() {
        return Ok("0".to_string());
    }
    Ok(js_to_locale_enus(num))
}

/// Port of `formatBytes` (`src/cli/utils/format.js:66`).
pub fn format_bytes(bytes: f64) -> Result<String, String> {
    if bytes.is_nan() || bytes < 0.0 {
        return Ok("0 B".to_string());
    }
    let units = ["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes;
    let mut idx = 0usize;
    while size >= 1024.0 && idx < units.len() - 1 {
        size /= 1024.0;
        idx += 1;
    }
    // `size.toFixed(2)` — ECMAScript toFixed: exact decimal expansion of the
    // double, half away from zero (ties pick the larger n).
    Ok(format!("{} {}", js_to_fixed(size, 2), units[idx]))
}

/// ECMAScript `Number.prototype.toFixed(f)` — exact binary→decimal expansion,
/// half away from zero; `-0.00` keeps the sign (copied from the proven
/// implementation in `rust/provider-pricing/src/port.rs`).
fn js_to_fixed(x: f64, f: usize) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 {
            "Infinity".into()
        } else {
            "-Infinity".into()
        };
    }
    if x.abs() >= 1e21 {
        return js_bridge::js::number_to_string(x);
    }
    // toFixed keeps the sign only when `x < 0` — `(-0).toFixed(2)` is `"0.00"`
    // while `(-0.001).toFixed(2)` is `"-0.00"`.
    let neg = x < 0.0;
    let ax = x.abs();
    let bits = ax.to_bits();
    let raw_exp = ((bits >> 52) & 0x7ff) as i64;
    let frac = bits & ((1u64 << 52) - 1);
    let (m, e) = if raw_exp == 0 {
        (frac, -1074i64)
    } else {
        (frac | (1u64 << 52), raw_exp - 1075)
    };
    let scale: u128 = 10u128.pow(f as u32);
    let cents = if e >= 0 {
        (m as u128) * scale * (1u128 << e as usize)
    } else {
        let num = (m as u128) * scale;
        let k = (-e) as u32;
        if k >= 128 {
            0
        } else {
            let den = 1u128 << k;
            let q = num / den;
            let r = num % den;
            q + u128::from(r >= (den >> 1))
        }
    };
    let dollars = cents / scale;
    let frac_part = cents % scale;
    let body = if f == 0 {
        format!("{dollars}")
    } else {
        format!("{dollars}.{:0width$}", frac_part, width = f)
    };
    if neg { format!("-{body}") } else { body }
}

/// Port of `getRelativeTime` (`src/cli/utils/format.js:88`).
pub fn get_relative_time(date: serde_json::Value) -> Result<String, String> {
    let Some(d_ms) = js_date_ms(&date) else {
        return Ok("Invalid Date".to_string());
    };
    // `new Date()` — pinned under record/diff via --pin-clock.
    let now = pinned::now_ms();
    let diff_ms = now - d_ms;
    let diff_sec = (diff_ms / 1000.0).floor();
    let diff_min = (diff_sec / 60.0).floor();
    let diff_hour = (diff_min / 60.0).floor();
    let diff_day = (diff_hour / 24.0).floor();
    let diff_month = (diff_day / 30.0).floor();
    let diff_year = (diff_day / 365.0).floor();
    let plural = |n: f64, word: &str| -> String {
        format!(
            "{} {}{} ago",
            n as i64,
            word,
            if n > 1.0 { "s" } else { "" }
        )
    };
    if diff_sec < 60.0 {
        Ok("just now".to_string())
    } else if diff_min < 60.0 {
        Ok(plural(diff_min, "minute"))
    } else if diff_hour < 24.0 {
        Ok(plural(diff_hour, "hour"))
    } else if diff_day < 30.0 {
        Ok(plural(diff_day, "day"))
    } else if diff_month < 12.0 {
        Ok(plural(diff_month, "month"))
    } else {
        Ok(plural(diff_year, "year"))
    }
}

/// The pinned clock (`record --pin-clock` writes `src/port/pinned.rs`).
/// Without `RUST_ANYTHING_*` env vars this falls back to the system clock.
mod pinned;

/// Port of `prompt` (`src/cli/utils/input.js:49`) — js_only: readline on
/// process.stdin/stdout (TTY IO).
pub async fn prompt(_question: serde_json::Value) -> Result<serde_json::Value, String> {
    Err("js_only: prompt uses readline on process.stdin — stays JS".to_string())
}

/// Port of `select` (`src/cli/utils/input.js:59`) — js_only: readline loop.
pub async fn select(
    _question: serde_json::Value,
    _options: serde_json::Value,
    _stdout: &mut String,
) -> Result<serde_json::Value, String> {
    Err("js_only: select uses readline on process.stdin — stays JS".to_string())
}

/// Port of `confirm` (`src/cli/utils/input.js:70`) — js_only: readline loop.
pub async fn confirm(
    _question: serde_json::Value,
    _stdout: &mut String,
) -> Result<serde_json::Value, String> {
    Err("js_only: confirm uses readline on process.stdin — stays JS".to_string())
}

/// Port of `pause` (`src/cli/utils/input.js:80`) — js_only: readline.
pub async fn pause(_message: Option<String>) -> Result<serde_json::Value, String> {
    Err("js_only: pause uses readline on process.stdin — stays JS".to_string())
}

/// Port of `selectMenu` (`src/cli/utils/input.js:92`) — js_only: readline
/// keypress events, raw TTY mode, `process.exit`.
pub async fn select_menu(
    _title: serde_json::Value,
    _items: serde_json::Value,
    _default_index: Option<f64>,
    _subtitle: Option<String>,
    _header_content: Option<String>,
    _breadcrumb: Option<serde_json::Value>,
    _stdout: &mut String,
) -> Result<serde_json::Value, String> {
    Err("js_only: selectMenu drives a raw-mode TTY menu — stays JS".to_string())
}

/// Port of `getPidFilePath` (`src/cli/utils/launcherProcess.js:19`):
/// `path.join(dataDir, "launcher.pid")` — platform path semantics.
pub fn get_pid_file_path(data_dir: serde_json::Value) -> Result<serde_json::Value, String> {
    let Some(dir) = js_string_arg(&data_dir) else {
        // Node `path.join` ERR_INVALID_ARG_TYPE shape (corpus-pinned).
        let received = match &data_dir {
            Value::Number(n) => format!(
                "type number ({})",
                js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN))
            ),
            Value::Bool(b) => format!("type boolean ({b})"),
            Value::Array(_) => "an instance of Array".to_string(),
            Value::Null => "null".to_string(),
            _ => "an instance of Object".to_string(),
        };
        return Err(format!(
            "TypeError: The \"path\" argument must be of type string. Received {received}"
        ));
    };
    for part in [&dir, "launcher.pid"] {
        if part.contains('\0') {
            return Err("TypeError: Path must be a string without null bytes".to_string());
        }
    }
    // `path.join` uses the platform separator and collapses `.`/`..`/repeated
    // separators; `join("", "x")` → `"x"`.
    #[cfg(windows)]
    let joined = if dir.is_empty() {
        "launcher.pid".to_string()
    } else {
        normalize_win_path(&format!("{dir}\\launcher.pid"))
    };
    #[cfg(not(windows))]
    let joined = if dir.is_empty() {
        "launcher.pid".to_string()
    } else {
        normalize_posix_path(&format!("{dir}/launcher.pid"))
    };
    Ok(Value::String(joined))
}

/// `path.win32.normalize` approximation used by `path.join` on Windows:
/// `\` and `/` are separators, `.`/`..` resolve, leading `\\`, `\` or `X:`
/// prefixes are preserved. UNC/share edge cases beyond the recordings are
/// UNKNOWN.
#[cfg(windows)]
fn normalize_win_path(p: &str) -> String {
    let (prefix, rest, drive_rooted) = if let Some(stripped) = p.strip_prefix("\\\\") {
        ("\\\\", stripped, false)
    } else if let Some(stripped) = p.strip_prefix('\\') {
        ("\\", stripped, false)
    } else if let Some(stripped) = p.strip_prefix('/') {
        // `/foo` is rooted on win32 too → `\foo`.
        ("\\", stripped, false)
    } else if p.len() >= 2 && p.as_bytes()[1] == b':' && p.as_bytes()[0].is_ascii_alphabetic() {
        // `C:\foo` keeps the separator after the drive letter; `C:foo` is
        // drive-relative and does not gain one.
        let (pre, r) = p.split_at(2);
        (pre, r, r.starts_with(['/', '\\']))
    } else {
        ("", p, false)
    };
    let mut out: Vec<&str> = Vec::new();
    for seg in rest.split(['/', '\\']) {
        match seg {
            "" | "." => {}
            ".." => {
                if out.last().is_some_and(|&l| l != "..") {
                    out.pop();
                } else if prefix.is_empty() {
                    out.push("..");
                }
            }
            s => out.push(s),
        }
    }
    let body = out.join("\\");
    if prefix.is_empty() {
        if body.is_empty() {
            ".".to_string()
        } else {
            body
        }
    } else if body.is_empty() {
        prefix.trim_end_matches('\\').to_string()
    } else if drive_rooted {
        format!("{prefix}\\{body}")
    } else {
        format!("{prefix}{body}")
    }
}

/// `path.join`/`path.normalize` on POSIX: collapse `//`, resolve `.` and `..`.
#[cfg(not(windows))]
fn normalize_posix_path(p: &str) -> String {
    let absolute = p.starts_with('/');
    let mut out: Vec<&str> = Vec::new();
    for seg in p.split('/') {
        match seg {
            "" | "." => {}
            ".." => {
                if out.last().is_some_and(|&l| l != "..") {
                    out.pop();
                } else if !absolute {
                    out.push("..");
                }
            }
            s => out.push(s),
        }
    }
    let joined = out.join("/");
    if absolute {
        if joined.is_empty() {
            "/".to_string()
        } else {
            format!("/{joined}")
        }
    } else if joined.is_empty() {
        ".".to_string()
    } else {
        joined
    }
}

/// Port of `readPidRecord` (`src/cli/utils/launcherProcess.js:39`) — js_only:
/// `fs.readFileSync` + `JSON.parse`.
pub fn read_pid_record(_file: serde_json::Value) -> Result<Option<serde_json::Value>, String> {
    Err("js_only: readPidRecord reads the pid file (fs) — stays JS".to_string())
}

/// Port of `isPidAlive` (`src/cli/utils/launcherProcess.js:63`) — js_only:
/// `process.kill(pid, 0)`.
pub fn is_pid_alive(
    _pid: serde_json::Value,
    _arg1: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Err("js_only: isPidAlive calls process.kill — stays JS".to_string())
}

/// Port of `processMatchesExe` (`src/cli/utils/launcherProcess.js:100`) —
/// js_only: `execFileSync tasklist/ps` + `fs.readlinkSync`.
pub fn process_matches_exe(
    _pid: serde_json::Value,
    _exe: serde_json::Value,
) -> Result<serde_json::Value, String> {
    Err("js_only: processMatchesExe shells out to tasklist/ps — stays JS".to_string())
}

/// Port of `stopRecordedInstance` (`src/cli/utils/launcherProcess.js:126`) —
/// js_only: orchestrates process.kill/taskkill through injected defaults; the
/// options object's function values cannot cross the bridge.
pub fn stop_recorded_instance(
    _record: serde_json::Value,
    _arg1: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Err("js_only: stopRecordedInstance kills processes — stays JS".to_string())
}

/// Port of `isPortInUse` (`src/cli/utils/launcherProcess.js:145`) — js_only:
/// `net.connect` TCP probe.
pub fn is_port_in_use(
    _port: serde_json::Value,
    _host: Option<String>,
    _timeout_ms: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Err("js_only: isPortInUse opens a TCP socket — stays JS".to_string())
}

/// Port of `waitForPortFree` (`src/cli/utils/launcherProcess.js:167`) — js_only:
/// `pollUntil` with `setTimeout` + `isPortInUse`.
pub fn wait_for_port_free(
    _port: serde_json::Value,
    _opts: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Err("js_only: waitForPortFree polls with timers + sockets — stays JS".to_string())
}

/// Port of `waitForPidsExit` (`src/cli/utils/launcherProcess.js:171`) — js_only:
/// `pollUntil` with `setTimeout` + `isPidAlive`.
pub fn wait_for_pids_exit(
    _pids: serde_json::Value,
    _arg1: Option<serde_json::Value>,
) -> Result<serde_json::Value, String> {
    Err("js_only: waitForPidsExit polls with timers + process.kill — stays JS".to_string())
}

/// Port of `selectModelFromList` (`src/cli/utils/modelSelector.js:114`) —
/// js_only: `api.getAvailableModels`/`getProviders` + interactive `prompt`.
pub async fn select_model_from_list(
    _title: String,
    _current_value: Option<String>,
    _options: Option<serde_json::Value>,
    _stdout: &mut String,
) -> Result<Option<String>, String> {
    Err("js_only: selectModelFromList calls the api client + prompts — stays JS".to_string())
}

/// Port of `getAvailableModelsGrouped` (`src/cli/utils/modelSelector.js:66`) —
/// js_only: `api.getAvailableModels`/`getProviders` HTTP calls.
pub async fn get_available_models_grouped() -> Result<serde_json::Value, String> {
    Err("js_only: getAvailableModelsGrouped calls the api client — stays JS".to_string())
}
