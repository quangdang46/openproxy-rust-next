# cli-api — cli/src/cli/api/
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `cli/src/cli/api/` (39 exports — all js_only) | behavioral-spec/01-cli-behavior | local | no (pending enable) | record 0 cases, gate fail (recording/behavior only — IO exports) | PARTIAL |

Notes: `client.js` (569 LOC, CommonJS `module.exports`) is the CLI's HTTP client: `makeRequest` (private) does `http`/`https` requests with `x-9r-cli-token` auth; the 38 exported functions are thin path wrappers over it (`getProviders`, `exchangeOAuthCode`, `getCombos`, `updateSettings`, …) plus `configure` (module-state mutation — bridge itself excludes it). Token derivation (`getCliToken`/`loadCliSecret`/`loadRawMachineId`, :37-66) needs fs + `node-machine-id` + crypto — IO/env. Every export performs or depends on network I/O → all js_only, correctly. Nothing pure is exported; `makeRequest`'s request/response envelope logic (`{success,data|error,statusCode}` shaping, :114-138) is private and a possible real-API follow-up only if the CLI ever needs a Rust HTTP layer. All other gate items pass.
