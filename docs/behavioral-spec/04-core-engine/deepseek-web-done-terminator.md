# DeepSeek Web SSE done-terminator guard

Scope: the two portable exports of
`js/9router/open-sse/executors/deepseek-web-done-terminator.js` recorded by
`rust/executors-deepseek-web-done-terminator/oracle.mjs` and ported to
`rust/executors-deepseek-web-done-terminator` (typed Rust API:
`GuardState`, `FinishStep`, `finish_once_step`, `has_finished`).

## `createFinishOnceGuard` — VERIFIED / RUST_PASS

- **Source**: `open-sse/executors/deepseek-web-done-terminator.js:14-28`
  captures `streamFinished = false`; `finishOnce` (`:17-25`) returns
  immediately when set, otherwise sets it and calls `finish()` inside
  `try`/`catch` (a cancelled controller's throw is swallowed);
  `hasFinished` (`:26`) reads the flag.
- **Consumer**: `open-sse/executors/deepseek-web.js:181-190` installs the
  guard around the final `stop` chunk + `data: [DONE]` + `controller.close()`;
  `:327` suppresses `controller.error(err)` once `hasFinished()` is true,
  so a post-close upstream failure cannot surface a second terminal
  signal.
- **Recordable contract**: `oracle.mjs:18-25` models the guard as
  `finishOnceStep(state) -> {finished:true, invoked:!state.finished}` and
  `hasFinished(state) -> !!state.finished`. `invoked` reports that the
  callback was entered, not that it succeeded: the JS `catch` makes its
  outcome unobservable (`oracle.mjs:22-24`).
- **Rust**: `finish_once_step(&GuardState) -> FinishStep` (both types
  have `to_value()` preserving the recorded JSON key order) and
  `has_finished(&GuardState) -> bool`; `GuardState::from_value` applies
  JS truthiness to a plain-JSON object's `finished` member.
- **Oracle**: `cases.jsonl` has 24 cases (12 per export, all with no
  `finished` member). All 24 replay through the typed API with 0
  mismatches; `tests/unit.rs` covers finished-state transitions,
  truthiness edges and the JS-shaped results the corpus does not.

## `createFinishedDrainScheduler` — JS_ONLY (unchanged)

`deepseek-web-done-terminator.js:34-57` owns `setTimeout`/`clearTimeout`
state: `scheduleFinishAfterDrain` restarts a 750 ms drain window
(`DEEPSEEK_FINISHED_DRAIN_MS`, `:10`) after `response/status=FINISHED`,
and `isDrainPending` decides whether later post-FINISHED payloads extend
the window (`deepseek-web.js:318-321`). The error path clears the timer
(`:329`). Timers and the const are marked `js_only` in
`rust/executors-deepseek-web-done-terminator/rust-anything.json`; they
stay JS.

## Divergences (INTENTIONAL_CHANGE candidates)

- **Explicit state instead of a closure object.** JS callers hold the
  guard in a closure; the typed Rust API threads a `GuardState` value
  through the steps. The return value of `finishOnceStep` is otherwise
  identical to the recorded oracle.
- **Plain-JSON input domain.** `GuardState::from_value` reads only a
  literal `finished` member with JS truthiness. Non-object inputs,
  absent members, JS `NaN`/`±Infinity`, custom `valueOf`/`toString`/
  getters are outside the typed domain; rust-anything wire-marker objects
  are treated as ordinary truthy objects. The `napi-compat` scaffold
  retains the full port. The corpus contains only plain JSON inputs, so
  no case is skipped.
