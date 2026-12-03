# tts-voices — src/app/api/media-providers/tts/voices/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/media-providers/tts/voices/` (`GET` js_only) | n/a (Next.js route) | local | no (pending enable) | record impossible; gate fails only on `behavior` (no cases) | PARTIAL |

Notes: Single Next.js route handler — `GET` parses query params, awaits `listTtsVoices()` (provider IO) and returns `NextResponse`. All IO-bound → `GET` is `js_only` in `rust-anything.json` (exports list emptied, full export metadata preserved). `record` cannot run: `route.js` imports `next/server`, which plain Node cannot resolve (Next 16 dropped that export-map entry; verified `import('next/server')` fails). Same situation as `rust/auth-status`. Gate: all checks pass except `behavior` (no recorded cases possible). Enable is safe later — js_only exports stay JS-side.
