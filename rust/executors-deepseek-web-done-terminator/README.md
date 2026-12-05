# executors-deepseek-web-done-terminator

Real Rust port of the two portable exports of 9router
`open-sse/executors/deepseek-web-done-terminator.js` (the createFinishOnceGuard
state machine), with a feature-gated rust-anything bridge for the JS
transition.

## Real API (default build)

```rust
use executors_deepseek_web_done_terminator::{GuardState, finish_once_step, has_finished};

let state = GuardState::from_value(&serde_json::json!({}));
let step = finish_once_step(&state);
assert_eq!(step.to_value(), serde_json::json!({"finished": true, "invoked": true}));
let finished = GuardState { finished: step.finished };
assert!(has_finished(&finished));
assert!(!finish_once_step(&finished).invoked);
```

- `finishOnceStep` (`oracle.mjs:18`)
- `hasFinished` (`oracle.mjs:27`)

`createFinishedDrainScheduler`, `DEEPSEEK_FINISHED_DRAIN_MS` and the executor
wiring stay JS (`js_only`; timers/fetch/controller IO).

## Tests

```sh
cargo test                            # typed unit + 24 recorded cases
cargo build --features napi-compat   # bridge used by index.cjs
```

## Loop (bridge only)

```sh
rust-anything record .   # record what the TS code does
rust-anything build .    # build the napi-rs module
rust-anything diff .     # run the recorded cases against Rust
rust-anything shadow .   # run both in the app, log mismatches
rust-anything gate .     # fmt, clippy, tests, unsafe, API, diff
```
