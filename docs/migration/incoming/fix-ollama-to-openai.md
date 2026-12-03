# Fix: `rust/ollama-to-openai` — diff 264/299 → 299/299

## Symptom

`rust-anything diff rust/ollama-to-openai` reported 264/299 with a single
distinct mismatch in 35 cases, all on `ollamaToOpenAIResponse`:

```
at arguments after the call $[1].ollama (missing key)
```

Expected `args_after[1]` contained `ollama: { id: "chatcmpl-undefined",
created: {"$num":"NaN"}, model: {"$undefined":true} }`; the port's
`args_after[1]` did not. The `ok` payload (`{response, state}`) already
matched — only the post-call argument state differed.

## Root cause

Not a `port.rs` logic bug. The staged contract
`(chunk, state, entropy) -> { response, state }` returns the mutated state
inside the result, but the JS original
(`js/9router/open-sse/translator/response/ollama-to-openai.js`, mirrored in
`oracle.mjs` `innerResponse`) **mutates the `state` argument in place**:
`state.ollama = {...}` is assigned before the `done`/`message` guards, and
`state.accumulatedContent` / `accumulatedThinking` / `hadToolCalls` are
assigned on content chunks. The re-recorded `cases.jsonl` (macOS) keeps
`args_after` for every call (`record.mjs` `post: true`), so the diff now
verifies in-place argument mutation — the earlier 299/299 verification
predated args_after capture or used inputs that didn't reach the mutation.

Because arguments cross the N-API/wire boundary as serialized values, the
port cannot mutate the caller's object; the write-back must happen in the
JS wrapper (`index.cjs`), the same convention other crates use for
mutation surfaces (e.g. `empty-failover`, `provider-utils`).

## Fix

`rust/ollama-to-openai/index.cjs` — added a `writeBack` helper inside the
`ollamaToOpenAIResponse` wire block (lines ~193–215). After either the
binary-wire path or the JSON fallback returns `{ response, state }`, the
helper copies `Object.keys(r.state)` onto `a1` when `a1` is a plain object
(`Object.prototype` or null prototype). Arrays and primitives are skipped:

- Array `state`: JS sets *named* props (`state.ollama`) on the array, which
  `wDyn`/`encodeArgs` cannot represent (indexed elements only) — invisible
  to `args_after` on both sides; elements themselves are never mutated.
- Primitive `state`: strict-mode JS throws `TypeError: Cannot create
  property 'ollama' on ...` at the assignment; the port returns `Err`
  before any mutation, so there is nothing to write back. Verified: every
  recorded error case with a dict `state` arg throws earlier on
  `entropy.now` (`Cannot read properties of null (reading 'now')`), i.e.
  before `innerResponse` runs.
- The function never deletes state keys, so copying returned-state keys is
  a faithful in-place mutation (same key order — `ok.state` already
  matched exactly).

`rust/ollama-to-openai/src/port.rs` — incidental gate fix only: replaced
an infallible `.unwrap()` in `marker()` (guarded by `m.len() == 1`) with a
`let Some(..) = ..` let-chain so the `panics` gate check passes; collapsed
the inner `if` per clippy `collapsible_if`. No behavior change.

## Verification

- `rust-anything build rust/ollama-to-openai` — built OK.
- `rust-anything diff rust/ollama-to-openai` — **299/299 cases match**
  (was 264/299).
- `rust-anything gate rust/ollama-to-openai` — all checks pass **except
  `size`** (1589 lines Rust / 130 lines JS = 12.2x), the same accepted
  exception already recorded in `docs/migration/module-status.md` for this
  crate (shared JS-semantics toolkit: `src/js.rs`, `src/wire.rs`). The
  previously-failing `panics` check now passes.

## Files changed

- `rust/ollama-to-openai/index.cjs` — `writeBack` state-mutation mirror.
- `rust/ollama-to-openai/src/port.rs` — `marker()` unwrap → let-chain.
- `rust/ollama-to-openai/ollama_to_openai.node` — rebuilt artifact.

No commits made; no other crates or `js/9router` touched.
