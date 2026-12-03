# tag-blocks — open-sse/utils/tagBlocks.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/utils/tagBlocks.js` (`findTagBlocks`) | behavioral-spec (open-sse utils area) | local | no (pending enable) | diff 220/220, gate fail (size only) | PARTIAL |

Notes: Windows verify: fingerprint refreshed via `record` + restored
curated cases.jsonl (220 kept); diff 220/220. Gate: all checks pass
EXCEPT `size` — 226 Rust lines vs 26 JS logic lines (8.7x > 3x). Justified
and pre-existing: the args are JS `RegExp` objects that cross the bridge
only as `{source, flags}` data, so port.rs re-implements `new RegExp`
flag validation, ToString coercion, UTF-16 `lastIndex`/`exec` offsets and
V8 TypeError/SyntaxError strings on top of the `regex` crate (documented
approximations in the port header: no look-around/backrefs, UTF-16 vs
code-point `.` matching, lone-surrogate lossy conversion). Not reducible
below ~3x without dropping recorded edge-case fidelity; same accepted
pattern as fix-account-fallback/fix-cursor-protobuf.
