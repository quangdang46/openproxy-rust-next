//! The Rust port of `src/app/api/version/`.
//!
//! `GET` stays in JS (`js_only` in rust-anything.json): it performs a network
//! fetch to the npm registry, keeps a mutable module-level cache, and returns
//! a `Response`. The pure `compareVersions` helper below is ported for future
//! use by the JS wrapper.

#![forbid(unsafe_code)]

/// Port of `compareVersions` (`src/app/api/version/route.js:33`).
///
/// Compares two dot-separated version strings numerically, component by
/// component, over the first three components. Returns 1, -1, or 0.
/// `undefined`/`NaN` components behave like JS `Number()` + comparisons:
/// `NaN > x` and `NaN < x` are both false, so the loop continues.
/// Bound as the extra native export `compareVersions` (not part of the
/// original module's public API — `route.js` keeps it private). Verified by
/// reading only; `record` cannot reach it because it is not exported.
pub fn compare_versions(a: String, b: String) -> i32 {
    let pa: Vec<f64> = a.split('.').map(js_number).collect();
    let pb: Vec<f64> = b.split('.').map(js_number).collect();
    for i in 0..3 {
        let (x, y) = (
            pa.get(i).copied().unwrap_or(f64::NAN),
            pb.get(i).copied().unwrap_or(f64::NAN),
        );
        if x > y {
            return 1;
        }
        if x < y {
            return -1;
        }
    }
    0
}

/// JS `Number(str)`: trims whitespace, empty → 0, parses a leading numeric
/// prefix like `Number.parseFloat` would NOT — `Number("1abc")` is NaN.
/// For version strings produced by semver this is plain `f64` parsing.
fn js_number(s: &str) -> f64 {
    let t = s.trim();
    if t.is_empty() {
        return 0.0;
    }
    // JS Number is case-sensitive about the infinity literals; Rust's
    // f64 parse accepts "inf"/"infinity" in any case — reject the
    // non-JS spellings (exact "Infinity"/"±Infinity" still parse below).
    let is_js_inf = matches!(t, "Infinity" | "+Infinity" | "-Infinity");
    if !is_js_inf && (t.eq_ignore_ascii_case("inf") || t.eq_ignore_ascii_case("infinity")) {
        return f64::NAN;
    }
    // Number() accepts "0x..", "1e3", "Infinity", signs; fall back to NaN.
    if let Ok(v) = t.parse::<f64>() {
        return v;
    }
    // JS Number also accepts hex integers.
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X"))
        && let Ok(v) = i64::from_str_radix(hex, 16)
    {
        return v as f64;
    }
    f64::NAN
}
