//! Typed domain tests for `canonicalize_qoder_usage`.

use qoder_sse_rs::canonicalize_qoder_usage;
use serde_json::{Value, json};

fn canon(v: Value) -> Value {
    canonicalize_qoder_usage(&v)
        .expect("usage should canonicalize")
        .to_value()
}

#[test]
fn rejects_non_objects_and_empty() {
    for bad in [
        Value::Null,
        json!(true),
        json!(0),
        json!("x"),
        json!([]),
        json!([3, 1, 2]),
        json!({}),
        json!({"a": "b"}),
        json!({"prompt_tokens": null, "completion_tokens": null}),
    ] {
        assert_eq!(canonicalize_qoder_usage(&bad), None, "input {bad}");
    }
}

#[test]
fn basic_openai_shape() {
    let out = canon(json!({
        "prompt_tokens": 10, "completion_tokens": 5
    }));
    assert_eq!(out["prompt_tokens"], json!(10));
    assert_eq!(out["completion_tokens"], json!(5));
    assert_eq!(out["total_tokens"], json!(15));
    assert!(out.get("cached_tokens").is_none());
    assert!(out.get("prompt_tokens_details").is_none());
}

#[test]
fn alias_fallbacks() {
    let out = canon(json!({
        "input_tokens": "42", "output_tokens": true
    }));
    // Number("42") = 42, Number(true) = 1.
    assert_eq!(out["prompt_tokens"], json!(42));
    assert_eq!(out["completion_tokens"], json!(1));
    assert_eq!(out["total_tokens"], json!(43));
}

#[test]
fn null_alias_falls_through_but_zero_does_not() {
    // `??` skips null: prompt_tokens null → input_tokens used.
    let out = canon(json!({"prompt_tokens": null, "input_tokens": 7}));
    assert_eq!(out["prompt_tokens"], json!(7));
    // prompt_tokens 0 is NOT nullish → stays 0 (not input_tokens).
    let out = canon(json!({"prompt_tokens": 0, "input_tokens": 7}));
    assert_eq!(out["prompt_tokens"], json!(0));
}

#[test]
fn total_tokens_null_is_zero_not_fallback() {
    // `num(usage.total_tokens)`: Number(null) = 0 — the `??` fallback
    // does NOT apply to an explicit null.
    let out = canon(json!({
        "prompt_tokens": 3, "completion_tokens": 4, "total_tokens": null
    }));
    assert_eq!(out["total_tokens"], json!(0));
    // absent → sum.
    let out = canon(json!({"prompt_tokens": 3, "completion_tokens": 4}));
    assert_eq!(out["total_tokens"], json!(7));
    // explicit number wins.
    let out = canon(json!({
        "prompt_tokens": 3, "completion_tokens": 4, "total_tokens": 99
    }));
    assert_eq!(out["total_tokens"], json!(99));
}

#[test]
fn cached_tokens_sources_and_details() {
    // usage-level cached_tokens → top-level + inside details.
    let out = canon(json!({
        "prompt_tokens": 10, "completion_tokens": 2, "cached_tokens": 4
    }));
    assert_eq!(out["cached_tokens"], json!(4));
    assert_eq!(out["prompt_tokens_details"]["cached_tokens"], json!(4));

    // details.cached_tokens wins over usage-level.
    let out = canon(json!({
        "prompt_tokens": 10, "completion_tokens": 2,
        "cached_tokens": 4,
        "prompt_tokens_details": {"cached_tokens": 6, "extra": "keep"}
    }));
    assert_eq!(out["cached_tokens"], json!(6));
    assert_eq!(out["prompt_tokens_details"]["cached_tokens"], json!(6));
    assert_eq!(out["prompt_tokens_details"]["extra"], json!("keep"));

    // prompt_cache_hit_tokens / cache_read_input_tokens fallbacks.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 1,
        "prompt_cache_hit_tokens": 8
    }));
    assert_eq!(out["cached_tokens"], json!(8));
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 1,
        "cache_read_input_tokens": 9
    }));
    assert_eq!(out["cached_tokens"], json!(9));
}

#[test]
fn non_numeric_cached_commits_no_fallback() {
    // details.cached_tokens = "junk" → num → null → NOT emitted and
    // usage.cached_tokens is NOT consulted (?? already committed).
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 1,
        "cached_tokens": 5,
        "prompt_tokens_details": {"cached_tokens": "junk"}
    }));
    assert!(out.get("cached_tokens").is_none());
    // details itself is non-empty → still emitted (with "junk" intact).
    assert_eq!(out["prompt_tokens_details"]["cached_tokens"], json!("junk"));
}

#[test]
fn cache_creation_only_inside_details() {
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 1,
        "cache_creation_input_tokens": 3,
        "prompt_tokens_details": {"foo": 1}
    }));
    assert!(out.get("cache_creation_tokens").is_none());
    assert_eq!(out["prompt_tokens_details"]["cache_creation_tokens"], json!(3));
    assert_eq!(out["prompt_tokens_details"]["foo"], json!(1));
}

#[test]
fn details_empty_or_non_object_omitted() {
    // empty details object → spread {} → omitted.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 1,
        "prompt_tokens_details": {}
    }));
    assert!(out.get("prompt_tokens_details").is_none());
    // non-object details → {} → omitted.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 1,
        "prompt_tokens_details": "x"
    }));
    assert!(out.get("prompt_tokens_details").is_none());
    // array details spread to index keys → non-empty → emitted.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 1,
        "prompt_tokens_details": [7, 8]
    }));
    assert_eq!(out["prompt_tokens_details"]["0"], json!(7));
    assert_eq!(out["prompt_tokens_details"]["1"], json!(8));
}

#[test]
fn completion_details_echoed_verbatim() {
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2,
        "completion_tokens_details": {"reasoning_tokens": 2}
    }));
    assert_eq!(
        out["completion_tokens_details"],
        json!({"reasoning_tokens": 2})
    );
    // array is typeof "object" → echoed as array.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2,
        "completion_tokens_details": [1]
    }));
    assert_eq!(out["completion_tokens_details"], json!([1]));
    // falsy → omitted.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2,
        "completion_tokens_details": null
    }));
    assert!(out.get("completion_tokens_details").is_none());
}

#[test]
fn reasoning_tokens_direct_and_nested() {
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2, "reasoning_tokens": 2
    }));
    assert_eq!(out["reasoning_tokens"], json!(2));

    // via completion_tokens_details?.reasoning_tokens.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2,
        "completion_tokens_details": {"reasoning_tokens": 5}
    }));
    assert_eq!(out["reasoning_tokens"], json!(5));

    // direct null → ?? falls through to details.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2,
        "reasoning_tokens": null,
        "completion_tokens_details": {"reasoning_tokens": 5}
    }));
    assert_eq!(out["reasoning_tokens"], json!(5));

    // details.reasoning_tokens null → num(null) = 0 → emitted as 0.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2,
        "completion_tokens_details": {"reasoning_tokens": null}
    }));
    assert_eq!(out["reasoning_tokens"], json!(0));

    // non-numeric direct → num null → nothing emitted, no fallback.
    let out = canon(json!({
        "prompt_tokens": 1, "completion_tokens": 2,
        "reasoning_tokens": "junk",
        "completion_tokens_details": {"reasoning_tokens": 5}
    }));
    assert!(out.get("reasoning_tokens").is_none());
}

#[test]
fn number_coercion() {
    // Number() semantics: numeric/hex strings, bools, arrays.
    // Number([1,2]) = Number("1,2") = NaN → completion treated absent → 0.
    let out = canon(json!({
        "prompt_tokens": "0x10", "completion_tokens": [1, 2]
    }));
    assert_eq!(out["prompt_tokens"], json!(16));
    assert_eq!(out["completion_tokens"], json!(0));
    assert_eq!(out["total_tokens"], json!(16));
    // single-element array joins to "5" → 5.
    let out = canon(json!({"prompt_tokens": [5], "completion_tokens": 1}));
    assert_eq!(out["prompt_tokens"], json!(5));
    // empty string → Number("") = 0 → emitted as 0 (not absent!).
    let out = canon(json!({"prompt_tokens": "", "completion_tokens": 1}));
    assert_eq!(out["prompt_tokens"], json!(0));
    // whitespace string → 0.
    let out = canon(json!({"prompt_tokens": "   ", "completion_tokens": 1}));
    assert_eq!(out["prompt_tokens"], json!(0));
}

#[test]
fn minus_zero_normalized() {
    // `prompt || 0` turns -0 into +0.
    let out = canon(json!({"prompt_tokens": -0.0, "completion_tokens": 1}));
    assert_eq!(out["prompt_tokens"], json!(0));
}
