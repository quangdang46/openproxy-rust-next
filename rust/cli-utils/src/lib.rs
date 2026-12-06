//! CLI display utilities — real-Rust port, migrated off the
//! rust-anything JS-semantics scaffold. Typed API delegates to the
//! graduated `port::` implementation; `src/wire.rs` + `src/napi.rs`
//! stay behind the non-default `napi-compat` feature. `js-bridge`
//! is a plain dependency.
//!
//! Stdout helpers (`show_*`) return the text they would print
//! (the port writes into a `&mut String`; the JS original returns
//! `undefined`, recorded as `{"$undefined": true}`).
//! OS-dependent helpers (clipboard, pid/port probing) stay `js_only`
//! in the port itself and keep returning its `Err` stubs here.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! 2056-case corpus for the covered exports; `tests/unit.rs` pins
//! corpus-derived expectations.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `comboModelId(model)`.
pub fn combo_model_id(model: &Value) -> Result<Value, String> {
    port::combo_model_id(model.clone())
}

/// `showBox(title, content, width?)` -> printed text.
pub fn show_box(title: String, content: String, width: Option<f64>) -> Result<String, String> {
    let mut out = String::new();
    port::show_box(title, content, width, &mut out)?;
    Ok(out)
}

/// `showMenu(title, items, footer?)` -> printed text.
pub fn show_menu(title: String, items: Vec<String>, footer: Option<String>) -> Result<String, String> {
    let mut out = String::new();
    port::show_menu(title, items, footer, &mut out)?;
    Ok(out)
}

/// `showTable(headers, rows)` -> printed text.
pub fn show_table(headers: Vec<String>, rows: &Value) -> Result<String, String> {
    let mut out = String::new();
    port::show_table(headers, rows.clone(), &mut out)?;
    Ok(out)
}

/// `showStatus(message, type?)` -> printed text.
pub fn show_status(message: String, r#type: Option<String>) -> Result<String, String> {
    let mut out = String::new();
    port::show_status(message, r#type, &mut out)?;
    Ok(out)
}

/// `showHeader(title, subtitle)` -> printed text.
pub fn show_header(title: String, subtitle: String) -> Result<String, String> {
    let mut out = String::new();
    port::show_header(title, subtitle, &mut out)?;
    Ok(out)
}

/// `truncate(text, maxLength)`.
pub fn truncate(text: String, max_length: f64) -> Result<String, String> {
    port::truncate(text, max_length)
}

/// `maskKey(key)` -> masked UTF-16 units (JS string).
pub fn mask_key(key: String) -> Result<Vec<u16>, String> {
    port::mask_key(key)
}

/// `formatDate(date)`.
pub fn format_date(date: &Value) -> Result<String, String> {
    port::format_date(date.clone())
}

/// `formatNumber(num)`.
pub fn format_number(num: f64) -> Result<String, String> {
    port::format_number(num)
}

/// `formatBytes(bytes)`.
pub fn format_bytes(bytes: f64) -> Result<String, String> {
    port::format_bytes(bytes)
}

/// `getRelativeTime(date)`.
pub fn get_relative_time(date: &Value) -> Result<String, String> {
    port::get_relative_time(date.clone())
}

/// `getPidFilePath(dataDir)`.
pub fn get_pid_file_path(data_dir: &Value) -> Result<Value, String> {
    port::get_pid_file_path(data_dir.clone())
}
