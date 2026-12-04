//! Qoder context-tier resolution — real-Rust port of the sync exports
//! of 9router `open-sse/shared/qoder/contextTier.js`, migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior: the JS
//! adapter at `js/9router/open-sse/shared/qoder/contextTier.js` (the
//! in-place `applyQoderContextTier` mutator stays JS-side and is not
//! part of this crate).
//!
//! Semantics, mirroring the recorded JS original:
//! - [`parse_tier_token_count`] — numbers floor when finite & > 0;
//!   strings match `(?i)^([0-9]+(\.[0-9]+)?)\s*([KM])?$` with K=1e3,
//!   M=1e6 multipliers; everything else → 0.
//! - [`get_qoder_context_tiers`] reads `modelConfig.context_config ??
//!   contextConfig` (must be an array), maps each truthy
//!   object/array entry's first non-nullish token-count field
//!   (`tokenCount`, `token_count`, `max_input_tokens`,
//!   `maxInputTokens`, `contextLength`, `context_length`) through
//!   [`parse_tier_token_count`], dedupes by count (later entries
//!   overwrite `name`, `isDefault` ORs), names each tier from the
//!   first non-nullish of `name`/`label`/`display_name`/`displayName`/
//!   `key`/`id` (non-blank string) else `"<n>K"`/`"<n>M"`/`"<n>"`, and
//!   returns tiers sorted ascending by `tokenCount`.
//! - [`estimate_qoder_prompt_tokens`] destructures
//!   `{ system, messages, tools }` (a `null` prompt raises the JS
//!   destructuring TypeError; primitives yield `undefined` props),
//!   defaults falsy `system`→`""` and falsy `messages`/`tools`→`[]`,
//!   JSON-stringifies (dropping `undefined` members), and estimates
//!   `ceil(cjk_units + other_units / 4)` over UTF-16 code units.
//! - [`resolve_qoder_context_tier`] returns `Some` when a tier upgrade
//!   is needed: `preference` `"max"`/`"default"`/a named tier force a
//!   pick; `"auto"` (or an unmatched name) estimates prompt tokens,
//!   applies `headroom` (default 0.15), and picks the first tier that
//!   fits `need` above the current limit, else the largest — `None`
//!   when no upgrade is required or the chosen tier doesn't grow the
//!   limit.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (239 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Plain-JSON domain.** Wire-marker objects (`{"$undefined":…}`,
//!   `{"$num":…}`, `{"$utf16":…}`, `{"$bytes":…}`, `{"$map":…}`,
//!   `{"$set":…}`, `{"$date":…}`, `{"$aliasproto":…}`) are a
//!   rust-anything transport artifact; the typed API treats them as
//!   ordinary objects. Recorded cases containing markers are skipped
//!   and counted.
//! - **`undefined` members** model as absent object keys / `None`.
//!   `JSON.stringify` dropping `undefined` object members is
//!   reproduced because the typed domain has no `undefined` value.
//! - **`options: null`** raises a JS TypeError only when tiers exist
//!   (the options object is read *after* the empty-tiers early
//!   return); `Option::None` models `undefined`/absent. Recorded
//!   `null`-options cases are handled in the replay: empty-tiers →
//!   replayed as `None`, non-empty → skipped (unrepresentable error).
//! - **`preference`** keeps the JS `String(v ?? "")` coercion over
//!   plain JSON (`Option<&Value>`); **`headroom`** is `Option<f64>`
//!   (JS requires `typeof === "number"` — any non-number, including
//!   numeric strings, falls back to 0.15; unrepresentable → same
//!   default).
//! - **Prompt `system`/`messages`/`tools`** keep their JSON values —
//!   non-string `system` and non-array `messages`/`tools` are
//!   serialized verbatim like `JSON.stringify` does.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/open-sse/shared/qoder/contextTier.js` keep working
//! during the JS→Rust transition. The scaffold is slated for deletion
//! — see the feature comment in `Cargo.toml`.

// The real API above is `unsafe`-free. The `napi-compat` transition
// module retains the scaffold's `unsafe` buffer access, so the crate
// cannot carry `#![forbid(unsafe_code)]` until that feature is deleted.

use regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::HashMap;
use std::sync::LazyLock;

static RE_TIER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^([0-9]+(?:\.[0-9]+)?)\s*([KM])?$").unwrap());
static RE_WS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s+").unwrap());

const HEADROOM_DEFAULT: f64 = 0.15;

// ---- JS-semantics helpers (plain JSON only) --------------------------------

/// JS truthiness for plain JSON values.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// Property read for `?.`/member access: primitives yield `None`.
fn prop<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key),
        _ => None,
    }
}

/// Property read for `??` chains: null AND undefined are nullish.
fn prop_nullish<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    match v {
        Value::Object(m) => m.get(key).filter(|x| !x.is_null()),
        _ => None,
    }
}

/// First non-nullish of the named props (`a ?? b ?? c ?? …`).
fn first_nullish<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    for k in keys {
        if let Some(p) = prop_nullish(v, k) {
            return Some(p);
        }
    }
    None
}

/// `String(v)` for plain JSON (object-key/toString coercion).
fn js_to_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if x.is_null() {
                    String::new()
                } else {
                    js_to_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".to_string(),
    }
}

// ---- public types -------------------------------------------------------------

/// One context tier — the JS `{ name, tokenCount, isDefault }` shape.
#[derive(Debug, Clone, PartialEq)]
pub struct ContextTier {
    pub name: String,
    pub token_count: i64,
    pub is_default: bool,
}

impl ContextTier {
    /// The JS-shaped tier object (key order matches the original).
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("name".into(), Value::String(self.name.clone()));
        m.insert("tokenCount".into(), Value::from(self.token_count));
        m.insert("isDefault".into(), Value::Bool(self.is_default));
        Value::Object(m)
    }
}

/// The `options` argument of [`resolve_qoder_context_tier`].
#[derive(Debug, Default, Clone, Copy)]
pub struct TierOptions<'a> {
    /// `options.preference` — coerced via JS `String(v ?? "")`.
    pub preference: Option<&'a Value>,
    /// `options.headroom` — used only when it is a JSON number.
    pub headroom: Option<f64>,
}

/// The resolution result of [`resolve_qoder_context_tier`] — the JS
/// `{ tier, estimatedTokens, reason }` shape.
#[derive(Debug, Clone, PartialEq)]
pub struct TierResolution {
    pub tier: ContextTier,
    pub estimated_tokens: f64,
    pub reason: String,
}

impl TierResolution {
    /// The JS-shaped result object.
    pub fn to_value(&self) -> Value {
        let mut m = Map::new();
        m.insert("tier".into(), self.tier.to_value());
        m.insert(
            "estimatedTokens".into(),
            serde_json::Number::from_f64(self.estimated_tokens)
                .map_or(Value::Null, Value::Number),
        );
        m.insert("reason".into(), Value::String(self.reason.clone()));
        Value::Object(m)
    }
}

// ---- exports ------------------------------------------------------------------

/// `parseTierTokenCount(value)` → token count as `f64`
/// (integer-valued; JS `0` on failure).
pub fn parse_tier_token_count(value: &Value) -> f64 {
    match value {
        Value::Number(n) => {
            let f = n.as_f64().unwrap_or(f64::NAN);
            if f.is_finite() && f > 0.0 {
                f.floor()
            } else {
                0.0
            }
        }
        Value::String(s) => {
            let up = s.trim().to_uppercase();
            match RE_TIER.captures(&up) {
                Some(caps) => {
                    let num: f64 = caps[1].parse().unwrap_or(f64::NAN);
                    let mult = match caps.get(2).map(|m| m.as_str()) {
                        Some("K") => 1_000.0,
                        Some("M") => 1_000_000.0,
                        _ => 1.0,
                    };
                    let n = num * mult;
                    if n.is_finite() && n > 0.0 {
                        n.floor()
                    } else {
                        0.0
                    }
                }
                None => 0.0,
            }
        }
        _ => 0.0,
    }
}

fn tier_name(entry: &Value, token_count: i64) -> String {
    // `entry.name ?? entry.label ?? ... ?? entry.id` — first non-nullish.
    let raw = first_nullish(
        entry,
        &["name", "label", "display_name", "displayName", "key", "id"],
    );
    if let Some(Value::String(s)) = raw {
        let t = s.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    const K: i64 = 1_000;
    const M: i64 = 1_000_000;
    if token_count >= M && token_count % M == 0 {
        return format!("{}M", token_count / M);
    }
    if token_count >= K && token_count % K == 0 {
        return format!("{}K", token_count / K);
    }
    token_count.to_string()
}

/// `getQoderContextTiers(modelConfig)` — tiers sorted ascending by
/// `tokenCount`; empty when `context_config`/`contextConfig` is absent
/// or not an array.
pub fn get_qoder_context_tiers(model_config: &Value) -> Vec<ContextTier> {
    let list = first_nullish(model_config, &["context_config", "contextConfig"]);
    let Some(Value::Array(entries)) = list else {
        return Vec::new();
    };
    // Map<tokenCount, tier> preserving insertion order; later entries
    // overwrite `name` but OR `isDefault`.
    let mut order: Vec<i64> = Vec::new();
    let mut by_count: HashMap<i64, (String, bool)> = HashMap::new();
    for entry in entries {
        // `!entry || typeof entry !== "object"` → skip (arrays pass
        // typeof object in JS).
        let is_obj_like = matches!(entry, Value::Object(_) | Value::Array(_));
        if !js_truthy(entry) || !is_obj_like {
            continue;
        }
        let tc_val = first_nullish(
            entry,
            &[
                "tokenCount",
                "token_count",
                "max_input_tokens",
                "maxInputTokens",
                "contextLength",
                "context_length",
            ],
        )
        .cloned()
        .unwrap_or(Value::Null);
        let tc_num = parse_tier_token_count(&tc_val);
        let token_count = tc_num as i64;
        if token_count == 0 {
            continue;
        }
        let is_default = prop(entry, "isDefault") == Some(&Value::Bool(true))
            || prop(entry, "is_default") == Some(&Value::Bool(true))
            || prop(entry, "default") == Some(&Value::Bool(true));
        let name = tier_name(entry, token_count);
        match by_count.get_mut(&token_count) {
            Some(slot) => {
                slot.0 = name;
                slot.1 = slot.1 || is_default;
            }
            None => {
                order.push(token_count);
                by_count.insert(token_count, (name, is_default));
            }
        }
    }
    order.sort_unstable();
    order
        .into_iter()
        .map(|tc| {
            let (name, is_default) = by_count.get(&tc).cloned().unwrap_or_default();
            ContextTier {
                name,
                token_count: tc,
                is_default,
            }
        })
        .collect()
}

fn is_cjk_unit(u: u16) -> bool {
    matches!(
        u,
        0x1100..=0x11ff | 0x2e80..=0x9fff | 0xac00..=0xd7af | 0xf900..=0xfaff | 0xff00..=0xffef
    )
}

/// `estimateQoderPromptTokens(prompt)` — `Err` carries the JS
/// destructuring TypeError message for a `null` prompt.
pub fn estimate_qoder_prompt_tokens(prompt: &Value) -> Result<f64, String> {
    // `{ system, messages, tools } = {}` — primitives destructure to
    // undefined props; `null` throws.
    if prompt.is_null() {
        return Err("Cannot destructure property 'system' of 'null' as it is null.".to_string());
    }
    let get = |k: &str| -> Value {
        match prompt {
            Value::Object(_) => prop(prompt, k).cloned().unwrap_or(Value::Null),
            _ => Value::Null,
        }
    };
    let system = {
        let v = get("system");
        // `system || ""` — falsy → "". Absent key → Null → falsy.
        if js_truthy(&v) {
            v
        } else {
            json!("")
        }
    };
    let messages = {
        let v = get("messages");
        if js_truthy(&v) {
            v
        } else {
            json!([])
        }
    };
    let tools = {
        let v = get("tools");
        if js_truthy(&v) {
            v
        } else {
            json!([])
        }
    };
    let obj = json!({"system": system, "messages": messages, "tools": tools});
    // The typed domain has no `undefined`, so `JSON.stringify` needs
    // no stripping — absent members simply aren't present.
    let text = serde_json::to_string(&obj).unwrap_or_default();
    // JS `.length` and the CJK regex both operate on UTF-16 code units.
    let units: Vec<u16> = text.encode_utf16().collect();
    let cjk = units.iter().filter(|&&u| is_cjk_unit(u)).count();
    let est = (cjk as f64 + (units.len() - cjk) as f64 / 4.0).ceil();
    Ok(est)
}

fn find_named_tier(tiers: &[ContextTier], name: &str) -> Option<usize> {
    let wanted_up = name.to_uppercase();
    let wanted = RE_WS.replace_all(&wanted_up, "");
    // parseTierTokenCount(wanted).
    let as_count = parse_tier_token_count(&Value::String(wanted.clone().into()));
    for (i, t) in tiers.iter().enumerate() {
        let t_name_up = t.name.to_uppercase();
        let t_name_norm = RE_WS.replace_all(&t_name_up, "");
        if t_name_norm == wanted || (as_count != 0.0 && t.token_count as f64 == as_count) {
            return Some(i);
        }
    }
    None
}

/// `resolveQoderContextTier(modelConfig, prompt, options)` —
/// `Ok(None)` when no upgrade is needed (JS `null`); `Err` carries the
/// JS TypeError message for a `null` prompt or `null` options (only
/// reachable when tiers exist — callers pass `Option::None` for the
/// JS `undefined` default).
pub fn resolve_qoder_context_tier(
    model_config: &Value,
    prompt: &Value,
    options: Option<&TierOptions>,
) -> Result<Option<TierResolution>, String> {
    let tiers = get_qoder_context_tiers(model_config);
    if tiers.is_empty() {
        return Ok(None);
    }
    // JS reads `options.preference` here — `null` options would throw;
    // the typed `Option` cannot express `null` (documented divergence).
    let empty = TierOptions::default();
    let options = options.unwrap_or(&empty);

    // normalizeMode: String(preference ?? "") trim → "auto" when blank.
    let raw = match options.preference {
        None | Some(Value::Null) => String::new(),
        Some(v) => js_to_string(v),
    };
    let trimmed = raw.trim();
    let mode = if trimmed.is_empty() {
        "auto".to_string()
    } else {
        trimmed.to_string()
    };

    let largest_idx = tiers.len() - 1;
    let default_idx = tiers
        .iter()
        .position(|t| t.is_default)
        .unwrap_or(0);
    let estimated_tokens = estimate_qoder_prompt_tokens(prompt)?;
    let headroom = options.headroom.unwrap_or(HEADROOM_DEFAULT);
    let need = (estimated_tokens * (1.0 + headroom)).ceil();

    let mode_lower = mode.to_lowercase();
    let mut reason: Option<String> = None;
    let mut tier_idx: Option<usize> = None;
    if mode_lower == "max" {
        tier_idx = Some(largest_idx);
        reason = Some("forced:max".to_string());
    } else if mode_lower == "default" {
        tier_idx = Some(default_idx);
        reason = Some("forced:default".to_string());
    } else if mode_lower != "auto"
        && let Some(named) = find_named_tier(&tiers, &mode)
    {
        let n_name = tiers[named].name.clone();
        tier_idx = Some(named);
        reason = Some(format!("forced:{n_name}"));
    }
    if reason.is_none() {
        // auto path
        let absent = Value::Null;
        let current_max = parse_tier_token_count(
            first_nullish(model_config, &["max_input_tokens", "maxInputTokens"])
                .unwrap_or(&absent),
        );
        let default_count = tiers[default_idx].token_count as f64;
        let current_limit = if current_max != 0.0 {
            current_max
        } else {
            default_count
        };
        // `need <= currentLimit` — NaN need → false → continue.
        if need <= current_limit {
            return Ok(None);
        }
        let fits = tiers.iter().position(|t| {
            let tc = t.token_count as f64;
            tc >= need && tc > current_limit
        });
        let chosen_idx = fits.unwrap_or(largest_idx);
        let chosen_count = tiers[chosen_idx].token_count as f64;
        if chosen_count <= current_limit {
            return Ok(None);
        }
        tier_idx = Some(chosen_idx);
        reason = Some(if fits.is_some() {
            "auto:fits".to_string()
        } else {
            "auto:largest".to_string()
        });
    }
    let idx = tier_idx.unwrap_or(default_idx);
    Ok(Some(TierResolution {
        tier: tiers[idx].clone(),
        estimated_tokens,
        reason: reason.unwrap_or_default(),
    }))
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
