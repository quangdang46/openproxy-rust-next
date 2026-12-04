# open-sse-shared-qoder — open-sse/shared/qoder/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/shared/qoder/` (7 files, 33 exports) | behavioral-spec — qoder area | local | yes (per-file crates) | per-crate diffs (see notes) | PARTIAL |

Notes: Coverage-map fragment. 6 of 7 files already have RUST_PASS crates;
`attachments.js` is the only uncovered file.

| File | Crate | Status |
|---|---|---|
| `constants.js` | `rust/qoder-constants` | RUST_PASS (diff 248/248, re-verified) |
| `contextTier.js` | `rust/qoder-context-tier` | ported |
| `cosy.js` | `rust/qoder-cosy` | ported |
| `encoding.js` | `rust/qoder-encoding` | ported |
| `queue.js` | `rust/qoder-queue` | ported |
| `sse.js` | `rust/qoder-sse` | ported |
| `attachments.js` | — | UNCOVERED |

`attachments.js` (~340 lines): exports `buildMultipartFile` (pure buffer
→ multipart bytes, line 56), `rewriteQoderMessageAttachments` (async,
uses `proxyAwareFetch` for http(s) image re-upload — IO, line 287),
`clearQoderUploadCache` (line 334), `__test__`. Mixed unit: the pure
multipart builder is bridgeable per-file; the fetch path stays js_only.
Follow-up: bridge `open-sse/shared/qoder/attachments.js` and split
exports. Note `src/lib/qoder/` is only re-export shims →
`docs/migration/incoming/lib-qoder-shims.md`.
