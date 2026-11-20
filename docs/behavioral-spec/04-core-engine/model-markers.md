# Model context marker (`open-sse/utils/modelMarkers.js`)

Status: **RUST_PASS** — `rust/model-markers` crate, N-API.

## Contract

`stripModelContextMarker(modelStr)` → `{ model, contextMarker }`:
- Non-string input → passthrough `model`, `contextMarker: null`.
- String: trims, matches `/\[1m\]$/i` on the trimmed value; on match
  returns trimmed-minus-marker as `model` and `"1m"` as `contextMarker`
  (match[0].slice(1,-1).toLowerCase() is always `"1m"`).
- Marker is a Claude-Code client annotation for the 1M-context beta;
  the capability itself travels in `anthropic-beta` header untouched.

## Verification

- Recorded diff: 12/12. Manual parity: 15/15 (case variants, whitespace,
  non-strings, double markers, embedded newlines).
- `tests/unit/model-context-marker.test.js` 6/6 pass; fmt/clippy/test clean.
