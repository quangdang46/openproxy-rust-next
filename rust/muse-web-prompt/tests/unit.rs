//! Smoke tests over the ported muse prompt flattening. Inputs are
//! plain OpenAI-style message lists; assertions pin the shape of
//! the ported original (`open-sse/executors/muse-web/prompt.js`).

use muse_web_prompt_rs::{flatten_messages, message_turns};
use serde_json::json;

#[test]
fn empty_messages_yield_empty_turns() {
    let turns = message_turns(&json!([])).unwrap();
    assert!(turns.as_array().is_some_and(|a| a.is_empty()), "turns={turns}");
    let flat = flatten_messages(&json!([])).unwrap();
    assert!(flat.is_object(), "flat={flat}");
}

#[test]
fn falsy_messages_yield_empty_truthy_noniterable_errors() {
    // Port contract: falsy -> empty (`messages || []`); truthy
    // non-iterable (number / plain object) -> TypeError.
    assert!(message_turns(&json!(null)).unwrap().as_array().is_some_and(|a| a.is_empty()));
    assert!(message_turns(&json!(42)).is_err());
    assert!(flatten_messages(&json!({"a": 1})).is_err());
}
