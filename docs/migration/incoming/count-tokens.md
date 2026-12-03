# count-tokens — src/app/api/v1/messages/count_tokens/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/v1/messages/count_tokens/` (`estimateAnthropicInputTokens`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 11/11, gate pass | RUST_PASS |

Notes: 11 cases recorded (1 TypeError: explicit `null` body throws, `undefined`/missing → `{}` default — reproduced via `$undefined` marker vs `Value::Null`). UTF-16 code-unit lengths throughout. `OPTIONS`/`POST` js_only (Response/request.json HTTP boundary); POST delegates counting to the ported fn. Crate dir `rust/count-tokens`.
