//! Replay the rust-anything recorded corpus (`cases.jsonl`, 251 cases
//! generated against the JS original) through the typed API.
//!
//! - `parseModelVoice(model, defaultModel, defaultVoice, knownModels)`:
//!   replays only when `model` is a string, both defaults are strings
//!   or `undefined` (`{"$undefined":true}` → `None`), and every
//!   `knownModels` element is a string or `undefined`-marker-free —
//!   `{id}` objects and other shapes are unrepresentable in `&[&str]`
//!   (documented divergence). Expected `{modelId, voiceId}` compares
//!   field-wise; JS `undefined` inside results cannot occur for string
//!   inputs (defaults default to `""`).
//! - `getTtsAdapter(provider)`: string args replay; adapter objects
//!   (`{noAuth, $function}`) map to the enum variant, `null` → `None`,
//!   `{}`/`$function` proto-member results → skipped (divergence).
//! - `fetchGeminiVoices`: no args; compare against `gemini_voices()`.

use serde_json::{Value, json};
use tts_providers::{get_tts_adapter, gemini_voices, parse_model_voice, TtsAdapter};

const CASES: &str = include_str!("../cases.jsonl");

/// `{"$undefined":true}` → `None`; JSON string → `Some`; anything else
/// → unrepresentable.
fn opt_str(v: Option<&Value>) -> Option<Option<String>> {
    match v {
        None => Some(None),
        Some(Value::String(s)) => Some(Some(s.clone())),
        Some(o)
            if o.as_object()
                .is_some_and(|m| m.len() == 1 && m.contains_key("$undefined")) =>
        {
            Some(None)
        }
        _ => None,
    }
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut replayed = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();

    for line in CASES.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("case is JSON");
        let Some(fn_name) = case.get("fn").and_then(Value::as_str) else {
            skipped += 1;
            continue;
        };
        let args = case
            .get("args")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let Some(expected) = case.get("ok") else {
            skipped += 1; // recorded JS throw
            continue;
        };

        match fn_name {
            "parseModelVoice" => {
                let Some(model) = args.first().and_then(Value::as_str) else {
                    skipped += 1;
                    continue;
                };
                let (Some(dm), Some(dv)) = (opt_str(args.get(1)), opt_str(args.get(2))) else {
                    skipped += 1;
                    continue;
                };
                // knownModels: array of strings (or absent → JS `undefined`
                // default `[]`; `null` would throw — recorded as error).
                let known: Vec<String> = match args.get(3) {
                    None => Vec::new(),
                    Some(v)
                        if v.as_object().is_some_and(|m| {
                            m.len() == 1 && m.contains_key("$undefined")
                        }) =>
                    {
                        Vec::new()
                    }
                    Some(Value::Array(items)) => {
                        let mut ok = true;
                        let mut out = Vec::new();
                        for it in items {
                            match it.as_str() {
                                Some(s) => out.push(s.to_string()),
                                // `{id}` objects and other shapes are
                                // unrepresentable in `&[&str]`.
                                _ => {
                                    ok = false;
                                    break;
                                }
                            }
                        }
                        if !ok {
                            skipped += 1;
                            continue;
                        }
                        out
                    }
                    _ => {
                        skipped += 1;
                        continue;
                    }
                };
                let known_refs: Vec<&str> = known.iter().map(String::as_str).collect();
                replayed += 1;
                let got = parse_model_voice(
                    model,
                    dm.as_deref(),
                    dv.as_deref(),
                    &known_refs,
                );
                let want_model = expected.get("modelId").and_then(Value::as_str);
                let want_voice = expected.get("voiceId").and_then(Value::as_str);
                match (want_model, want_voice) {
                    (Some(wm), Some(wv))
                        if wm == got.model_id && wv == got.voice_id => {}
                    _ => mismatches.push(format!(
                        "{case}\n  got {} / {}, want {expected}",
                        got.model_id, got.voice_id
                    )),
                }
            }
            "getTtsAdapter" => {
                let Some(provider) = args.first().and_then(Value::as_str) else {
                    skipped += 1;
                    continue;
                };
                replayed += 1;
                let got = get_tts_adapter(provider);
                if expected.is_null() {
                    if got.is_some() {
                        mismatches.push(format!("{case}\n  got {got:?}, want null"));
                    }
                    continue;
                }
                let Value::Object(o) = expected else {
                    skipped += 1;
                    replayed -= 1;
                    continue;
                };
                if o.is_empty() || o.len() == 1 && o.contains_key("$function") {
                    // `__proto__` → {} and Object.prototype members →
                    // $function: documented divergence (typed → None).
                    skipped += 1;
                    replayed -= 1;
                    continue;
                }
                // Adapter object → the matching enum variant.
                let want = match provider {
                    "google-tts" => Some(TtsAdapter::GoogleTts),
                    "edge-tts" => Some(TtsAdapter::EdgeTts),
                    "local-device" => Some(TtsAdapter::LocalDevice),
                    "elevenlabs" => Some(TtsAdapter::ElevenLabs),
                    "openai" => Some(TtsAdapter::OpenAi),
                    "openrouter" => Some(TtsAdapter::OpenRouter),
                    "gemini" => Some(TtsAdapter::Gemini),
                    "xiaomi-mimo" => Some(TtsAdapter::XiaomiMimo),
                    "selfhosted-tts" => Some(TtsAdapter::SelfhostedTts),
                    "ollama-local" => Some(TtsAdapter::OllamaLocal),
                    _ => None,
                };
                // Check noAuth flag parity too.
                let want_noauth = o.get("noAuth").and_then(Value::as_bool).unwrap_or(false);
                let got_noauth = got.is_some_and(|a| a.no_auth());
                if got != want || got_noauth != want_noauth {
                    mismatches.push(format!(
                        "{case}\n  got {got:?} (noAuth={got_noauth}), want {want:?} (noAuth={want_noauth})"
                    ));
                }
            }
            "fetchGeminiVoices" => {
                replayed += 1;
                let got: Vec<Value> = gemini_voices()
                    .iter()
                    .map(|v| {
                        json!({
                            "voice_id": v.voice_id,
                            "name": v.name,
                            "labels": { "language": v.language, "gender": v.gender },
                        })
                    })
                    .collect();
                if Value::Array(got) != *expected {
                    mismatches.push(format!("{case}\n  voices table mismatch"));
                }
            }
            _ => skipped += 1,
        }
    }

    eprintln!("total={total} replayed={replayed} skipped={skipped}");
    assert!(
        mismatches.is_empty(),
        "{} mismatches:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );
    // The corpus is dominated by non-string `model` args (arrays,
    // objects, numbers — JS TypeError/array-slice paths) and
    // `{id}`-object `knownModels` elements; ~11 cases are representable.
    assert!(replayed >= 10, "only {replayed} cases replayed");
}
