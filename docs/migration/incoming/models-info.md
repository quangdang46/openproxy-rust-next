# models-info — src/app/api/v1/models/info/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/models/info/` (`GET`, `OPTIONS` — both js_only) | n/a (Next.js route glue; decisions.md: Response handlers not portable via JSON bridge) | local | no (pending enable) | record 0 cases after js_only; gate FAIL (empty recording, by design) | BLOCKED |

Notes: Agent-05. Module IS importable under `record` (unlike the
`next/server` units) — initial record captured 13 cases, all error paths
(`GET` → `TypeError: Invalid URL` / `Cannot read properties of null`;
`OPTIONS` → `Response` serialized as `{}`). Both exports return `Response`/
`Response.json` objects, which cannot cross the JSON-value wire
(`docs/migration/module-status.md` note + `docs/migration/decisions.md`
`{status,headers,body}` contract is future work) → marked js_only,
re-recorded → 0 cases, `port.rs` stubs return `Err("js_only: …")`.
`rust-anything gate` fails on "cases.jsonl holds no recorded case" —
expected for an all-js_only unit (same state as `tags-api`/`api-init`
scaffolds); crate kept for documentation, nothing faked.

Orchestrator: the real logic is module-private — `KIND_ENDPOINT`,
`TTS_VOICES_API`, `buildInfo`, `lookup` (`route.js:8-77`) are pure except
data deps (`PROVIDER_MODELS`, `AI_PROVIDERS`, `ALIAS_TO_ID`, `getModelKind`)
but NOT exported, so the bridge cannot record/port them. If this endpoint
is ever migrated, port `lookup`/`buildInfo` manually behind a
`{status,headers,body}` contract or as a shared lib unit.
