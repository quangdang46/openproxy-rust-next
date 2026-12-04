//! TTS provider helpers — `parseModelVoice`, `getTtsAdapter`,
//! `fetchGeminiVoices`.
//!
//! Real-Rust port of `open-sse/handlers/ttsProviders/`
//! (`_base.js:30`, `index.js:29`, `gemini.js:126`), migrated off the
//! rust-anything JS-semantics scaffold. Everything else in the unit
//! needs `fetch`, `Response`, `node:buffer`, dynamic `import()` or
//! host processes and stays JS-side (see `port.rs` / `rust-anything.json`
//! `js_only`).
//!
//! API boundary:
//! - `parse_model_voice` takes `model: &str` plus optional defaults and
//!   a `&[&str]` known-model list. JS accepts any JSON value for `model`
//!   (arrays split on `"/"` element-wise; other truthy non-strings
//!   throw) and `knownModels` elements may be `{id}` objects — those
//!   shapes are unrepresentable; see divergences.
//! - `get_tts_adapter` takes the provider key as `&str` (JS applies
//!   `ToPropertyKey`).
//! - `gemini_voices` is the pure `PREBUILT_VOICES` table despite the
//!   JS name `fetchGeminiVoices` — no network.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (251 cases) through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **`model` must be a string.** JS `model` may be an array (its own
//!   `lastIndexOf("/")`/`slice` element semantics) or a truthy
//!   non-string that throws `TypeError`; `&str` covers only strings.
//!   `""` is falsy in JS and maps to the defaults branch.
//! - **`knownModels` elements** may be `{ "id": … }` objects
//!   (`m.id || m`) and the sort key is each element's `.length`
//!   (UTF-16 units for strings); the typed API takes plain string ids.
//! - **`Object.prototype` member keys** for `get_tts_adapter`
//!   (`"toString"`, `"constructor"`, …) yield live functions in JS;
//!   `"__proto__"` yields `Object.prototype`. The typed API returns
//!   `None` for them (`INTENTIONAL_CHANGE`).
//! - **UTF-16 slicing.** `model.slice(...)` operates on UTF-16 code
//!   units; the typed API reproduces that via `encode_utf16`, but a
//!   slice landing inside a surrogate pair yields U+FFFD where JS
//!   yields a lone surrogate.
//! - **Wire markers** (`$undefined`, `$utf16`, `$num`, …) are
//!   unrepresentable; `None`/`&str` cover the real call shapes.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` keeps working during the
//! JS→Rust transition. Slated for deletion — see `Cargo.toml`.

// ---- parseModelVoice ---------------------------------------------------------

/// UTF-16 code-unit count of `s` (JS `String.prototype.length`).
fn utf16_len(s: &str) -> usize {
    s.encode_utf16().count()
}

/// `s.slice(start)` in UTF-16 code units (JS `String.prototype.slice`
/// with a non-negative clamped start). Lone surrogates become U+FFFD.
fn utf16_slice_from(s: &str, start_units: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let start = start_units.min(units.len());
    String::from_utf16_lossy(&units[start..])
}

/// Result of `parseModelVoice`: `{ modelId, voiceId }`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelVoice {
    pub model_id: String,
    pub voice_id: String,
}

/// Port of `parseModelVoice` (`open-sse/handlers/ttsProviders/_base.js:30`).
///
/// Semantics for a string `model`:
/// 1. Falsy `model` (`""` in `&str` terms) → `{ modelId: defaultModel,
///    voiceId: defaultVoice }` verbatim (`""` when the defaults are
///    `None`).
/// 2. `knownModels` (sorted by descending `.length`, i.e. UTF-16 units)
///    is scanned: an exact match returns `{ modelId: id, voiceId:
///    defaultVoice }`; a `"{id}/"` prefix match returns
///    `{ modelId: id, voiceId: model.slice(id.length + 1) }`.
/// 3. Otherwise `model.lastIndexOf("/")` at index `i > 0` splits into
///    `{ modelId: before, voiceId: after }`.
/// 4. Fallback: `{ modelId: defaultModel || model, voiceId:
///    defaultVoice || model }` — empty-string defaults count as falsy.
pub fn parse_model_voice(
    model: &str,
    default_model: Option<&str>,
    default_voice: Option<&str>,
    known_models: &[&str],
) -> ModelVoice {
    // `defaultModel = ""` / `defaultVoice = ""` JS defaults.
    let dm = default_model.unwrap_or("");
    let dv = default_voice.unwrap_or("");

    // Step 1: falsy model → verbatim defaults.
    if model.is_empty() {
        return ModelVoice {
            model_id: dm.to_string(),
            voice_id: dv.to_string(),
        };
    }

    // Step 2: known models, sorted by descending UTF-16 length
    // (`.sort((a, b) => b.length - a.length)` — stable in V8).
    let mut known: Vec<&str> = known_models.iter().copied().filter(|s| !s.is_empty()).collect();
    known.sort_by_key(|s| std::cmp::Reverse(utf16_len(s)));

    let model_units: Vec<u16> = model.encode_utf16().collect();
    for id in &known {
        if model == *id {
            return ModelVoice {
                model_id: id.to_string(),
                voice_id: dv.to_string(),
            };
        }
        // `model.startsWith(`${id}/`)` — UTF-16 prefix compare.
        let prefix: Vec<u16> = format!("{id}/").encode_utf16().collect();
        if model_units.len() >= prefix.len() && model_units[..prefix.len()] == prefix[..] {
            // `model.slice(id.length + 1)` in UTF-16 units.
            return ModelVoice {
                model_id: id.to_string(),
                voice_id: utf16_slice_from(model, utf16_len(id) + 1),
            };
        }
    }

    // Step 3: lastIndexOf("/") — '/' is ASCII so a byte `rfind` gives the
    // same position; `i > 0` is the UTF-16 unit index.
    if let Some(byte_idx) = model.rfind('/') {
        let unit_idx = model[..byte_idx].encode_utf16().count();
        if unit_idx > 0 {
            let units: Vec<u16> = model.encode_utf16().collect();
            let model_id = String::from_utf16_lossy(&units[..unit_idx]);
            let voice_id = utf16_slice_from(model, unit_idx + 1);
            return ModelVoice { model_id, voice_id };
        }
    }

    // Step 4: `defaultModel || model` — empty defaults are falsy.
    let pick = |default: &str| {
        if default.is_empty() {
            model.to_string()
        } else {
            default.to_string()
        }
    };
    ModelVoice {
        model_id: pick(dm),
        voice_id: pick(dv),
    }
}

// ---- getTtsAdapter ------------------------------------------------------------

/// The `SPECIAL_ADAPTERS` keys (`open-sse/handlers/ttsProviders/index.js:17-28`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TtsAdapter {
    /// `"google-tts"` — `noAuth: true`.
    GoogleTts,
    /// `"edge-tts"` — `noAuth: true`.
    EdgeTts,
    /// `"local-device"` — `noAuth: true`.
    LocalDevice,
    /// `"elevenlabs"`.
    ElevenLabs,
    /// `"openai"`.
    OpenAi,
    /// `"openrouter"`.
    OpenRouter,
    /// `"gemini"`.
    Gemini,
    /// `"xiaomi-mimo"`.
    XiaomiMimo,
    /// `"selfhosted-tts"`.
    SelfhostedTts,
    /// `"ollama-local"`.
    OllamaLocal,
}

impl TtsAdapter {
    /// The JS adapter key (`SPECIAL_ADAPTERS` own key).
    pub fn key(self) -> &'static str {
        match self {
            Self::GoogleTts => "google-tts",
            Self::EdgeTts => "edge-tts",
            Self::LocalDevice => "local-device",
            Self::ElevenLabs => "elevenlabs",
            Self::OpenAi => "openai",
            Self::OpenRouter => "openrouter",
            Self::Gemini => "gemini",
            Self::XiaomiMimo => "xiaomi-mimo",
            Self::SelfhostedTts => "selfhosted-tts",
            Self::OllamaLocal => "ollama-local",
        }
    }

    /// Whether the JS adapter object carries `noAuth: true`
    /// (google-tts / edge-tts / local-device only).
    pub fn no_auth(self) -> bool {
        matches!(self, Self::GoogleTts | Self::EdgeTts | Self::LocalDevice)
    }
}

/// Port of `getTtsAdapter` (`open-sse/handlers/ttsProviders/index.js:29`):
/// `SPECIAL_ADAPTERS[provider] || null` — a case-sensitive own-key
/// lookup. Returns `None` where JS yields `null` (and for
/// `Object.prototype` member keys — see divergences). Every adapter
/// also exposes a `synthesize` method, which stays JS-side.
pub fn get_tts_adapter(provider: &str) -> Option<TtsAdapter> {
    Some(match provider {
        "google-tts" => TtsAdapter::GoogleTts,
        "edge-tts" => TtsAdapter::EdgeTts,
        "local-device" => TtsAdapter::LocalDevice,
        "elevenlabs" => TtsAdapter::ElevenLabs,
        "openai" => TtsAdapter::OpenAi,
        "openrouter" => TtsAdapter::OpenRouter,
        "gemini" => TtsAdapter::Gemini,
        "xiaomi-mimo" => TtsAdapter::XiaomiMimo,
        "selfhosted-tts" => TtsAdapter::SelfhostedTts,
        "ollama-local" => TtsAdapter::OllamaLocal,
        _ => return None,
    })
}

// ---- fetchGeminiVoices ---------------------------------------------------------

/// One entry of the `PREBUILT_VOICES` table (`gemini.js:93-124`) as
/// returned by `fetchGeminiVoices` (`gemini.js:126`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GeminiVoice {
    pub voice_id: &'static str,
    pub name: &'static str,
    /// `labels.language` (`"en"` for every prebuilt voice).
    pub language: &'static str,
    /// `labels.gender` (`"Female"`/`"Male"`).
    pub gender: &'static str,
}

/// Port of `fetchGeminiVoices`: the module-local `PREBUILT_VOICES` table
/// mapped to `{ voice_id, name, labels: { language, gender } }` — pure
/// data despite the `fetch` name; no network.
pub fn gemini_voices() -> &'static [GeminiVoice] {
    // (id, lang, gender) — verbatim from PREBUILT_VOICES, gemini.js:93-124.
    const VOICES: &[GeminiVoice] = &[
        GeminiVoice { voice_id: "Zephyr", name: "Zephyr", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Puck", name: "Puck", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Charon", name: "Charon", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Kore", name: "Kore", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Fenrir", name: "Fenrir", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Leda", name: "Leda", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Orus", name: "Orus", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Aoede", name: "Aoede", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Callirrhoe", name: "Callirrhoe", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Autonoe", name: "Autonoe", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Enceladus", name: "Enceladus", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Iapetus", name: "Iapetus", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Umbriel", name: "Umbriel", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Algieba", name: "Algieba", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Despina", name: "Despina", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Erinome", name: "Erinome", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Algenib", name: "Algenib", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Rasalgethi", name: "Rasalgethi", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Laomedeia", name: "Laomedeia", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Achernar", name: "Achernar", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Alnilam", name: "Alnilam", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Schedar", name: "Schedar", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Gacrux", name: "Gacrux", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Pulcherrima", name: "Pulcherrima", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Achird", name: "Achird", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Zubenelgenubi", name: "Zubenelgenubi", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Vindemiatrix", name: "Vindemiatrix", language: "en", gender: "Female" },
        GeminiVoice { voice_id: "Sadachbia", name: "Sadachbia", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Sadaltager", name: "Sadaltager", language: "en", gender: "Male" },
        GeminiVoice { voice_id: "Sulafat", name: "Sulafat", language: "en", gender: "Female" },
    ];
    VOICES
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
pub(crate) mod wire;
