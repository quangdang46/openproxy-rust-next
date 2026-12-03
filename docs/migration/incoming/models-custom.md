# models-custom — src/app/api/models/custom/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/models/custom/` (`GET`,`POST`,`DELETE` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | diff 0/0, gate fail (no recorded cases — expected) | PARTIAL |

Notes: Route handlers call `@/models` custom-model CRUD (SQLite) +
`NextResponse` — `js_only` per ADR-0003. Private `sanitizeCaps`/`sanitizeTransport`
are pure (CAPACITY_META/STT_TRANSPORT_META whitelist) but unexported; they only
matter inside the IO handlers, so they stay JS. If a future unit exports them,
port then.
