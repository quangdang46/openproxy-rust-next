# gemini-web — open-sse/executors/gemini-web/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/gemini-web/` (`buildImagePrompt` ported — 1 of 13 exports; 12 js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 88/88, gate pass | RUST_PASS |

Notes: Directory unit bridged whole; `capabilities.js` (3 exports) is already RUST_PASS in `gemini-web-capabilities` (JS is a thin wrapper over that crate) and `modeSelection.js` pure helpers (`resolveGeminiModelMode`, `describeModeSelectionFailure`) are already RUST_PASS in `gemini-web-mode-selection` — both sets marked js_only here to avoid duplicate ports. `browserLease.js` (3), `domCapture.js` (2), `waitForGeminiImage`, and the 3 page-bound mode selectors stay js_only permanently: they need Playwright `page`, `setTimeout` polling, AbortSignal and in-page fetch/canvas — none cross the bridge. Only `buildImagePrompt` (`imageGen.js:87`) was portable; 88 recorded cases, all match, gate fully green. `enable` is safe for `buildImagePrompt` only; everything else must remain JS.
