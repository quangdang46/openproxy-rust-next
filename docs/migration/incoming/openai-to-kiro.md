# openai-to-kiro — open-sse/translator/request/openai-to-kiro.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/translator/request/openai-to-kiro.js` (`openaiToKiroRequest`) | behavioral-spec/04-core-engine/openai-to-kiro-request | local | n/a — dead scaffold | no port.rs / no lib.rs; no record or diff; Cargo.toml `name = "openai-to-commandcode"` | PARTIAL |

Notes: ABANDONED scaffold — likely a botched `bridge` copy of
`openai-to-commandcode` (Cargo.toml still says
`name = "openai-to-commandcode"`, description references
`openai-to-commandcode.js`). `src/` contains only generated wire/js/utf16
files plus `src/port/pinned.rs` — no `port.rs`, no `lib.rs`, so the crate
cannot compile. There is no `.rust-anything/` record dir; `cases.jsonl` +
`gen-cases.jsonl` + `pinned.json` exist but no recording was ever run.

The JS module path IS fully migrated — by the sibling crate
`rust/openai-to-kiro-request` (diff 202/202, gate pass; see its fragment and
the module-status.md row for `openai-to-kiro.js`, which the JS file already
delegates to via `rust-runtime/openai-to-kiro-request.js`). This crate is a
duplicate/superseded scaffold; recommend removal rather than porting.
