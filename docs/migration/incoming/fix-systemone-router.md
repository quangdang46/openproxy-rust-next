# fix-systemone-router — `open-sse/services/systemoneRouter.js`

## Problem
`rust-anything diff rust/systemone-router` reported 530 mismatches of the
form `{"missing":true}` on `getStickyComboModel`, `setStickyComboModel`,
`clearStickyComboSession`, `pruneStickyComboSessions`, `resetStickyComboStore`
— all five are correctly `js_only` (JS-side `comboSessionModelStore` Map with
`Date.now()` TTL), but `cases.jsonl` still held their recorded cases and
`diff` replays every recorded case regardless of `js_only`.

## Investigation / convention found
Same as `fix-qoder-models.md`: `record` generates cases for everything in
`exports` (it ignores `js_only`); `diff` enforces `cases.jsonl` ↔
`recorded-from.json` `cases_hash`, so cases cannot be hand-deleted. The
clean convention (see `rust/cline-auth`, `rust/aws-credentials`) is to keep
`exports` = ported functions only and re-record.

Note: this crate's `rust-anything.json`, `cases.jsonl` and
`recorded-from.json` already carried uncommitted Windows→macOS migration
edits (`root` path fixed to `/Users/tranquangdang21/...`) before this fix;
my re-record superseded the cases/recorded-from content consistently.

## What I did
1. `rust/systemone-router/rust-anything.json`: removed the 5 js_only names
   from `exports` (still fully described under `js_only`). `exports` is now
   `["extractPromptState","buildChoiceCriteria","parseSystemOneRouteAnswer",
   "orderModelsByChoice"]`. File re-serialized with `json.dump(indent=2)` —
   diff noise is formatting; semantic change is the exports array only.
2. Re-recorded: `rust-anything record rust/systemone-router` → fresh
   `cases.jsonl` (217 cases: extractPromptState 104, buildChoiceCriteria 12,
   parseSystemOneRouteAnswer 12, orderModelsByChoice 89) + fresh
   `recorded-from.json`.

## Result
- `diff`: **217/217 cases match**, exit 0 (was 217/747 with 530
  `{"missing":true}`).
- `gate`: all checks pass EXCEPT `size` — **pre-existing**: port.rs is 742
  lines of Rust for 155 lines of JS (4.8x > 3x gate limit). Unrelated to
  this fix (port.rs untouched); the port embeds UTF-16/`$utf16obj` marker
  handling and js-bridge helpers. Orchestrator may want to review whether
  the size is justified or refactor shared helpers into `js-bridge`.

## Files changed
- `rust/systemone-router/rust-anything.json` (exports trimmed + reformat)
- `rust/systemone-router/cases.jsonl` (regenerated: 747 → 217 ported-only)
- `rust/systemone-router/recorded-from.json` (regenerated)
