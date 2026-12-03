# api-v1-videos-edits — src/app/api/v1/videos/edits/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/videos/edits/` (`OPTIONS`, `POST` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: `POST` delegates to handleVideoCreate (sse video pipeline). `OPTIONS`
returns a fixed `new Response(null, {headers})` — pure, but a Fetch Response
cannot cross the JSON recording boundary; module import chain
(videoGeneration handler) is not loadable by the recorder. Both js_only. Gate
fails only on the non-empty-recording check.
