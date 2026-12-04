# shared-services — src/shared/services/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/shared/services/` (`initializeApp`, `configureTunnelMonitoring`, `runQuotaAutoPingTick`, `startQuotaAutoPing`, `stopQuotaAutoPing`, `hasAnyAutoPingEnabled`, `configureQuotaAutoPing`, `getLocalTimezone`, `parseAnchor`, `maxSlotsPerDay`, `normalizePingSchedule`, `getScheduleSlots`, `getDuePingSlot`, `getNextPingSlot`, `getScheduleSlotLabels` + consts — all js_only) | behavioral-spec — app bootstrap/services | local | no (pending enable) | n/a — no crate (IO-bound unit) | BLOCKED |

Notes: 4 files / ~745 LOC. `bootstrap.js` (12 LOC) is a side-effect-only
module: skips during Next build phases via `process.env.NEXT_PHASE`,
guards on `global.__appBootstrapped`, calls `initializeApp()`
(bootstrap.js:4-11). `initializeApp.js` (340 LOC) is the server startup
sequence — imports tunnel/cloudflared/mitm/mcp-stdio-sse modules,
registers signal handlers, `process.setMaxListeners(20)` (:33), deferred
startup timers, `global.__appSingleton` state (:40-50), MITM
`initDbHooks` bootstrap IIFE (:21-31). `quotaAutoPing.js` (360 LOC) is a
`setInterval` scheduler that pings Claude/Codex quota endpoints via
`proxyAwareFetch` + executor dispatch, backed by `localDb` and module
`global.__quotaAutoPing` state (:30-35). `quotaPingSchedule.js` (158 LOC)
is the most portable file — anchored wall-clock slot math
(`parseAnchor` :39, `normalizePingSchedule` :59,
`getScheduleSlots`/`getDuePingSlot`/`getNextPingSlot` :127-145,
`getScheduleSlotLabels` :148) — but it depends on `Intl.DateTimeFormat`
timezone resolution (:8-14, :73-104) which needs a TZ database, and
`normalizePingSchedule` validates timezones via `Intl` (:29-37).

Unit mixes process/env/fs/network/timer IO with one TZ-dependent pure
file → js_only overall. If the orchestrator wants the schedule math
ported, extract `quotaPingSchedule.js` as its own unit with a
`chrono-tz`-backed implementation (or keep JS — it is dashboard-preview
+ scheduler glue, low value). No `rust/` crate exists for this unit.
