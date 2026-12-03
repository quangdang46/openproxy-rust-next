# api-inworld-voices — src/app/api/media-providers/tts/inworld/voices/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/media-providers/tts/inworld/voices/` (`GET`) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: Assigned to agent-12. 54-LOC route
(`src/app/api/media-providers/tts/inworld/voices/route.js`). Single
export `GET` (route.js:10): reads `?lang=` from `request.url`, loads
the first active inworld connection's apiKey via
`getProviderConnections` (`@/lib/localDb`), does a live
`fetch("https://api.inworld.ai/tts/v1/voices")` with a Basic-auth
header, then groups voices by language using `Intl.DisplayNames` and
returns `{languages, byLang}` or `{voices}` — network + DB +
Intl/NextResponse IO, js_only; nothing pure is exported.

The byLang grouping/dedup logic (route.js:30-49) is inline in the
handler, not a separate export.

Evidence: `rust-anything record` fails at module load —
`ERR_MODULE_NOT_FOUND: js/9router/node_modules/next/server`. Scaffold
crate removed; no coverage faked. Orchestrator: live-provider voice
discovery is inherently network-bound; keep JS (sibling
`tts/voices/` unit was handled identically — see `rust/tts-voices`
scaffold convention).
