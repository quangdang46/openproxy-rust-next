# executors-grok-web

Real Rust port of the three pure module-scope helpers staged in
`rust/executors-grok-web/oracle.mjs` from 9router
`js/9router/open-sse/executors/grok-web.js`.

## Typed API

- `build_grok_video_payload(&GrokVideoInput) -> GrokVideoPayload`
  (`.to_value()` reproduces the JS request body).
- `find_grok_video_url(&str) -> Option<&str>` (JS `null` → `None`).
- `parse_open_ai_messages(&[ChatMessage]) -> String`.

The `napi-compat` feature keeps the rust-anything JS-semantics port and
binary wire for `index.cjs`; it is off by default and slated for deletion
once the JS wrappers are retired.

## Verification evidence

- rust-anything record/diff: `cases.jsonl`, 36/36 cases.
- `tests/recorded.rs`: 36 cases replayed through the typed API, 0
  mismatches.
- `tests/unit.rs`: 9 typed tests.

Behavioral notes and divergences are documented in `src/lib.rs` and
`docs/migration/real-crate-migration.md` §6a.
