# video-status — src/app/api/v1/videos/[id]/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/videos/[id]/` (`OPTIONS`, `GET` — 0 ported, 2 js_only) | n/a (Next.js route) | local | no (pending enable) | record 0 cases, diff n/a, gate fail (recording+behavior only) | js_only |

Notes: `OPTIONS` returns `new Response(null, {headers})` — a Response object
cannot cross the JSON wire (same boundary as count-tokens/tags-api).
`GET` awaits Next.js `params` then delegates to `handleVideoGet`
(`src/sse/handlers/videoGeneration.js`) — provider/DB IO. No portable
surface. All gate checks pass except `recording`/`behavior`. Do NOT
`enable`.
