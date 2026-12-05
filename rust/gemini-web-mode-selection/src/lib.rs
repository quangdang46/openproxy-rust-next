//! Gemini-web model/mode selection helpers — pure exports of
//! `open-sse/executors/gemini-web/modeSelection.js`.
//!
//! Real-Rust port migrated off the rust-anything JS-semantics scaffold.
//! The page-bound selectors (`selectGeminiUiMode`, `selectGeminiModel`,
//! `selectGeminiExtendedThinking`) stay JS — they need Playwright `page`,
//! `setTimeout` polling, AbortSignal and in-page fetch/canvas.
//!
//! Semantics, mirroring the recorded JS original:
//!
//! - [`resolve_gemini_model_mode`] is `GEMINI_WEB_MODEL_MODES[modelId] ??
//!   null`. The table lookup is a plain bracket access on an object
//!   literal, so it walks the prototype chain: keys like `"toString"`,
//!   `"constructor"` or `"__proto__"` resolve to `Object.prototype`
//!   members, which JS surfaces as functions (or `Object.prototype`
//!   itself for `"__proto__"`) — never a mode descriptor. The typed API
//!   reports that case as [`GeminiModelMode::PrototypeMember`].
//! - [`describe_mode_selection_failure`] interpolates
//!   `${controlLabel}` (full JS `ToString`, which can throw a
//!   `TypeError` for objects with an own non-callable `toString`) into a
//!   fixed diagnostic message, with `REASON_DETAIL[reason] || fallback`.
//!   `reason` is `&str` because every non-string JS value either is
//!   falsy or stringifies to a key that misses the detail table — the
//!   fallback string results either way, so the coercion is
//!   unobservable.
//!
//! `control_label` stays `&serde_json::Value` because the `ToString`
//! coercion is genuinely observable (numbers, booleans, `null`, arrays
//! and plain objects all produce different label text; objects with an
//! own `toString`/`valueOf` data property throw).
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (1 089 cases) through the typed
//! API; `tests/unit.rs` covers the domain semantics.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Wire-marker objects** (`{"$undefined":…}`, `{"$num":…}`, `{"$map":…}`,
//!   `{"$regexp":…}`, …) are rust-anything wire artifacts; the typed API
//!   treats them as ordinary objects. Marker-bearing cases are skipped
//!   and counted in `tests/recorded.rs`.
//! - **Non-string `modelId`.** JS coerces via `ToPropertyKey`; the typed
//!   API takes `&str`. Every non-string coercion result misses the mode
//!   table and the prototype-member list (all ASCII identifiers), so
//!   `Missing` is the faithful answer — non-string recorded cases are
//!   skipped as unrepresentable.
//! - **Lone-surrogate strings.** JS strings may contain unpaired
//!   surrogates; `&str`/`String` cannot. No recorded case exercises
//!   them (the corpus contains no `$utf16` markers).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. They contain the JS-semantics engine and are
//! slated for deletion — see the feature comment in `Cargo.toml`.

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;

use serde_json::{Map, Value};

// ---- GEMINI_WEB_MODEL_MODES -----------------------------------------------

/// CSS selectors + expected-indicator pattern for one selectable
/// Gemini-web mode, mirroring a `GEMINI_WEB_MODEL_MODES` entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelModeDescriptor {
    /// Mode id (`"gemini-3.1-pro"`, `"gemini-3.7-flash"`,
    /// `"gemini-3.1-flash-lite"`).
    pub id: &'static str,
    /// Whether this is the default mode.
    pub is_default: bool,
    /// Selector that opens the mode menu (absent on the default mode).
    pub toggle_selector: Option<&'static str>,
    /// Selector reading the currently-active mode label.
    pub active_indicator_selector: Option<&'static str>,
    /// Pattern the indicator text must match to confirm the switch.
    pub expected_indicator_pattern: Option<IndicatorPattern>,
}

/// A JS `RegExp` expected-indicator pattern (source + flags).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndicatorPattern {
    pub source: &'static str,
    pub flags: &'static str,
}

/// Result of `GEMINI_WEB_MODEL_MODES[modelId] ?? null`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeminiModelMode {
    /// A selectable mode descriptor.
    Descriptor(ModelModeDescriptor),
    /// The key walked the prototype chain onto an `Object.prototype`
    /// member — JS yields a function (`"toString"`, `"constructor"`, …)
    /// or `Object.prototype` itself (`"__proto__"`). Never a mode.
    PrototypeMember(&'static str),
    /// Key absent from the table → JS `null`.
    Missing,
}

impl GeminiModelMode {
    /// The recorded wire shape: descriptor objects carry the
    /// `expectedIndicatorPattern` as a `{"$regexp": "/source/flags"}`
    /// marker, prototype members as `{"$function": name}` (or `{}` for
    /// `"__proto__"`, which JS surfaces as `Object.prototype`), and
    /// misses as `null`. Used by `tests/recorded.rs` and available to
    /// JS-facing callers that still speak the wire format.
    pub fn to_value(&self) -> Value {
        match self {
            GeminiModelMode::Missing => Value::Null,
            GeminiModelMode::PrototypeMember(name) => {
                if *name == "__proto__" {
                    // `Object.prototype` serializes to `{}` — it has no
                    // own enumerable properties.
                    Value::Object(Map::new())
                } else {
                    let mut o = Map::new();
                    o.insert("$function".into(), Value::String((*name).into()));
                    Value::Object(o)
                }
            }
            GeminiModelMode::Descriptor(d) => {
                let mut o = Map::new();
                o.insert("id".into(), Value::String(d.id.into()));
                o.insert("isDefault".into(), Value::Bool(d.is_default));
                if let Some(sel) = d.toggle_selector {
                    o.insert("toggleSelector".into(), Value::String(sel.into()));
                }
                if let Some(sel) = d.active_indicator_selector {
                    o.insert("activeIndicatorSelector".into(), Value::String(sel.into()));
                }
                if let Some(p) = d.expected_indicator_pattern {
                    o.insert(
                        "expectedIndicatorPattern".into(),
                        Value::Object(Map::from_iter([(
                            "$regexp".into(),
                            Value::String(format!("/{}/{}", p.source, p.flags)),
                        )])),
                    );
                }
                Value::Object(o)
            }
        }
    }
}

const TOGGLE_FLASH: &str = "[data-test-id=\"bard-mode-menu-button\"], button[aria-haspopup=\"menu\"][aria-label*=\"model\" i]";
const INDICATOR_FLASH: &str = "[data-test-id=\"bard-mode-menu-button\"] .mode-title, [data-test-id=\"bard-mode-menu-button\"]";

fn model_descriptor(id: &'static str, is_default: bool) -> ModelModeDescriptor {
    ModelModeDescriptor {
        id,
        is_default,
        toggle_selector: None,
        active_indicator_selector: None,
        expected_indicator_pattern: None,
    }
}

fn flash_descriptor(id: &'static str, source: &'static str) -> ModelModeDescriptor {
    ModelModeDescriptor {
        id,
        is_default: false,
        toggle_selector: Some(TOGGLE_FLASH),
        active_indicator_selector: Some(INDICATOR_FLASH),
        expected_indicator_pattern: Some(IndicatorPattern {
            source,
            flags: "i",
        }),
    }
}

/// `Object.prototype` member names reachable via a plain bracket lookup
/// (`GEMINI_WEB_MODEL_MODES[key]` / `REASON_DETAIL[key]` walk the
/// prototype chain). `"__proto__"` is an accessor returning
/// `Object.prototype` itself.
const PROTO_FNS: &[&str] = &[
    "constructor",
    "__defineGetter__",
    "__defineSetter__",
    "hasOwnProperty",
    "__lookupGetter__",
    "__lookupSetter__",
    "isPrototypeOf",
    "propertyIsEnumerable",
    "toString",
    "valueOf",
    "toLocaleString",
];

fn proto_member(key: &str) -> Option<&'static str> {
    if key == "__proto__" {
        Some("__proto__")
    } else {
        PROTO_FNS.iter().copied().find(|n| *n == key)
    }
}

/// `String(fn)` for a native `Object.prototype` method (V8 format).
fn proto_fn_source(name: &str) -> String {
    let fname = if name == "constructor" {
        "Object"
    } else {
        name
    };
    format!("function {fname}() {{ [native code] }}")
}

/// `resolveGeminiModelMode(modelId)` — `GEMINI_WEB_MODEL_MODES[modelId]
/// ?? null`.
///
/// `model_id` is the already-stringified lookup key: JS callers pass
/// model-id strings, and every non-string `ToPropertyKey` result misses
/// both the mode table and the prototype-member list.
pub fn resolve_gemini_model_mode(model_id: &str) -> GeminiModelMode {
    match model_id {
        "gemini-3.1-pro" => GeminiModelMode::Descriptor(model_descriptor("gemini-3.1-pro", true)),
        "gemini-3.7-flash" => GeminiModelMode::Descriptor(flash_descriptor(
            "gemini-3.7-flash",
            "\\bflash\\b(?!.*\\blite\\b)",
        )),
        "gemini-3.1-flash-lite" => GeminiModelMode::Descriptor(flash_descriptor(
            "gemini-3.1-flash-lite",
            "flash.*\\blite\\b",
        )),
        _ => match proto_member(model_id) {
            Some(name) => GeminiModelMode::PrototypeMember(name),
            None => GeminiModelMode::Missing,
        },
    }
}

// ---- describeModeSelectionFailure ------------------------------------------

const REASON_FALLBACK: &str = "the switch could not be verified";

/// `REASON_DETAIL[reason]` — own keys map to fixed strings; prototype
/// members resolve to functions / `Object.prototype` exactly like the JS
/// lookup. Returns `None` for misses.
fn reason_detail(reason: &str) -> Option<String> {
    match reason {
        "unknown_model" => {
            Some("it is not one of the advertised, selectable gweb models".into())
        }
        "control_not_found" => {
            Some("the Gemini UI control used to switch modes was not found".into())
        }
        "indicator_not_found" => {
            Some("the active-mode indicator used to confirm the switch was not found".into())
        }
        "indicator_mismatch" => {
            Some("the active-mode indicator did not confirm the switch after attempting it".into())
        }
        _ => match proto_member(reason) {
            Some("__proto__") => Some("[object Object]".into()),
            Some(name) => Some(proto_fn_source(name)),
            None => None,
        },
    }
}

/// JS `ToString` for the `${controlLabel}` template interpolation over
/// the plain-JSON domain.
///
/// Mirrors the scaffold's `template_units` minus wire markers:
/// strings pass through, numbers use V8-exact `Number::toString`
/// (`js-bridge`), booleans `"true"`/`"false"`, `null` → `"null"`,
/// arrays join `ToString` elements with `","` (`null` elements → `""`),
/// and objects go through `OrdinaryToPrimitive` hint-string: an own
/// `toString` data property is non-callable, so the lookup falls to
/// `valueOf`, which returns the object itself → V8 `TypeError`. With no
/// own `toString`, the inherited `Object.prototype.toString` yields
/// `"[object Object]"`.
fn template_to_string(v: &Value) -> Result<String, String> {
    Ok(match v {
        Value::String(s) => s.clone(),
        Value::Number(n) => n
            .as_f64()
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Array(items) => {
            let mut parts = Vec::with_capacity(items.len());
            for x in items {
                // JS `Array#toString`: null/undefined elements → "".
                if x.is_null() {
                    parts.push(String::new());
                } else {
                    parts.push(template_to_string(x)?);
                }
            }
            parts.join(",")
        }
        Value::Object(o) => {
            if o.contains_key("toString") {
                // Own `toString` is data (non-callable) → skipped;
                // `valueOf` returns `this` → not primitive → TypeError.
                return Err("Cannot convert object to primitive value".into());
            }
            "[object Object]".into()
        }
    })
}

/// `describeModeSelectionFailure(controlLabel, reason)`.
///
/// `(reason && REASON_DETAIL[reason]) || "the switch could not be
/// verified"` — a `reason` that is empty, misses the detail table, or
/// resolves to a prototype member still produces the fallback when the
/// detail lookup misses; `Err` propagates the `ToString` TypeError for
/// unstringifiable `control_label`s.
pub fn describe_mode_selection_failure(
    control_label: &Value,
    reason: &str,
) -> Result<String, String> {
    // `reason && REASON_DETAIL[reason]`: "" is the only falsy &str.
    let detail = if reason.is_empty() {
        REASON_FALLBACK.to_string()
    } else {
        reason_detail(reason).unwrap_or_else(|| REASON_FALLBACK.to_string())
    };
    // `${controlLabel}` ToString may throw before the template is built.
    let label = template_to_string(control_label)?;
    Ok(format!(
        "Model provider \"gemini-web\" could not verify that \"{label}\" is actually active in the Gemini web UI ({detail}). Rather than silently answering under a model/mode label that may not be accurate, the request was rejected with \"unsupported_control_for_provider\"."
    ))
}
