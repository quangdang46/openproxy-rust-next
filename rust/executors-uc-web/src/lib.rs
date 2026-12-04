//! Typed API for `open-sse/executors/uc-web.js` — the static UC-Web image
//! and video model catalogs.
//!
//! # Crate layout
//!
//! - The functions below are the supported, typed Rust API (default
//!   build). They delegate to `port`, the verified pure-Rust port engine
//!   (kept compiled unconditionally — no napi dependencies; see
//!   `docs/migration/real-crate-migration.md` §6a / the `web-tools`
//!   precedent).
//! - `js`/`utf16` are the wire-marker/UTF-16 helpers `port` needs.
//! - `wire` + `napi` exist only under the non-default `napi-compat`
//!   feature — the transition bridge for `index.cjs` (GOAL.md directive 4).
//!
//! # Domain notes
//!
//! The JS originals return `Object.entries(table).map(([id, spec]) =>
//! ({ id, ...spec }))` — plain JSON objects whose optional members depend
//! on the model. The typed structs mirror that: `Option` fields are absent
//! members in the JS object (`aspects` is always present, possibly `[]`,
//! in the image table; video rows omit `aspects`/`resolutions`/`seconds`
//! entirely for models that don't support them).
//!
//! `UcWebExecutor` (cookie minting, signed URLs, polling — all IO) stays
//! JS-side (`js_only` in `rust-anything.json`).

use serde_json::{Map, Value};

pub mod js;
pub mod port;
pub mod utf16;

#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// Decode a JS string-ish value (plain or `$utf16` marker) lossily.
fn js_string(v: &Value) -> String {
    crate::js::string_units(v)
        .map(|u| String::from_utf16_lossy(&u))
        .unwrap_or_default()
}

fn js_string_vec(v: Option<&Value>) -> Option<Vec<String>> {
    v?.as_array().map(|items| {
        items
            .iter()
            .map(|x| {
                crate::js::string_units(x)
                    .map(|u| String::from_utf16_lossy(&u))
                    .unwrap_or_default()
            })
            .collect()
    })
}

/// One row of `listUcImageModels()` — `{ id, ...spec }` for the UC-Web
/// image catalog (`seedream-*`, `nano-banana*`, `gpt-image*`, `wan-*`,
/// `flux-*`, …).
#[derive(Clone, Debug, PartialEq)]
pub struct UcImageModel {
    /// Catalog key (`"seedream-v5"`, `"1.0"`, …) — the upstream model id.
    pub id: String,
    /// Display name (`"Seedream v5"`, …).
    pub name: String,
    /// Alternate upstream id when it differs from `id`
    /// (e.g. `"wan-2.6-image"` → `"wan-2.6"`).
    pub upstream: Option<String>,
    /// Supported aspect ratios (`"1:1"`, `"16:9"`, …); always present,
    /// possibly empty.
    pub aspects: Vec<String>,
    /// Supported output resolutions (`"1k"`, `"2k"`, `"4k"`, `"8k"`).
    pub resolutions: Option<Vec<String>>,
    /// Supported quality tiers (`"medium"`, `"high"`).
    pub qualities: Option<Vec<String>>,
}

impl UcImageModel {
    /// Rebuild the JS `{ id, ...spec }` object shape.
    pub fn to_value(&self) -> Value {
        let mut o = Map::new();
        o.insert("id".into(), Value::String(self.id.clone()));
        o.insert("name".into(), Value::String(self.name.clone()));
        if let Some(u) = &self.upstream {
            o.insert("upstream".into(), Value::String(u.clone()));
        }
        o.insert(
            "aspects".into(),
            Value::Array(
                self.aspects
                    .iter()
                    .map(|a| Value::String(a.clone()))
                    .collect(),
            ),
        );
        if let Some(r) = &self.resolutions {
            o.insert(
                "resolutions".into(),
                Value::Array(r.iter().map(|x| Value::String(x.clone())).collect()),
            );
        }
        if let Some(q) = &self.qualities {
            o.insert(
                "qualities".into(),
                Value::Array(q.iter().map(|x| Value::String(x.clone())).collect()),
            );
        }
        Value::Object(o)
    }

    fn from_row(row: &Value) -> Option<Self> {
        let o = row.as_object()?;
        Some(Self {
            id: js_string(o.get("id")?),
            name: js_string(o.get("name")?),
            upstream: o.get("upstream").map(js_string),
            aspects: js_string_vec(o.get("aspects")).unwrap_or_default(),
            resolutions: js_string_vec(o.get("resolutions")),
            qualities: js_string_vec(o.get("qualities")),
        })
    }
}

/// One row of `listUcVideoModels()` — `{ id, ...spec }` for the UC-Web
/// video catalog (`default`, `turbo`, `wan-*`, `sora-*`, `seedance-*`,
/// `vidu-*`, …).
#[derive(Clone, Debug, PartialEq)]
pub struct UcVideoModel {
    /// Catalog key.
    pub id: String,
    /// Display name.
    pub name: String,
    /// Alternate upstream id when it differs from `id`.
    pub upstream: Option<String>,
    /// Text-to-video capable.
    pub t2v: Option<bool>,
    /// Image-to-video capable.
    pub i2v: Option<bool>,
    /// Generates audio.
    pub audio: Option<bool>,
    /// Supported aspect ratios (`"auto"`, `"16:9"`, …).
    pub aspects: Option<Vec<String>>,
    /// Supported resolutions (`"480p"`, `"720p"`).
    pub resolutions: Option<Vec<String>>,
    /// Supported clip lengths in seconds.
    pub seconds: Option<Vec<u64>>,
}

impl UcVideoModel {
    /// Rebuild the JS `{ id, ...spec }` object shape.
    pub fn to_value(&self) -> Value {
        let mut o = Map::new();
        o.insert("id".into(), Value::String(self.id.clone()));
        o.insert("name".into(), Value::String(self.name.clone()));
        if let Some(u) = &self.upstream {
            o.insert("upstream".into(), Value::String(u.clone()));
        }
        if let Some(b) = self.t2v {
            o.insert("t2v".into(), Value::Bool(b));
        }
        if let Some(b) = self.i2v {
            o.insert("i2v".into(), Value::Bool(b));
        }
        if let Some(a) = &self.aspects {
            o.insert(
                "aspects".into(),
                Value::Array(a.iter().map(|x| Value::String(x.clone())).collect()),
            );
        }
        if let Some(r) = &self.resolutions {
            o.insert(
                "resolutions".into(),
                Value::Array(r.iter().map(|x| Value::String(x.clone())).collect()),
            );
        }
        if let Some(s) = &self.seconds {
            o.insert(
                "seconds".into(),
                Value::Array(s.iter().map(|n| Value::from(*n)).collect()),
            );
        }
        if let Some(b) = self.audio {
            o.insert("audio".into(), Value::Bool(b));
        }
        Value::Object(o)
    }

    fn from_row(row: &Value) -> Option<Self> {
        let o = row.as_object()?;
        Some(Self {
            id: js_string(o.get("id")?),
            name: js_string(o.get("name")?),
            upstream: o.get("upstream").map(js_string),
            t2v: o.get("t2v").and_then(Value::as_bool),
            i2v: o.get("i2v").and_then(Value::as_bool),
            audio: o.get("audio").and_then(Value::as_bool),
            aspects: js_string_vec(o.get("aspects")),
            resolutions: js_string_vec(o.get("resolutions")),
            seconds: o.get("seconds").and_then(Value::as_array).map(|items| {
                items
                    .iter()
                    .filter_map(|n| {
                        crate::js::as_number(n).map(|f| f as u64)
                    })
                    .collect()
            }),
        })
    }
}

fn decode_rows<T>(value: Value, f: fn(&Value) -> Option<T>) -> Vec<T> {
    value
        .as_array()
        .map(|rows| rows.iter().filter_map(f).collect())
        .unwrap_or_default()
}

/// `listUcImageModels()` — the UC-Web image model catalog in table order.
pub fn list_uc_image_models() -> Vec<UcImageModel> {
    let out = port::list_uc_image_models().unwrap_or(Value::Null);
    decode_rows(out, UcImageModel::from_row)
}

/// `listUcVideoModels()` — the UC-Web video model catalog in table order.
pub fn list_uc_video_models() -> Vec<UcVideoModel> {
    let out = port::list_uc_video_models().unwrap_or(Value::Null);
    decode_rows(out, UcVideoModel::from_row)
}
