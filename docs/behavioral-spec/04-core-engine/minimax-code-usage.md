# `open-sse/services/minimaxCodeUsage.js` — MiniMax Code usage parsers

Source: `js/9router/open-sse/services/minimaxCodeUsage.js` (264 lines, 6
exports).
Port: `rust/minimax-code-usage` (`minimax-code-usage-rs` N-API crate).
Adapter: `minimaxCodeUsage.js` delegates the two pure parsers; signing,
fetch, and orchestration stay JS.

Consumers: `open-sse/services/usage.js` (`getMiniMaxCodeUsage` handler) and
`tests/unit/minimax-code-usage.test.js`.

## Exports

| Export | Behavior | Status |
|---|---|---|
| `parseMembership(e)` | Reads `{hasTokenPlan?, opGroupId?, tier?, expiresAt?, balance?}` — `pick(k)=e?.[k] ?? d?.[k]` (d=`obj(e.data)`), `s(k)`=trimmed non-empty string, `has`=strict boolean, `ends`=finite number >0, `sum`=obj(e.op_credit_summary) ?? obj(d.op_credit_summary), `balance`=str(sum,"total_remaining_amount") ?? opcredit_balance (string-trim or finite number→String). Conditional spreads in key order hasTokenPlan, opGroupId, tier, expiresAt, balance. | **Ported** |
| `parsePlanWindows(body)` | `base_resp.status_code!==0` → throw `status_msg ?? "MiniMax said N"`; no base_resp AND no model_remains array → throw "no plan in the reply". Per model_remains row: `name=String(k?.model_name ?? "").trim()`; skip empty name or (both statuses 3 AND both totals 0); per interval+weekly window skip status 3 or (left undefined && status!==2); `left = status===2 ? 0 : Math.max(0, Math.min(100, left))`; span from start/end (`ms(n)=n<1e12?n*1000:n`) or 7d for weekly; label "7 days"/"N days"/"N hours"/"N minutes"/"Allowance"; windowName `general`→label else `Cap(name) · label`; rows `{name,used:100-left,total:100,remaining:left,remainingPercentage:left,resetAt:end>0?new Date(ms(end)).toISOString():null}` in that key order. | **Ported** |
| `signedAccountRequest` | md5 `yy`/`x-signature` over mcode query params + body + `Date.now()`/`getTimezoneOffset()`/`process.platform` — env/clock-bound. | js_only |
| `getMiniMaxCodeIdentity` / `getMiniMaxCodeMembership` / `getMiniMaxPlanWindows` / `getMiniMaxCodeUsage` | fetch/`AbortSignal.timeout`/lease-token orchestrators (the middle two call the ported parsers). | js_only |

## Bridge conventions

- `obj`/`num`/`str` JS helpers replicated: `obj`=typeof object && !null &&
  !Array; `num`=typeof number && finite; `str`=string member with
  non-empty JS-trim.
- `String(k?.model_name ?? "")` full ToString (objects→"[object Object]",
  arrays→join, Buffer→UTF-8, Uint8Array→byte join); `name` stays UTF-16
  units so lone surrogates and non-ASCII capitalize correctly
  (`name[0].toUpperCase()` on a single unit, `ß`→`SS`).
- `epoch_to_iso`/`civil_from_days` copied from account-fallback —
  `new Date(ms).toISOString()` incl. `RangeError: Invalid time value`.
- `Math.max(0, Math.min(100, x.left))` kept as manual `.min(100).max(0)`
  (NOT `clamp`) to preserve JS `-0 → +0` normalization.
- Window label math on f64 mirrors JS `%`/division/`Math.floor`.

## Bugs caught by parity/fuzz

- None on first pass — 178 curated + 60k fuzz clean; the -0 clamp edge was
  caught in review (clippy suggested `clamp`, rejected for -0 fidelity).

## Verification

- `rust-anything diff`: **502/502** recorded cases (58 throws).
- `parity-manual.mjs`: **178/178**.
- `fuzz-parity.mjs`: **60,000/60,000** seeded random payloads.
- `tests/unit/minimax-code-usage.test.js` + `minimax-code.test.js` +
  `minimax-code-lease.test.js` + `usage-dispatch.test.js`: **56/56**.
- Crate: fmt/clippy/test clean.

## Known divergences

- `signedAccountRequest` remains JS — its `now`/`tzOffsetSec` defaults are
  injectable in tests but `process.platform`/`Date` env can't cross the
  wire deterministically; md5 would need a hand-rolled impl (deferred).
- `$date`/Map/Set receivers inside `String()` approximate
  "[object Object]"/join (not typical API payloads).
