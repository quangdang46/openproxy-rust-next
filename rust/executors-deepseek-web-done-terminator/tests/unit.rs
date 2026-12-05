//! Typed domain tests for the `createFinishOnceGuard` step semantics the
//! recorded corpus does not exercise (no recorded case has a truthy
//! `finished` input).

use executors_deepseek_web_done_terminator::{
    FinishStep, GuardState, finish_once_step, has_finished,
};
use serde_json::{Value, json};

#[test]
fn first_step_invokes_and_sets_the_flag() {
    let state = GuardState::default();
    assert_eq!(
        finish_once_step(&state),
        FinishStep {
            finished: true,
            invoked: true
        }
    );
    assert!(!has_finished(&state), "finish_once_step takes the state by value");
}

#[test]
fn later_steps_are_no_ops() {
    let finished = GuardState { finished: true };
    assert_eq!(
        finish_once_step(&finished),
        FinishStep {
            finished: true,
            invoked: false
        }
    );
    assert!(has_finished(&finished));
}

#[test]
fn threading_the_returned_state_makes_the_guard_once_only() {
    let before = GuardState::default();
    let after_step = GuardState {
        finished: finish_once_step(&before).finished,
    };
    assert!(has_finished(&after_step));
    for _ in 0..3 {
        let step = finish_once_step(&after_step);
        assert!(!step.invoked);
        assert!(has_finished(&GuardState {
            finished: step.finished,
        }));
    }
}

#[test]
fn recorded_js_shapes_are_reproduced() {
    assert_eq!(
        FinishStep {
            finished: true,
            invoked: true
        }
        .to_value(),
        json!({ "finished": true, "invoked": true })
    );
    assert_eq!(
        FinishStep {
            finished: true,
            invoked: false
        }
        .to_value(),
        json!({ "finished": true, "invoked": false })
    );
    assert_eq!(GuardState::default().to_value(), json!({ "finished": false }));
    assert_eq!(
        GuardState { finished: true }.to_value(),
        json!({ "finished": true })
    );
}

#[test]
fn from_value_reads_only_a_truthy_finished_member() {
    let falsy: [Value; 8] = [
        json!(null),
        json!(false),
        json!(0),
        json!(""),
        json!([]),
        json!({}),
        json!({ "finished": null }),
        json!({ "finished": [] }),
    ];
    for v in falsy {
        assert_eq!(GuardState::from_value(&v), GuardState::default(), "{v}");
    }
    for v in [
        json!({ "finished": true }),
        json!({ "finished": 1 }),
        json!({ "finished": "x" }),
        json!({ "finished": [0] }),
        json!({ "finished": {} }),
    ] {
        assert_eq!(GuardState::from_value(&v), GuardState { finished: true }, "{v}");
    }
}

#[test]
fn from_value_non_object_inputs_and_wire_markers() {
    for v in [json!(true), json!(1), json!("x"), json!([1, 2])] {
        assert_eq!(GuardState::from_value(&v), GuardState::default(), "{v}");
    }
    // A `$undefined` state is an ordinary non-empty object in the typed
    // domain (truthy), but has no `finished` member to read.
    assert_eq!(
        GuardState::from_value(&json!({ "$undefined": true })),
        GuardState::default()
    );
    assert!(truthy(&json!({ "$undefined": true })));
}

fn truthy(v: &Value) -> bool {
    match v {
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0 && !f.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(_) => true,
        Value::Null => false,
    }
}
