//! Hand-written typed tests for the five pure RTK log-format exports.
//! Expectations are derived from the JS originals
//! (`js/9router/open-sse/rtk/{index,headroom,pxpipe}.js`). This crate has
//! no `cases.jsonl` corpus (record was never run for `open-sse/rtk/`).

use rtk::{
    format_headroom_log, format_headroom_size_log, format_pxpipe_log, format_rtk_log,
    is_headroom_phantom_savings,
};
use serde_json::{Value, json};

// ---- formatRtkLog ------------------------------------------------------------

#[test]
fn rtk_log_null_cases() {
    for stats in [
        Value::Null,
        json!({}),
        json!({"hits": []}),
        json!({"hits": null}),
        json!({"hits": 0}),
        json!({"bytesBefore": 100, "bytesAfter": 50}), // no hits key
    ] {
        assert_eq!(format_rtk_log(&stats).unwrap(), None, "stats={stats}");
    }
}

#[test]
fn rtk_log_formats_line() {
    let stats = json!({
        "bytesBefore": 1000,
        "bytesAfter": 600,
        "hits": [{"filter": "dedupLog"}, {"filter": "dedupLog"}, {"filter": "gitDiff"}]
    });
    // saved = 400; pct = (400/1000)*100 = 40.0; filters deduped via Set.
    assert_eq!(
        format_rtk_log(&stats).unwrap(),
        Some("[RTK] saved 400B / 1000B (40.0%) via [dedupLog,gitDiff] hits=3".to_string())
    );
}

#[test]
fn rtk_log_zero_before_gives_zero_pct() {
    let stats = json!({
        "bytesBefore": 0,
        "bytesAfter": 0,
        "hits": [{"filter": "x"}]
    });
    // `stats.bytesBefore > 0` false → pct "0"; saved = 0.
    assert_eq!(
        format_rtk_log(&stats).unwrap(),
        Some("[RTK] saved 0B / 0B (0%) via [x] hits=1".to_string())
    );
}

#[test]
fn rtk_log_missing_byte_fields_coerce() {
    // bytesBefore/bytesAfter absent → undefined → NaN arithmetic:
    // saved = NaN, pct branch: undefined > 0 → false → "0".
    let stats = json!({"hits": [{"filter": "f"}]});
    let line = format_rtk_log(&stats).unwrap().unwrap();
    assert!(line.contains("hits=1"), "{line}");
    assert!(line.contains("(0%)"), "{line}");
}

#[test]
fn rtk_log_non_array_hits_is_type_error() {
    // `stats.hits` truthy, `length === 0` false, `.map` missing.
    let err = format_rtk_log(&json!({"hits": "ab"})).unwrap_err();
    assert!(err.contains("map is not a function"), "{err}");
}

#[test]
fn rtk_log_null_hit_element_is_type_error() {
    let err = format_rtk_log(&json!({"hits": [null]})).unwrap_err();
    assert!(err.contains("Cannot read properties of null"), "{err}");
}

// ---- formatHeadroomLog --------------------------------------------------------

#[test]
fn headroom_log_null_and_empty() {
    assert_eq!(format_headroom_log(&Value::Null).unwrap(), None);
    assert_eq!(format_headroom_log(&json!(0)).unwrap(), None);
    assert_eq!(format_headroom_log(&json!("")).unwrap(), None);
}

#[test]
fn headroom_log_full_line() {
    let stats = json!({
        "tokens_before": 1000,
        "tokens_after": 800,
        "tokens_saved": 200
    });
    // pct = (200/1000)*100 = 20.0
    assert_eq!(
        format_headroom_log(&stats).unwrap(),
        Some("reported token delta=200 before=1000 after=800 (20.0%)".to_string())
    );
}

#[test]
fn headroom_log_zero_before_and_falsy_after() {
    let stats = json!({"tokens_before": 0, "tokens_saved": 5});
    // before > 0 false → "0"; after falsy → no ` after=` part; .trim().
    assert_eq!(
        format_headroom_log(&stats).unwrap(),
        Some("reported token delta=5 before=0 (0%)".to_string())
    );
}

#[test]
fn headroom_log_string_numbers_coerce() {
    // JS `||` keeps truthy strings; arithmetic coerces via Number().
    let stats = json!({
        "tokens_before": "200",
        "tokens_after": "100",
        "tokens_saved": "50"
    });
    assert_eq!(
        format_headroom_log(&stats).unwrap(),
        Some("reported token delta=50 before=200 after=100 (25.0%)".to_string())
    );
}

// ---- formatHeadroomSizeLog -----------------------------------------------------

#[test]
fn headroom_size_log_empty_when_snapshots_missing() {
    for d in [
        Value::Null,
        json!({}),
        json!({"before": {"bodyBytes": 1}}), // no after
        json!({"before": null, "after": {"bodyBytes": 1}}),
    ] {
        assert_eq!(
            format_headroom_size_log(&d).unwrap(),
            Some(String::new()),
            "diagnostics={d}"
        );
    }
}

#[test]
fn headroom_size_log_full_line() {
    let d = json!({
        "before": {"bodyBytes": 1000, "messageBytes": 500, "toolSchemaBytes": 100, "toolHistoryBytes": 50},
        "after":  {"bodyBytes": 600,  "messageBytes": 400, "toolSchemaBytes": 80,  "toolHistoryBytes": 40}
    });
    // effective = ((1000-600)/1000)*100 = 40.0
    assert_eq!(
        format_headroom_size_log(&d).unwrap(),
        Some(
            "body=1000B→600B messages=500B→400B tools=100B→80B toolHistory=50B→40B effective=40.0%"
                .to_string()
        )
    );
}

#[test]
fn headroom_size_log_zero_body_bytes() {
    let d = json!({
        "before": {"bodyBytes": 0, "messageBytes": 10},
        "after":  {"bodyBytes": 5,  "messageBytes": 8}
    });
    assert!(
        format_headroom_size_log(&d)
            .unwrap()
            .unwrap()
            .ends_with("effective=0.0%"),
        "{}",
        format_headroom_size_log(&d).unwrap().unwrap()
    );
}

// ---- isHeadroomPhantomSavings ---------------------------------------------------

fn diag(before_body: f64, after_body: f64, before_msg: f64, after_msg: f64) -> Value {
    json!({
        "before": {"bodyBytes": before_body, "messageBytes": before_msg},
        "after":  {"bodyBytes": after_body,  "messageBytes": after_msg}
    })
}

#[test]
fn phantom_savings_requires_positive_saved() {
    let stats = json!({"tokens_saved": 0});
    assert!(
        !is_headroom_phantom_savings(&stats, &diag(1000.0, 900.0, 500.0, 450.0), None).unwrap()
    );
    let stats = json!({"tokens_saved": -3});
    assert!(
        !is_headroom_phantom_savings(&stats, &diag(1000.0, 900.0, 500.0, 450.0), None).unwrap()
    );
    let stats = json!({});
    assert!(
        !is_headroom_phantom_savings(&stats, &diag(1000.0, 900.0, 500.0, 450.0), None).unwrap()
    );
    let stats = Value::Null;
    assert!(
        !is_headroom_phantom_savings(&stats, &diag(1000.0, 900.0, 500.0, 450.0), None).unwrap()
    );
}

#[test]
fn phantom_savings_true_when_bytes_barely_shrank() {
    // tokens_saved > 0; after >= before * 0.95 for both keys (≤5% shrink).
    let stats = json!({"tokens_saved": 42});
    // body: 1000→960 (4%); messages: 500→490 (2%) → phantom.
    assert!(is_headroom_phantom_savings(&stats, &diag(1000.0, 960.0, 500.0, 490.0), None).unwrap());
}

#[test]
fn phantom_savings_false_when_bytes_shrank() {
    let stats = json!({"tokens_saved": 42});
    // body shrank 20% → after(800) < 1000*0.95(950) → false.
    assert!(
        !is_headroom_phantom_savings(&stats, &diag(1000.0, 800.0, 500.0, 490.0), None).unwrap()
    );
    // missing diagnostics → before/after read as 0 → false.
    assert!(!is_headroom_phantom_savings(&stats, &Value::Null, None).unwrap());
}

#[test]
fn phantom_savings_min_shrink_ratio_param() {
    let stats = json!({"tokens_saved": 10});
    // after = 700: vs default 0.05 → 700 < 950 → false; vs 0.5 → 700 >= 500 → true
    // (messages 500→450: 450 >= 250 ok).
    let d = diag(1000.0, 700.0, 500.0, 450.0);
    assert!(!is_headroom_phantom_savings(&stats, &d, None).unwrap());
    assert!(is_headroom_phantom_savings(&stats, &d, Some(&json!(0.5))).unwrap());
    // JS null → Number(null) = 0 → threshold before*1 → after < before → false.
    assert!(!is_headroom_phantom_savings(&stats, &d, Some(&Value::Null)).unwrap());
}

// ---- formatPxpipeLog ------------------------------------------------------------

#[test]
fn pxpipe_log_null_cases() {
    assert_eq!(format_pxpipe_log(&Value::Null).unwrap(), None);
    assert_eq!(format_pxpipe_log(&json!({})).unwrap(), None);
    assert_eq!(format_pxpipe_log(&json!({"applied": false})).unwrap(), None);
    assert_eq!(format_pxpipe_log(&json!({"applied": 0})).unwrap(), None);
}

#[test]
fn pxpipe_log_full_line() {
    let s = json!({
        "applied": true,
        "imagedChars": 1200,
        "imageCount": 3,
        "tokensBeforeEst": 900,
        "tokensAfterEst": 300,
        "savedPct": 66.67,
        "durationMs": 42
    });
    assert_eq!(
        format_pxpipe_log(&s).unwrap(),
        Some("imaged 1200ch → 3 image(s) | est 900→300 tokens (-66.67%) | 42ms".to_string())
    );
}

#[test]
fn pxpipe_log_missing_fields_show_undefined() {
    // JS template literal: absent → undefined.
    let s = json!({"applied": 1});
    assert_eq!(
        format_pxpipe_log(&s).unwrap(),
        Some(
            "imaged undefinedch → undefined image(s) | est undefined→undefined tokens (-undefined%) | undefinedms"
                .to_string()
        )
    );
}
