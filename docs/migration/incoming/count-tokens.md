# count-tokens — src/app/api/v1/messages/count_tokens/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/messages/count_tokens/` (`estimateAnthropicInputTokens`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 11/11, gate pass | RUST_PASS |

Notes: 11 cases re-recorded on this machine (was flagged stale after the
`root` fix — recording refreshed, still 11 cases, 1 TypeError: explicit
`null` body throws `Cannot read properties of null (reading 'messages')`;
`undefined`/missing → `{}` default via `$undefined` marker vs `Value::Null`).
UTF-16 code-unit lengths throughout (`String(v).length` semantics for
number/bool). `OPTIONS`/`POST` js_only (Response/request.json HTTP
boundary); POST delegates counting to the ported fn. `rust-anything build`,
`diff` 11/11 and `gate` all pass on rust-anything CLI v2.1.0. Crate dir
`rust/count-tokens`.
