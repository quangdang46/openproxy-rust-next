# qoder-attachments — open-sse/shared/qoder/attachments.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/attachments.js` (`buildMultipartFile`, `clearQoderUploadCache` ported; `rewriteQoderMessageAttachments` js_only) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 135/135 | PARTIAL |

Notes: crate `rust/qoder-attachments` (bridge format, `port.rs` 363 LOC).
Was the last uncovered file in `open-sse/shared/qoder/` per
`incoming/open-sse-shared-qoder.md`.

- `buildMultipartFile(buffer, {fieldName, fileName, mediaType})` (:56) —
  builds the multipart/form-data body Buffer: random boundary via
  `Date.now()`+`Math.random()` (pinned via `pinned.json` +
  `pin-clock.preload.mjs` — installed rust-anything 2.1.0 has no
  `--pin-clock` flag, same workaround as `rust/chat-core` /
  `rust/sse-antigravity-quota`), part headers, content bytes, closing
  boundary, plus the returned `{body, boundary, contentType}` shape.
- `clearQoderUploadCache()` (:334) — intentional no-op export; ported as
  such.
- js_only: `rewriteQoderMessageAttachments` (:287) — async; needs
  `proxyAwareFetch`, `crypto.createHash`, module-level upload cache,
  injectable `uploadFn`. `__test__` export stays JS.

Evidence: `rust-anything record` → curated `cases.jsonl`;
`rust-anything diff` **135/135 match**; `rust-anything build` →
`qoder_attachments.node` built and loads via `index.cjs`.
