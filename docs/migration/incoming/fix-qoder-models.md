# fix-qoder-models — `open-sse/services/qoderModels.js`

## Problem
`rust-anything diff rust/qoder-models` reported 527 mismatches of the form
`{"missing":true}` on `resolveQoderCredentials`, `getQoderModelConfig`,
`resolveQoderModels`, `invalidateQoderCatalog`, `clearQoderCatalog` — all five
are correctly marked `js_only` in `rust-anything.json` (async fetch / JS-side
catalog cache), but `cases.jsonl` still contained their recorded cases, and
`diff` replays every case in `cases.jsonl` regardless of `js_only`.

## Investigation / convention found
- `rust-anything record` generates cases for **every name in `exports`** —
  it does not skip `js_only`. Verified empirically: re-running record
  reproduced all 551 cases including the js_only ones.
- Sibling crates keep `cases.jsonl` consistent by keeping `exports` limited
  to ported functions: `rust/cline-auth` and `rust/aws-credentials` have
  `exports` = ported-only with js_only names listed solely under `js_only`.
  (`commandcode-models`, `kimchi-models`, `token-refresh` keep js_only names
  in `exports` but their `cases.jsonl` contains only ported-fn cases and they
  have no `recorded-from.json` — a looser, older convention.)
- `diff` verifies `cases.jsonl` against `recorded-from.json`
  (`cases_hash`): hand-editing cases out of the file fails with
  "cases.jsonl changed since `record` wrote it" (exit 1). The only clean way
  to shrink the recording is to trim `exports` and re-`record`.

## What I did
1. `rust/qoder-models/rust-anything.json`: removed the 5 js_only names from
   `exports` (they remain fully described under `js_only` with reasons).
   `exports` is now `["isQoderPat", "routableQoderModels"]`.
   Note: the file was re-serialized with `json.dump(indent=2)`, so the diff
   is larger than the semantic change (exports array only).
2. `rust/qoder-models/inputs.jsonl`: appended 5 hand-written
   `routableQoderModels` inputs that make the port throw
   (`{"models":5}`, `{"models":"abc"}`, `{"models":[],"rawConfigs":5}`,
   `{"models":true}`, `{"rawConfigs":"xy"}`) — non-iterable operands reach
   the TypeError path. inputs.jsonl is NOT auto-consumed by `record`; it is
   only used via `record --inputs`.
3. Re-recorded: `rust-anything record rust/qoder-models --inputs
   rust/qoder-models/inputs.jsonl` → fresh `cases.jsonl` (88 cases:
   isQoderPat 27, routableQoderModels 61, 24 threw) + fresh
   `recorded-from.json` (fingerprint/cases_hash consistent).

## Result
- `diff`: **88/88 cases match**, exit 0 (was 24/551 with 527 `{"missing":true}`).
- `gate`: all checks pass EXCEPT `error cases` — see below.

## Known remaining issue (pre-existing, not caused by this fix)
`gate` fails one check: `error cases — isQoderPat fails at
open-sse/services/qoderModels.js:53`. Line 53 is `throw new TypeError(...)`
inside the private `callRust` wrapper. Analysis: `index.cjs`'s `call` wrapper
strips the `"TypeError: "` prefix (`e.message.slice('TypeError: '.length)`)
before rethrowing a real `TypeError`, so `callRust`'s
`e.message.startsWith("TypeError:")` can never be true for errors coming
through `rustQM.*` — line 53 appears to be unreachable dead code in the JS
adapter, and no recordable input can cover it. The same coverage existed
before this fix (ported-fn case counts are unchanged in substance), so this
is a pre-existing gate blocker for the orchestrator, not a regression. If it
must be silenced, the fix belongs in `js/9router/.../qoderModels.js`
(`callRust`) or a gate waiver — out of scope here.
Also note gate `literals` downgraded to `pass` with a notice: port.rs:162
contains recorded literal 55296 — informational only.

## Files changed
- `rust/qoder-models/rust-anything.json` (exports trimmed + reformat)
- `rust/qoder-models/cases.jsonl` (regenerated: 551 → 88 ported-only cases)
- `rust/qoder-models/recorded-from.json` (regenerated)
- `rust/qoder-models/inputs.jsonl` (+5 error-reaching inputs)
