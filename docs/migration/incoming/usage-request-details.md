# usage-request-details — src/app/api/usage/request-details/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/usage/request-details/` (`GET` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 74-LOC route (`route.js`). Sole export `GET` (:8) parses 8 query
params (`page`, `pageSize` 1-100 validated :23-35, `provider`, `model`,
`connectionId`, `status`, `startDate`, `endDate`), builds a filter
object (:37-47), calls `getRequestDetails(filter)` (`@/lib/usageDb` :2)
then **redacts conversation payloads** (:51-64): for each detail row,
keys `request`/`providerRequest`/`providerResponse`/`response` are
replaced with `{redacted: true}` — a deliberate privacy control
(comment :51-55). DB IO + `NextResponse` → js_only; the redaction map
is inline, not exported. Security note for reviewers: this redaction is
the only thing keeping full request/response bodies out of the
dashboard API — preserve verbatim if ever reimplemented. No scaffold
crate exists for this unit — nothing to port. Keep JS.
