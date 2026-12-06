//! The Rust port of `src/lib/db/` (root files only — `adapters/`, `helpers/`,
//! `migrations/`, `repos/` are separate units/crates).
//!
//! Everything here is SQLite/fs/env IO and stays `js_only`: the adapter
//! fallback chain (`driver.js`), path constants + `ensureDirs` (`paths.js`),
//! `runMigrationOnce`/`MigrationAborted` (`migrate.js`), all of `backup.js`,
//! `exportDb`/`importDb`/`initDb` (`index.js`), `getAppVersion` and
//! `timestampSlug` (`version.js` — clock + local-timezone dependent).
//!
//! The one pure export is `buildCreateTableSql` (`schema.js`).

#![forbid(unsafe_code)]

use serde_json::Value;

/// `v == null`: JS null or the `$undefined` wire marker.
fn is_nullish(v: &Value) -> bool {
    v.is_null() || js_bridge::js::is_undefined(v)
}

/// JS `ToString(v)` for the primitives and plain structures JSON can carry.
fn to_js_string(v: &Value) -> String {
    match v {
        Value::Null => "null".to_string(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => js_bridge::js::number_to_string(n.as_f64().unwrap_or(f64::NAN)),
        Value::String(s) => s.clone(),
        Value::Array(a) => a
            .iter()
            .map(|x| {
                if is_nullish(x) {
                    String::new()
                } else {
                    to_js_string(x)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(o) => {
            if js_bridge::js::is_undefined(v) {
                return "undefined".to_string();
            }
            if let Some(n) = js_bridge::js::as_number(v) {
                return js_bridge::js::number_to_string(n);
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return String::from_utf16_lossy(&u);
            }
            if o.len() == 1 {
                if let Some(b) = o.get("$bigint").and_then(Value::as_str) {
                    return b.to_string();
                }
                if o.contains_key("$map") {
                    return "[object Map]".to_string();
                }
                if o.contains_key("$set") {
                    return "[object Set]".to_string();
                }
                if o.contains_key("$bytes") || o.contains_key("$buffer") {
                    return "[object Uint8Array]".to_string();
                }
                if o.contains_key("$date") {
                    // Date.prototype.toString — not reproduced (edge).
                    return "[object Date]".to_string();
                }
            }
            "[object Object]".to_string()
        }
    }
}

/// JS truthiness over a wire value.
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) => true,
        Value::Object(o) => {
            if js_bridge::js::is_undefined(v) {
                return false;
            }
            if let Some(n) = js_bridge::js::as_number(v) {
                return n != 0.0 && !n.is_nan();
            }
            if let Some(u) = js_bridge::js::string_units(v) {
                return !u.is_empty();
            }
            if o.len() == 1
                && let Some(b) = o.get("$bigint").and_then(Value::as_str)
            {
                return b != "0";
            }
            true
        }
    }
}

/// Canonical array-index key: `ToString(ToUint32(s)) === s` and `< 2^32-1`.
fn array_index(s: &str) -> Option<u64> {
    if s.is_empty() || (s.len() > 1 && s.starts_with('0')) {
        return None;
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = s.parse().ok()?;
    (n < 4_294_967_295).then_some(n)
}

/// `Object.entries(v)` as (key-string, value) pairs in JS order: canonical
/// integer-index keys ascending, then remaining keys in insertion order.
/// Objects → own enumerable string keys; arrays → index keys; strings →
/// per-code-unit index keys (values are single-unit JS strings, `$utf16`
/// marked when a lone surrogate results); other primitives → `[]`.
fn js_entries(v: &Value) -> Result<Vec<(String, Value)>, String> {
    match v {
        Value::Object(o) => {
            // Wire markers stand for primitives/builtins.
            if o.len() == 1 {
                if o.contains_key("$undefined") {
                    // Object.entries(undefined) throws.
                    return Err("TypeError: Cannot convert undefined or null to object".to_string());
                }
                if let Some(u) = o.get("$utf16") {
                    // A marked string is still a string: entries are per-unit.
                    let units = u
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_u64().and_then(|n| u16::try_from(n).ok()))
                                .collect::<Vec<u16>>()
                        })
                        .unwrap_or_default();
                    return Ok(units
                        .iter()
                        .enumerate()
                        .map(|(i, &c)| (i.to_string(), js_bridge::js::utf16_string(&[c])))
                        .collect());
                }
                if o.contains_key("$bytes") || o.contains_key("$buffer") {
                    // Typed arrays / Buffer expose indexed own properties.
                    let bytes = o
                        .get(if o.contains_key("$bytes") {
                            "$bytes"
                        } else {
                            "$buffer"
                        })
                        .and_then(Value::as_array)
                        .cloned()
                        .unwrap_or_default();
                    return Ok(bytes
                        .into_iter()
                        .enumerate()
                        .map(|(i, v)| (i.to_string(), v))
                        .collect());
                }
                if o.contains_key("$num")
                    || o.contains_key("$date")
                    || o.contains_key("$bigint")
                    || o.contains_key("$map")
                    || o.contains_key("$set")
                {
                    return Ok(Vec::new());
                }
            }
            let mut indexed: Vec<(u64, String, Value)> = Vec::new();
            let mut rest: Vec<(String, Value)> = Vec::new();
            for (k, val) in o {
                match array_index(k) {
                    Some(n) => indexed.push((n, k.clone(), val.clone())),
                    None => rest.push((k.clone(), val.clone())),
                }
            }
            indexed.sort_by_key(|(n, _, _)| *n);
            Ok(indexed
                .into_iter()
                .map(|(_, k, v)| (k, v))
                .chain(rest)
                .collect())
        }
        Value::Array(a) => Ok(a
            .iter()
            .enumerate()
            .map(|(i, v)| (i.to_string(), v.clone()))
            .collect()),
        Value::String(s) => {
            // Object.entries iterates string *indices* = UTF-16 code units.
            let units: Vec<u16> = s.encode_utf16().collect();
            Ok(units
                .iter()
                .enumerate()
                .map(|(i, &u)| (i.to_string(), js_bridge::js::utf16_string(&[u])))
                .collect())
        }
        Value::Null => Err("TypeError: Cannot convert undefined or null to object".to_string()),
        v if js_bridge::js::is_undefined(v) => {
            Err("TypeError: Cannot convert undefined or null to object".to_string())
        }
        _ => Ok(Vec::new()), // numbers, bools → no own enumerable keys
    }
}

/// Port of `buildCreateTableSql` (`src/lib/db/schema.js:161`).
///
/// ```js
/// const cols = Object.entries(def.columns).map(([k, v]) => `${k} ${v}`);
/// if (def.primaryKey) cols.push(def.primaryKey);
/// return `CREATE TABLE IF NOT EXISTS ${name} (${cols.join(", ")})`;
/// ```
pub fn build_create_table_sql(
    name: serde_json::Value,
    def: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // `def.columns` — nullish def throws reading 'columns'; primitive def
    // yields undefined → Object.entries throws "Cannot convert ... to object".
    let columns = match &def {
        Value::Null => {
            return Err(
                "TypeError: Cannot read properties of null (reading 'columns')".to_string(),
            );
        }
        v if js_bridge::js::is_undefined(v) => {
            return Err(
                "TypeError: Cannot read properties of undefined (reading 'columns')".to_string(),
            );
        }
        Value::Object(o) => {
            if o.len() == 1
                && (o.contains_key("$undefined")
                    || o.contains_key("$num")
                    || o.contains_key("$utf16")
                    || o.contains_key("$date")
                    || o.contains_key("$bigint")
                    || o.contains_key("$map")
                    || o.contains_key("$set")
                    || o.contains_key("$bytes")
                    || o.contains_key("$buffer"))
            {
                // Marker = primitive/builtin: `.columns` reads undefined.
                None
            } else {
                Some(
                    o.get("columns")
                        .cloned()
                        .unwrap_or_else(js_bridge::js::undefined),
                )
            }
        }
        _ => Some(js_bridge::js::undefined()), // primitives: no 'columns' prop
    };
    let columns = columns.unwrap_or_else(js_bridge::js::undefined);

    let mut cols: Vec<String> = Vec::new();
    for (k, v) in js_entries(&columns)? {
        cols.push(format!("{} {}", k, to_js_string(&v)));
    }

    // `if (def.primaryKey)` — truthy check, then join() ToString's it.
    let primary_key = match &def {
        Value::Object(o)
            if !(o.len() == 1
                && (o.contains_key("$undefined")
                    || o.contains_key("$num")
                    || o.contains_key("$utf16")
                    || o.contains_key("$date")
                    || o.contains_key("$bigint")
                    || o.contains_key("$map")
                    || o.contains_key("$set")
                    || o.contains_key("$bytes")
                    || o.contains_key("$buffer"))) =>
        {
            o.get("primaryKey")
                .cloned()
                .unwrap_or_else(js_bridge::js::undefined)
        }
        _ => js_bridge::js::undefined(),
    };
    if js_truthy(&primary_key) {
        cols.push(to_js_string(&primary_key));
    }

    Ok(Value::String(format!(
        "CREATE TABLE IF NOT EXISTS {} ({})",
        to_js_string(&name),
        cols.join(", ")
    )))
}
