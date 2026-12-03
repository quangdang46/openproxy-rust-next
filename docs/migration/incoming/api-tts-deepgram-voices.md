# api-tts-deepgram-voices — src/app/api/media-providers/tts/deepgram/voices/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/media-providers/tts/deepgram/voices/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | 0 recorded cases; gate fails only on `recording`+`behavior` (empty cases) | PARTIAL |

Notes: Sole export `GET` — getProviderConnections DB + `fetch` api.deepgram.com
+ Intl.DisplayNames grouping. All IO-bound, js_only. Gate fails only on the
non-empty-recording check; nothing portable exists.
