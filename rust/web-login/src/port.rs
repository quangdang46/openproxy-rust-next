//! Pure row-selection logic ported from
//! `src/app/api/providers/web-login/route.js` (`webLoginRows`
//! filter/sort + the `existing` match, `:57-62`); session/DB IO
//! stays JS.

#![forbid(unsafe_code)]

use serde_json::Value;

/// Rows whose `providerSpecificData.authMethod === "web-login"`,
/// sorted by `updatedAt` descending (`new Date(updatedAt || 0)`).
/// ISO timestamps compare lexicographically; unparseable/missing
/// values sort as epoch 0 like JS `Date` NaN? No — `new Date(x)`
/// of garbage is Invalid Date and subtraction yields NaN, which
/// JS sort treats as 0; here those rows keep relative order via
/// the stable sort (epoch-0 bucket).
pub fn web_login_rows(connections: &[Value]) -> Vec<Value> {
    let mut rows: Vec<Value> = connections
        .iter()
        .filter(|c| {
            c.get("providerSpecificData")
                .and_then(|p| p.get("authMethod"))
                == Some(&Value::String("web-login".into()))
        })
        .cloned()
        .collect();
    rows.sort_by(|a, b| updated_key(b).cmp(&updated_key(a)));
    rows
}

fn updated_key(c: &Value) -> String {
    c.get("updatedAt")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// The `existing` match (`route.js:61`): by email when an email is
/// present, else the single row when there is exactly one.
pub fn existing_web_login_row(rows: &[Value], email: &str) -> Option<Value> {
    if !email.is_empty() {
        rows.iter()
            .find(|c| c.get("email").and_then(Value::as_str) == Some(email))
            .cloned()
    } else if rows.len() == 1 {
        Some(rows[0].clone())
    } else {
        None
    }
}

/// Duplicate rows to delete (`route.js:77`): same email as the
/// kept row, different id; empty email deletes nothing.
pub fn duplicate_web_login_rows(rows: &[Value], kept_id: &Value, email: &str) -> Vec<Value> {
    if email.is_empty() {
        return Vec::new();
    }
    rows.iter()
        .filter(|c| c.get("id") != Some(kept_id) && c.get("email").and_then(Value::as_str) == Some(email))
        .cloned()
        .collect()
}
