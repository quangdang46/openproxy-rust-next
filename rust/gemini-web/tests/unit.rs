//! Typed unit tests for `build_image_prompt`.

use serde_json::json;
use gemini_web::build_image_prompt;

#[test]
fn plain_strings() {
    assert_eq!(
        build_image_prompt(&json!("a cat"), &json!("16:9")),
        "Generate an image (aspect ratio 16:9): a cat"
    );
}

#[test]
fn falsy_size_omits_hint() {
    for size in [json!(""), json!(0), json!(false), json!(null)] {
        assert_eq!(
            build_image_prompt(&json!("p"), &size),
            "Generate an image: p",
            "{size}"
        );
    }
}

#[test]
fn truthy_non_string_size_stringifies() {
    // [] is truthy in JS but joins to "".
    assert_eq!(
        build_image_prompt(&json!("p"), &json!([])),
        "Generate an image (aspect ratio ): p"
    );
    assert_eq!(
        build_image_prompt(&json!("p"), &json!([3, 1, 2])),
        "Generate an image (aspect ratio 3,1,2): p"
    );
    assert_eq!(
        build_image_prompt(&json!("p"), &json!({"a": 1})),
        "Generate an image (aspect ratio [object Object]): p"
    );
    assert_eq!(
        build_image_prompt(&json!("p"), &json!(true)),
        "Generate an image (aspect ratio true): p"
    );
}

#[test]
fn prompt_stringification() {
    assert_eq!(
        build_image_prompt(&json!(null), &json!(null)),
        "Generate an image: null"
    );
    assert_eq!(
        build_image_prompt(&json!(["a", 1]), &json!(null)),
        "Generate an image: a,1"
    );
    assert_eq!(
        build_image_prompt(&json!({"a": "b"}), &json!(null)),
        "Generate an image: [object Object]"
    );
}
