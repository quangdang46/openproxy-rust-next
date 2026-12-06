//! The Rust port of `rust/executors-antigravity-oracle-tmp/oracle.mjs`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

use js_bridge::js;
static IMAGE_PATTERN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"(?i)image").expect("valid regex"));

static RES_SUFFIX_PATTERN: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"(\d+)x(\d+)$").expect("valid regex"));

// ─── sanitizeFunctionName ────────────────────────────────────────────────────

/// Port of `sanitizeFunctionName` (`oracle.mjs`): falsy → `"_unknown"`;
/// truthy non-strings throw `name.replace is not a function`; the replace and
/// `substring(0, 64)` run on UTF-16 code units (JS regex sees each surrogate
/// half separately).
pub fn sanitize_function_name(name: Value) -> Result<Value, String> {
    if !js::js_truthy(&name) {
        return Ok(json!("_unknown"));
    }
    if !js::js_is_string(&name) {
        return Err("name.replace is not a function".into());
    }
    let units = js::string_units(&name).unwrap_or_default();
    // An empty string is falsy in JS (the `$utf16` marker slips past
    // `js_truthy`, so check units directly).
    if units.is_empty() {
        return Ok(json!("_unknown"));
    }
    // `name.replace(/[^a-zA-Z0-9_.:\-]/g, "_")` — per UTF-16 unit.
    let mut out: Vec<u16> = Vec::with_capacity(units.len());
    for &u in &units {
        let keep = matches!(u,
            0x30..=0x39 | 0x41..=0x5a | 0x61..=0x7a | 0x5f | 0x2e | 0x3a | 0x2d);
        out.push(if keep { u } else { 0x5f }); // '_'
    }
    // `!/^[a-zA-Z_]/.test(s)` → prepend '_'.
    let first_ok = out
        .first()
        .is_some_and(|&u| (0x41..=0x5a).contains(&u) || (0x61..=0x7a).contains(&u) || u == 0x5f);
    if !first_ok {
        out.insert(0, 0x5f);
    }
    // `s.substring(0, 64)` — UTF-16 units; keep units losslessly so lone
    // surrogates cross as a `$utf16` marker.
    let end = 64.min(out.len());
    Ok(js::utf16_string(&out[..end]))
}

// ─── stripBlacklisted ────────────────────────────────────────────────────────

const BLACKLIST: &[&str] = &[
    "output_config",
    "thinking",
    "reasoning_effort",
    "reasoning",
    "enable_thinking",
    "thinking_budget",
    "thinkingConfig",
];

/// `JSON.parse(JSON.stringify(v))` — same clone the oracle wrapper applies.
fn json_clone(v: &Value) -> Result<Value, String> {
    match js::js_stringify(v)? {
        Some(text) => serde_json::from_str(&text).map_err(|e| format!("SyntaxError: {e}")),
        None => Ok(js::undefined()),
    }
}

/// Port of `stripBlacklisted` (`oracle.mjs` wrapper): clone, delete the seven
/// blacklisted keys, return the clone.
pub fn strip_blacklisted(obj: Value) -> Result<Value, String> {
    let mut clone = if js::is_undef(&obj) {
        js::undefined()
    } else {
        json_clone(&obj)?
    };
    // `delete obj[key]` — null/undefined throw the V8 TypeError; primitives
    // box and the deletes are no-ops.
    if matches!(clone, Value::Null) || js::is_undef(&clone) {
        return Err("Cannot convert undefined or null to object".into());
    }
    if let Value::Object(o) = &mut clone {
        for key in BLACKLIST {
            o.remove(*key);
        }
    }
    Ok(clone)
}

// ─── isImageModel ────────────────────────────────────────────────────────────

/// Port of `isImageModel` (`oracle.mjs`): falsy → false; truthy →
/// `IMAGE_MODEL_PATTERNS.some(p => p.test(model))` where `test` does
/// `ToString(model)`. `/image/i` subsumes `/imagen/i` and
/// `/image-generation/i`.
pub fn is_image_model(model: Value) -> Result<Value, String> {
    if !js::js_truthy(&model) {
        return Ok(json!(false));
    }
    let s = js::js_to_string(&model);
    Ok(json!(IMAGE_PATTERN.is_match(&s)))
}

// ─── parseImageConfig ────────────────────────────────────────────────────────

/// Port of `parseImageConfig` (`oracle.mjs`).
pub fn parse_image_config(model: Value) -> Result<Value, String> {
    if matches!(model, Value::Null) {
        return Err("Cannot read properties of null (reading 'match')".into());
    }
    if js::is_undef(&model) {
        return Err("Cannot read properties of undefined (reading 'match')".into());
    }
    if !js::js_is_string(&model) {
        return Err("model.match is not a function".into());
    }
    let text = js::string_text(&model).unwrap_or_default();
    let mut aspect = "1:1".to_string();
    if let Some(caps) = RES_SUFFIX_PATTERN.captures(&text) {
        let w = js_parse_int(&caps[1]);
        let h = js_parse_int(&caps[2]);
        if w <= 16.0 && h <= 16.0 {
            aspect = format!("{}:{}", js::number_to_string(w), js::number_to_string(h));
        } else {
            let d = js_gcd(w, h);
            aspect = format!(
                "{}:{}",
                js::number_to_string(w / d),
                js::number_to_string(h / d)
            );
        }
    }
    let mut out = Map::new();
    out.insert("aspectRatio".to_string(), json!(aspect));
    Ok(Value::Object(out))
}

/// JS `parseInt(s)` — leading decimal digits → f64.
fn js_parse_int(s: &str) -> f64 {
    let digits: String = s.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse::<f64>().unwrap_or(f64::NAN)
}

/// The oracle's `gcd(a, b) => b ? gcd(b, a % b) : a` on JS numbers.
fn js_gcd(a: f64, b: f64) -> f64 {
    // JS `b ? gcd(b, a % b) : a` — falsy means 0, -0 or NaN.
    if b != 0.0 && !b.is_nan() {
        js_gcd(b, a % b)
    } else {
        a
    }
}

// ─── uuidFromSeed ────────────────────────────────────────────────────────────

/// Port of `uuidFromSeed` (`oracle.mjs`): sha256 of
/// `String(seed || "antigravity")`, first 16 bytes with v4/variant bits set,
/// dashed hex.
pub fn uuid_from_seed(seed: Value) -> Result<Value, String> {
    let s = if js::js_truthy(&seed) {
        js::js_to_string(&seed)
    } else {
        "antigravity".to_string()
    };
    let digest = Sha256::digest(s.as_bytes());
    let mut bytes = [0u8; 16];
    bytes.copy_from_slice(&digest[..16]);
    bytes[6] = (bytes[6] & 0x0f) | 0x50;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    Ok(json!(format!(
        "{}-{}-{}-{}-{}",
        &hex[0..8],
        &hex[8..12],
        &hex[12..16],
        &hex[16..20],
        &hex[20..32]
    )))
}
