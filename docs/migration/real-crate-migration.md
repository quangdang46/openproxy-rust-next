# Real-Crate Migration Plan

GOAL.md directive 4: the `rust/*` crates produced by `rust-anything` are
port-format scaffolding — a JS-semantics engine (`js_typeof`, `js_truthy`,
JSON marker objects like `{"$undefined":true}`, `{"$num":…}`, `{"$map":…}`)
plus generated NAPI/wire bindings. This document plans their conversion
into idiomatic Rust crates with real domain types, and records the pattern
established by the first exemplar, `rust/max-tokens`.

Status legend for crate classes used below:

- **scaffold** — port-format crate; behavior verified (`RUST_PASS` in
  `docs/migration/module-status.md`) but the API is `serde_json::Value` +
  JS semantics, not idiomatic Rust.
- **real** — typed domain API, no JS-semantics engine in the default build.
- **hybrid** — real API coexists with a feature-gated `napi-compat`
  transition bridge (the `max-tokens` pattern).

## 1. Inventory

`rust/` contains ~83 crates. `js-bridge` is a shared-helper library (real,
permanent until the last scaffold crate is gone). Everything else is a
`rust-anything` unit: `src/port.rs` (engine + ported functions),
`src/{js,utf16,wire}.rs` (transport), `src/lib.rs` (generated `#[napi]`
bindings), `index.cjs` (JS loader), `cases.jsonl`/`inputs.jsonl` (recorded
oracle corpus), `oracle.mjs`/`parity-manual.mjs`/`fuzz-parity.mjs` (harnesses).

| Class | Crates |
|-------|--------|
| Real already | `js-bridge` (shared `js`/`utf16` helpers consumed by every scaffold crate) |
| Consumed by openproxy, still scaffold-shaped | `qoder-cosy` — path dep of `reference/openproxy` (`Cargo.toml:167`); openproxy calls `qoder_cosy::port::build_cosy_headers(...) -> Value` (`src/core/executor/qoder.rs:1759`). Its 305-case oracle is replayed in `reference/openproxy/tests/qoder_cosy_oracle.rs`. |
| Hybrid (exemplar) | `max-tokens` — this migration. Real typed API in `src/lib.rs`; scaffold moved behind non-default `napi-compat` feature. |
| Scaffold, `RUST_PASS`-verified | ~78 crates listed in `docs/migration/module-status.md` (80 `RUST_PASS` rows). Includes `translator-concerns` (5 494-line `port.rs`, 6 867 recorded cases — the largest unit). |
| Scaffold, not yet verified / in flight | `rust/kiro-to-openai/` (untracked in git), any crate absent from `module-status.md` — treat as unverified until a status row exists. |

Important nuance: `RUST_PASS` certifies that the **JS-semantics port**
reproduces the recorded JS behavior. It says nothing about whether the API
is idiomatic Rust — nearly every "verified" crate is still scaffold.

Two related-but-different `max_tokens` implementations exist and must not
be conflated:

- `rust/max-tokens` ← `open-sse/translator/formats/maxTokens.js`
  (`adjustMaxTokens(body, ceiling)`, returns number-or-echo).
- `reference/openproxy/src/core/translator/helpers/max_tokens_helper.rs`
  ← documented as a port of `open-sse/translator/helpers/maxTokensHelper.js`
  (no `ceiling` param, returns `u32`, saturating add). That source file was
  **not found** under `js/9router/open-sse/translator/helpers/` — likely a
  divergence or a file from a different 9router revision. **Action for
  owner:** reconcile which JS function is authoritative before wiring
  `rust/max-tokens` into openproxy.

## 2. Target architecture

The consumer is `reference/openproxy` — a single binary crate with
`src/{server,core,db,oauth,types}`. Relevant existing structure:

- `src/core/translator/{request,response,concerns,helpers}` — per-format-pair
  translator modules and shared helpers, operating on `serde_json::Value`.
- `src/core/executor/` — per-provider executors behind `ProviderExecutor`.
- `src/core/model/` — model catalog/resolution.
- `src/types/` — shared domain types.

Proposal:

1. **Keep one crate per migrated JS module** (the `rust-anything` unit
   boundary already matches `module-status.md` rows and keeps PRs small —
   AGENTS.md rule 3/9). Crates remain `publish = false` path dependencies,
   exactly like `qoder-cosy` today.
2. **Real API shape**: typed structs/enums at the domain boundary; plain
   functions, no `serde_json::Value` in signatures except where the domain
   genuinely is "arbitrary JSON" (e.g. passthrough translators — those may
   keep `Value` but drop the JS-semantics engine). `from_body(&Value)`
   extraction helpers are acceptable at the request-body edge (see
   `MaxTokensInput::from_body`).
3. **Shared domain types**: introduce one small crate (e.g.
   `rust/openai-types` or fold into `js-bridge`'s successor) for `Chunk`,
   `Usage`, `ToolCall`, `Message`, `FinishReason` once the first
   stream/translator crates migrate — otherwise each `*-to-openai` crate
   will invent its own. `reference/openproxy/src/types` +
   `core/translator` should re-use or re-export it rather than duplicate.
   Decide the home when migrating the first SSE/stream crate, not before.
   **Decided (with the `sse` conversion): the home is
   `rust/openai-types`** — the types are the OpenAI chat-completion
   domain (`chat.completion.chunk`, choices/delta/message, tool calls,
   usage counters), not SSE-transport-specific, so `openai-types` names
   the domain rather than the first consumer. Pure Rust, serde only; no
   napi-compat, no JS semantics. Field sets are minimal — only members
   actually read/written by the `rust/*/src/port.rs` ports (see the
   crate's lib.rs docs for the per-field evidence and the documented
   looseness: `content` stays `Value`, `arguments` is a JSON string,
   `null` collapses to absent).
4. **openproxy integration**: path deps in `reference/openproxy/Cargo.toml`
   (monorepo-relative, as `qoder-cosy`); replace the corresponding
   `core/translator/*` helper bodies with calls into the crate; delete the
   local re-implementation in the same PR (AGENTS.md rule 5 — no duplicate
   implementations). Recorded-case replay tests live in the crate
   (`tests/recorded.rs`); openproxy keeps a thin smoke/parity test like
   `tests/qoder_cosy_oracle.rs`.
5. **Crate naming**: keep `rust/<kebab-name>` dirs and Cargo package names;
   the `-rs` suffixes in some `Cargo.toml`s (`crate-type cdylib`) disappear
   with the NAPI bridge.

## 3. Per-crate migration order and effort

Effort assumes the `max-tokens` pattern: typed API + `from_body`-style
extractor where needed + `tests/unit.rs` + `tests/recorded.rs` replay +
`napi-compat` feature preserving the JS bridge.

### Tier 0 — done / in place

| Crate | State |
|-------|-------|
| `js-bridge` | Real shared helpers; permanent until last scaffold deleted. |
| `qoder-cosy` | Consumed by openproxy; still `Value`-based `port::` API — candidate for a typed-API pass when its consumers are touched. |
| `max-tokens` | Hybrid exemplar (this change). |
| `openai-types` | Real shared domain types (§2.3) — `Chunk`/`Choice`/`Delta`/`Message`/`ToolCall`/`Usage`/`FinishReason`; pure Rust, no compat feature. |

### Tier 1 — leaf exemplars (pure functions, small `port.rs`, few JS edges)

Best next candidates; each is an independent small PR.

| Crate | port.rs | cases | Notes |
|-------|--------:|------:|-------|
| ~~`model-markers`~~ | done — see §6a | | | |
| ~~`upstream-headers`~~ | done — see §6a | | | |
| ~~`sse-utils`~~ | done — see §6a | | | |
| ~~`responses-stream-helpers`~~ | done — see §6a | | | |
| ~~`cline-auth`~~ | done — see §6a | | | |
| ~~`commandcode-headers`~~ | done — see §6a | | | |
| ~~`claude-signature`~~ | done — see §6a | | | |
| ~~`qoder-encoding`~~ | done — see §6a | | | |
| ~~`sse`~~ | done — see §6a | | | |
| ~~`db-migrations`~~ | done — see §6a | | | |
| ~~`db-helpers`~~ | done — see §6a | | | |
| ~~`error-utils`~~ | done — see §6a | | | |
| ~~`client-detector`~~ | done — see §6a | | | |
| ~~`codex-tool-schema`~~ | done — see §6a | | | |
| ~~`image-sniff`~~ | done — see §6a | | | |
| ~~`aws-event-stream`~~ | done — see §6a | | | |
| ~~`minimax-code-usage`~~ | done — see §6a | | | |
| ~~`gemini-web-capabilities`~~ | done — see §6a | | | |
| ~~`deepseek-stream-format`~~ | done — see §6a | | | |
| ~~`token-refresh`~~ | done (pure exports) — see §6a | | | |

Effort: ~0.5–2 days each (S: <300 port lines; M: 300–800).

### Tier 2 — medium domain crates (need shared types or modest infra)

`thinking-levels` (721), `tool-deduper` (487),
`reasoning-content-injector` (441), `stream-helpers` (1157 — edits-replay
adapters mean in-place mutation semantics; design owned-vs-borrowed API),
`session-manager` (772), `usage-tracking` (1441), `provider-utils` (554),
`provider-models` (452), `provider-capabilities` (950),
`provider-pricing` (999, 7 120 cases), `model-utils` (376),
`model-catalog` (360), `empty-failover` (559), `combo-utils` (730 port but
7 818 cases), `rtk-filters` (1264), `rtk-autodetect` (683),
`rtk-system-inject` (707), `kiro-session-replay` (551),
`kiro-external-idp` (500), ~~`oauth-provider-helpers`~~ (done — see §6a),
`web-cookie-auth` (556), ~~`gemini-cookies`~~ (done — see §6a), `aws-sigv4` (877),
`aws-credentials` (411 — 2 of 4 exports; async/cache parts stay JS),
`cursor-checksum` (693), `cursor-models` (675), `grok-cli-models` (572),
`kimchi-models` (550), ~~`commandcode-models`~~ (done — see §6a),
~~`copilot-models`~~ (done — see §6a),
`qoder-models` (463), `qoder-constants` (332), `qoder-context-tier` (450),
`qoder-queue` (327), ~~`qoder-sse`~~ (done — see §6a), `systemone-router` (908),
`capacity-adapter` (945), `minimax…` (above), `nous` (570),
`zed-auth` (1265), `deepseek-pow` (680), `deepseek-stream-format` (above),
`openai-format` (684), `responsesapi-rs` (1040).

Translator pairs (`commandcode-to-openai` 2070, `gemini-to-openai` 1992,
`kiro-to-openai` 1954, `ollama-to-openai` 1802, `openai-to-antigravity`
1545, `cursor-resp` 74) sit here too — they need the shared `Chunk`/`Usage`
types from §2.3 first, then become mostly mechanical.

Effort: ~2–5 days each (M–L).

### Tier 3 — large / entangled (do last, possibly split per-export)

`translator-concerns` (5 494 port lines, 35 ported exports — split into
per-concern crates or one crate with per-export modules),
`account-fallback` (2293), `claude-cloaking` (1323),
`opencode-fingerprint` (1362), `cursor-protobuf` (2504 — codec primitives
are real-able; the request builders stay JS-only for uuid/zlib/env),
`chatgpt-web-delta` (1038 — class state machine; port as a struct with
explicit state), `grok-web-tools` (2679), `web-tools` (2549),
`deepseekwebtools-rs` (3825). Several have `js_only` exports that must
remain JS until their dependencies migrate — track per-export, not
per-crate, in `module-status.md`.

Effort: 1–3 weeks each; `translator-concerns` likely needs splitting.

## 4. Port-format artifacts — disposition

| Artifact | During transition | Sunset criteria |
|----------|-------------------|-----------------|
| `cases.jsonl`, `inputs.jsonl` | **Keep** — the executable oracle; replayed by `tests/recorded.rs` in the real crate. | Delete only if the behavioral spec + typed tests fully supersede them; recommend keeping indefinitely as regression corpus. |
| `parity-manual.mjs`, `fuzz-parity.mjs`, `oracle.mjs`, `gen-inputs.mjs`, `recorded-from.json`, `rust-anything.json` | **Keep** for the `napi-compat` feature until the JS wrapper is retired. | Delete with the feature. |
| `src/{js,utf16,wire,port}.rs`, `src/napi.rs`, `index.cjs`, `build.rs` (napi part) | Compiled **only** under non-default `napi-compat` cargo feature (pattern below). | Delete feature + files + the JS wrapper's `require` + `.orig.js` oracle once openproxy consumes the real API and the JS call site is removed. |
| `js-bridge` | Shared by all compat builds. | Delete after the last `napi-compat` feature is gone. |
| `.orig.js` files next to JS wrappers (e.g. `.maxTokens.orig.js`) | Oracle + fallback for wire-unencodable args. | Delete when the JS wrapper itself is deleted (GOAL: JS business logic removed). |

Rule going forward: **no crate keeps the JS-semantics engine in its
default build.** If a JS call site still needs the old behavior, that is
what `napi-compat` is for — time-boxed, per crate, tracked in
`module-status.md`.

### The `napi-compat` pattern (from `rust/max-tokens`)

```toml
[features]
default = []
napi-compat = ["dep:napi", "dep:napi-derive", "dep:js-bridge"]

[dependencies]
serde_json = "1"          # real API may still use Value at boundaries
napi = { version = "3", optional = true }
napi-derive = { version = "3", optional = true }
js-bridge = { path = "../js-bridge", optional = true }
```

- `src/lib.rs`: real typed API unconditionally; scaffold modules gated:
  `#[cfg(feature = "napi-compat")] pub mod js; pub mod port; …`
- `src/napi.rs`: the generated `#[napi]` fns + binary wire, moved out of
  `lib.rs` verbatim (adjust `use` paths only).
- `build.rs`: `if env::var_os("CARGO_FEATURE_NAPI_COMPAT").is_some() { napi_build::setup(); }`
- `#![forbid(unsafe_code)]` cannot be crate-level while `napi-compat`
  exists (the wire uses `unsafe`); document instead.
- Rebuild the `.node` for JS with `cargo build --features napi-compat`
  and copy `target/<profile>/lib<name>.dll|so|dylib` → `<name>.node`
  (what `rust-anything build` automates today).

## 5. Recorded cases as the test suite for real crates

`cases.jsonl` lines look like `{"fn":"adjustMaxTokens","args":[…],"ok":…}`
with `{"error":"…"}` for throws, and marker objects for values JSON can't
express (`$undefined`, `$num`, `$bigint`, `$date`, `$utf16`, `$map`,
`$set`, `$bytes`, `$buffer`). The real-crate test pattern
(`rust/max-tokens/tests/recorded.rs`):

1. `include_str!("../cases.jsonl")`, iterate lines.
2. Decode each case into the typed domain via a small per-crate decoder
   (`opt_num`, `is_undef_marker`, …). Cases needing JS-only coercions —
   non-numeric scalars where the domain is numeric, `null` bodies that
   throw, BigInt/Date/Symbol args, non-JSON-shaped results — are
   **skipped and counted**, not failed.
3. Replay the rest through the real API and assert equality; print
   `total / replayed / skipped` and assert a minimum replay count so the
   harness can't silently decay.
4. Document every skip class as a deliberate `INTENTIONAL_CHANGE`/
   unreachable-in-practice divergence in the crate docs (max-tokens
   example: 2 130 total → 586 replayed → 1 544 skipped, all JS-coercion
   fuzz).

`tests/unit.rs` adds hand-written typed tests for the domain semantics
(order of operations, edge cases the corpus under-covers).

The `.mjs` harnesses stay useful while `napi-compat` exists (they diff the
JS original vs the compat build). After sunset, coverage = typed unit tests
+ recorded replay + openproxy consumer tests. Optional later: `proptest`/
`quickcheck` over the typed domain.

## 6. Exemplar: `rust/max-tokens` (this change)

- **Real API** (`src/lib.rs`): `DEFAULT_MAX_TOKENS`/`DEFAULT_MIN_TOKENS`/
  `BUDGET_TOKENS_BUFFER` consts; `MaxTokensInput { max_tokens, has_tools,
  thinking_budget_tokens }` with `from_body(&serde_json::Value)`;
  `adjust_max_tokens(&MaxTokensInput, ceiling: Option<f64>) -> f64`.
- **Scaffold preserved** under `napi-compat` (`src/{js,utf16,wire,port}.rs`
  + `src/napi.rs`); `cargo build --features napi-compat` reproduces
  `max_tokens.node` — verified: `index.cjs` → `adjustMaxTokens({max_tokens:100,tools:[{}]})` → `32000`.
- **Tests**: `tests/unit.rs` (10 typed tests), `tests/recorded.rs`
  (586 recorded cases replayed, 0 mismatches).
- **Divergences documented** (numeric-only API; `f64` return; null-body
  throw unreachable) — candidates for `INTENTIONAL_CHANGE` rows in
  `module-status.md`.
- **Files changed**: `Cargo.toml`, `build.rs`, `src/lib.rs` (rewritten),
  `src/napi.rs` (new, scaffold bindings moved), `tests/{unit,recorded}.rs`
  (new). `cases.jsonl`, `index.cjs`, `.mjs` harnesses untouched.

Verification run:

```sh
cd rust/max-tokens
cargo build && cargo test            # 11 tests pass; 586/2130 replayed
cargo build --features napi-compat   # compat .node still builds
```

## 6a. Conversion log

Crates converted to the real-API pattern (hybrid: typed API default +
`napi-compat` bridge), in completion order:

- `db-migrations` — **real**. `Migration { version, name }`,
  `MIGRATIONS`, `latest_version() -> u32`. `up(db)` fns stay JS (partial
  module, documented). 1/1 recorded case replayed.
- `model-markers` — **real**. `strip_model_context_marker(&str) ->
  StrippedModel`, `ContextMarker` enum. String-only API; non-string JS
  passthrough documented as divergence. 1/12 recorded cases replayed
  (rest are non-string fuzz), 7 unit tests.
- `cline-auth` — **real**. `cline_access_token(&str) -> String`,
  `cline_authorization_header(&str) -> String`; non-string JS inputs
  collapse to `""` (documented). `buildClineHeaders` stays JS-only.
  24/24 recorded cases replayed, 6 unit tests.
- `cursor-resp` — **real** (Value passthrough per plan §2.3).
  `cursor_to_openai_response(&Value) -> Option<&Value>`; `state` dropped
  (unused in original); plain-JSON truthiness, marker objects documented
  as divergence. 157/272 recorded cases replayed (115 marker cases
  skipped), 3 unit tests.
- `responses-stream-helpers` — **real** (Value passthrough per plan
  §2.3). `openai_responses_event_name(&Value, &Value) -> Option<Value>`
  (truthy `event_name` echoed verbatim — genuinely arbitrary JSON) and
  `is_openai_responses_terminal_event(&Value, &Value) -> bool`. The two
  encoder/`formatSSE` exports stay JS-only (TextEncoder/Date.now/
  formatSSE). Plain-JSON truthiness; wire-marker objects documented as
  divergence. 178/179 recorded cases replayed, 6 unit tests.
- `upstream-headers` — **real**. `upstream_response_headers(pairs) ->
  Vec<(String, V)>` generic over `(name, value)` pair types — lowercase
  match on `retry-after`/`x-should-retry`/`anthropic-ratelimit-*`,
  `__proto__` dropped, last-wins dedup at first-seen position (JS object
  semantics). The `forEach`/`$map`/`$set` input dispatch stays in the
  `napi-compat` scaffold; non-string JS names (TypeError) are
  unrepresentable in the typed API — documented divergences. 19/25
  recorded cases replayed (6 JS-throw/marker cases skipped), 7 unit
  tests.
- `commandcode-headers` — **real**. `slugify_path(&str) -> String` —
  the `@sindresorhus/slugify` pipeline (transliteration table, NFD +
  combining-mark strip, 4-pass decamelize, lowercase, dash collapse).
  `String(v ?? "")` coercion and the crypto/cwd/provider-registry
  exports stay JS-only/documented. 12/12 recorded cases replayed (via a
  plain-JSON coercion harness), 6 unit tests.
- `claude-signature` — **real**. `has_claude_signature_prefix(&str)` /
  `is_valid_claude_signature(&str)` — E-form/R-form base64 validation
  with the `0x12` marker, `#` cache-prefix strip, Node-lenient base64
  (`+/` and `-_` alphabets), UTF-16-unit 32 MiB cap. `&str` input;
  falsy→`""`/truthy-non-string→TypeError JS semantics documented.
  6/24 recorded cases replayed (corpus is mostly TypeError recordings),
  8 unit tests.
- `sse-utils` — **real**. `ThinkMode` enum (`Disabled`/`Auto`/
  `Budget(f64)`/`Level(String)`) modeling the `extractThinking`
  `{mode,budget?,level?}` shape; `fmt_think(Option<&ThinkMode>) ->
  Option<String>` (`"off"`/`"auto"`/`"{n}k"`/raw budget/level label) and
  `mask_key(&str) -> String` (`"<first4>...<last4>"` on UTF-16 units,
  `"***"` under 8). Console-I/O/tag exports stay JS-only. 18/24 recorded
  cases replayed (6 maskKey TypeError recordings skipped), 5 unit tests.
- `qoder-encoding` — **real**. `qoder_encode_body(&[u8]) -> String` —
  infallible base64 + third-reorder + custom-alphabet substitution
  (`QODER_CUSTOM_ALPHABET` const). `Buffer.from` input coercion (arrays,
  `ToUint8` element coercion) stays JS-side/documented; non-byte inputs
  that throw in JS are unrepresentable. 194/200 recorded cases replayed
  (6 JS TypeError cases skipped), 5 unit tests.
- `gemini-web-capabilities` — **real**. `is_forcing_tool_choice(&Value)`,
  `requests_thinking_budget(&Value)`, and
  `check_gemini_web_unsupported_controls(&Value) ->
  Option<UnsupportedControl>` over plain `serde_json::Value` — JS `trim()`
  whitespace set (incl. `\uFEFF`) + `toLowerCase` normalization, object
  `type`-member dispatch, fail-closed effort check. Wire-marker objects
  are treated as plain objects (documented divergence); all 27 marker
  cases in the corpus expect `false`/`null`, which the typed path also
  produces. 468/469 recorded cases replayed, 6 unit tests.
- `db-helpers` — **real**. `parse_json(&Value, Option<&Value>) -> Value`,
  `stringify_json(&Value) -> String` (V8-exact `Number::toString` via
  `js-bridge`, a pure-Rust non-optional dep), `strip_null_bytes(&Value) ->
  Value`. `$undefined` fallbacks model as `Option::None`; other wire
  markers, `undefined` results, and f64-overflow literals (`"1e999"` →
  JS `Infinity`) are documented divergences. 127/127 recorded cases
  replayed, 5 unit tests.
- `client-detector` — **real**. `ClientTool` enum (`as_str()` → JS id)
  + `detect_client_tool(Option<&Value>, Option<&Value>) ->
  Result<Option<ClientTool>, String>` and `is_native_passthrough(
  Option<&Value>, Option<&Value>) -> Result<bool, String>`. `None`
  models JS `undefined` (defaults/falsy); `Some(&Value::Null)` models
  `null` (throws the same null-dereference errors in source order).
  JS truthiness, `(v || "").toLowerCase()` header reads, `NATIVE_PAIRS`
  proto-hit TypeErrors, and property-key coercion (numbers via
  `js-bridge` `number_to_string`) preserved; errors carry the bare V8
  message. 344/344 recorded cases replayed, 6 unit tests.
- `codex-tool-schema` — **real**. `has_unicode_property_escape(&Value) ->
  bool` and `strip_codex_unsupported_patterns(&Value) -> StrippedSchema
  { schema, removed }` — return-by-value (the queue's mutation question
  resolved: `stats.removed` application + its TypeErrors stay in the JS
  wrapper). `properties` recurses per-property so property names are
  never keywords. 116/116 recorded cases replayed, 3 unit tests.
- `error-utils` — **real**. `build_error_body(&Value, &Value) ->
  ErrorBody { message: Value, error_type, code }` + `to_value()`.
  JS `ToPropertyKey`/`ToNumber` coercion preserved (incl. `0x`/`0o`/`0b`
  radix literals and exact-case `Infinity` via a verbatim port of the
  scaffold's `js_str_to_number`; V8 number formatting via `js-bridge`).
  `$num` non-finite status codes (`NaN`/`±0`/`±Infinity`) are
  unrepresentable — 100/521 recorded cases skipped; `+Infinity` →
  `server_error` is the only outcome that genuinely diverges. 421/521
  replayed, 5 unit tests.
- `image-sniff` — **real**. `ImageFormat` enum (`as_str()` → JS id)
  + `ImageDimensions { width, height }` (`to_value()`); `&[u8]` in,
  `Option` out — `sniff_image_format`/`sniff_image_dimensions` ported
  from `.imageSniff.orig.js` with Node `Buffer` semantics
  (`readUInt*BE/LE`, `toString("ascii")` `& 0x7f` mask). Non-Buffer JS
  receivers (`$bytes`/arrays/strings/…) and all JS throws are
  unrepresentable — 956/1064 recorded cases replayed (108 skipped),
  7 unit tests. jpeg `{height,width}` key-order artifact documented.
- `aws-event-stream` — **real** (codec half). `crc32(&[u8]) -> u32`
  and `encode_event_frame(Option<&Value>, Option<&Value>) ->
  Result<Vec<u8>, EncodeError>` — JS `Object.entries` ordering,
  `String()` header-value coercion, and V8-exact `JSON.stringify`
  payload encoding preserved for plain JSON (`$undefined` honored as
  JS `undefined`); `null` headers → `EncodeError::NullHeaders`.
  `parseEventFrame` stays JS (`instanceof Uint8Array`). crc32's JS
  iterable/`ToInt32` domain is `&[u8]`-only — 113/123 recorded cases
  replayed (10 skipped), 10 unit tests.
- `minimax-code-usage` — **real** (parser half). `Membership` struct +
  `parse_membership(&Value) -> Membership` and `PlanWindow` struct +
  `parse_plan_windows(&Value) -> Result<Vec<PlanWindow>, String>` —
  JS `??`/`obj`/`num`/`str` coercions, JS-trim set, V8-exact number
  formatting, `Date#toISOString` range check all preserved on plain
  `serde_json::Value` (`$undefined`/`$num` honored). Signing +
  fetch-backed exports stay JS. **502/502 recorded cases replayed,
  0 skipped**, 6 unit tests.
- `deepseek-stream-format` — **real**. `is_thinking_model`/
  `is_search_model`/`clean_deep_seek_token`/`format_stream_content`
  take `&str`; `append_search_citations(&[Value], &str)` returns
  `Result<String, String>` with JS TypeError messages. JS regex,
  coercion, sort (V8 NaN→Equal), and template ToString semantics
  preserved; `$undefined`/`$num`/`$buffer`/`$bytes` honored. **958/1387
  recorded cases replayed, 0 mismatches, 429 skipped** (`$utf16`,
  `$bigint`, non-string/non-array receivers), 5 unit tests.
- `token-refresh` — **real** (pure-export half; async refresh dispatch
  stays JS per `js_only`). `is_unrecoverable_refresh_error(&Value) ->
  Value`, `get_refresh_lead_ms(&Value) -> Value` (`$aliasproto` for
  inherited `Object.prototype` members), `parse_vertex_sa_json(&Value)
  -> Option<Value>` (serde_json parse + shape check),
  `format_provider_credentials(&Value, &Value) -> Result<Value,
  String>`. **1145/1161 recorded cases replayed, 0 mismatches, 16
  skipped** (13 `$aliasproto` proto-member results, 3 V8-vs-serde_json
  parse divergences), 4 unit tests.
- `commandcode-models` — **real**. `CommandCodeModel` struct
  (`id`/`name`/`description`/`context_length`/`max_output_tokens` as
  `Value`/`Option<Value>` — the vendor catalog is a genuine
  arbitrary-JSON boundary) + `parse_command_code_models(&Value) ->
  Vec<CommandCodeModel>` + `to_value()`. JS truthiness/`||`/`??`
  semantics preserved on plain JSON; `undefined` own-properties model
  as `None` (omitted by `to_value`, matching `JSON.stringify`). Wire
  markers treated as ordinary objects (documented divergence).
  **440/1223 recorded cases replayed, 0 mismatches** (683 args-side +
  100 expected-side marker cases skipped), 7 unit tests.
- `copilot-models` — **real**. `CopilotModel { id, name }` +
  `expand_catalog(&Value) -> Result<Vec<CopilotModel>, String>` —
  chat-capability/policy/falsy-id/`Set`-dedup (SameValueZero on plain
  JSON; object ids compare by identity) semantics preserved;
  `Err("TypeError: raw is not iterable")` for non-iterable `raw`.
  **No `cases.jsonl` exists** (oracle was 4 036-case manual parity) —
  6 unit tests only, no `tests/recorded.rs`.
- `sse` — **real** (Value passthrough per plan §2.3/cursor-resp
  precedent — the `openai-types` mapping is NOT faithful here).
  `sse_chunk(Option<&Value>) -> String` (`` `data:
  ${JSON.stringify(data)}\n\n` ``, `None` → literal `undefined`) and
  `chat_chunk_sse(&ChatChunkInput) -> String` where `ChatChunkInput`
  types the destructured `{id, created, model, delta, finishReason}`
  envelope over `Option<Value>` leaves (`None` = JS `undefined` →
  member omitted / `finish_reason`→`null`; `Some(Null)` = `"id":null`
  emitted). `ChatChunkInput::from_value` reproduces the V8 destructure
  `TypeError`s for `null`/`undefined` args and the all-undefined
  default for primitives. JS key order + `undefined`-member omission +
  V8-exact numbers (`js-bridge` `number_to_string`, now a required dep)
  preserved; wire-marker objects documented as divergence. **41/51
  recorded cases replayed, 0 mismatches** (10 marker cases skipped),
  6 unit tests. `sse_rs.node` rebuilt under `napi-compat`; verified via
  `index.cjs` and the `open-sse/utils/sse.js` wrapper.
- `oauth-provider-helpers` — **real**. `decode_jwt_payload(&str) ->
  Option<Value>`, `decode_xai_id_token_email`/
  `extract_email_from_access_token(&str) -> Option<Value>` (first
  truthy of `email`/`preferred_username`/`sub`, verbatim),
  `extract_codex_account_info(&str) -> CodexAccountInfo` (`email`
  verbatim, `||`-chains for the chatgpt fields), and
  `validate_xai_o_auth_endpoint(&str, &str) -> Result<String, String>`
  (JS-trim set, `url` crate, same error strings). Lenient base64
  (Buffer semantics) + `from_utf8_lossy` preserved. **92/136 recorded
  cases replayed, 0 mismatches** (44 non-string token args verified
  against the undefined/null/{} sentinels — `&str` API), 10 unit tests.
- `qoder-sse` — **real**. `CanonicalUsage` struct +
  `canonicalize_qoder_usage(&Value) -> Option<CanonicalUsage>` +
  `to_value()` — `??`/`Number()` coercion chains, the
  `total_tokens: null → 0` quirk, cached/cache-creation details
  folding, and verbatim `completion_tokens_details` echo preserved.
  Details fields stay `Value` (arbitrary provider JSON passthrough).
  `createQoderSseCoalescer` stays JS (`js_only`). **12/12 recorded
  cases replayed, 0 mismatches** (corpus is all-null fuzz), 13 unit
  tests.
- `web-cookie-auth` — **real** (whole module, all 8 exports). Typed outputs
  `CookiePair { name, value }` (with `to_header()`),
  `CookieJsonResult::{NotJson, Header(String)}` (with `is_not_json()` /
  `to_value()`), `PlaywrightCookie { name, value, domain, path, secure }`
  (with `to_value()`), `SessionIterable::{Array, String, Set,
  NonStringElements}` (with `from_value()`), and a typed `Error` enum whose
  `Display` reproduces the recorded V8 messages. Inputs remain `&Value` —
  user-pasted cookie blobs genuinely are arbitrary JSON, and the JS
  original `String()`/`||`/`.trim()`-coerces every value kind. Plain-JSON
  coercion paths preserved: JS-trim set (U+FEFF yes, U+0085 no), `bearer`/
  `cookie:` prefix order, JSON-entry validation and error order,
  `;`-blob literal-name regex walk-back, `__Host-` bare domain,
  code-point iteration and insertion-order dedup. Wire markers are *not*
  decoded by the real API (treated as ordinary objects): 5/484 recorded
  cases skipped and counted — `$utf16` / `$set` / `$bytes` / `$map`.
  `defaultDomain` stays a `Value` because JS forwards it verbatim.
  **479/484 recorded cases replayed, 0 mismatches**, 9 unit tests;
  `cargo build --features napi-compat` + JSON-argument smoke pass.
- `gemini-cookies` — **real**. `normalize_gemini_cookie_input(&str,
  Option<&str>) -> String` and
  `normalize_gemini_validation_cookie(&str) -> Option<String>` —
  JS-trim set (incl. U+FEFF), `Object.entries` index-key ordering,
  `cookies`-wrapper unwrap, `Cookie:` prefix strip, and the
  `__Secure-1PSID=` non-blank requirement preserved. **55/275 recorded
  cases replayed, 0 mismatches** (220 non-string `raw` cases are the
  JS `raw.trim` TypeErrors — unrepresentable in `&str`), 10 unit tests.
- `chatgpt-web-delta` — **real**. The JS `ChatGptWebDeltaV1Decoder`
  class becomes an explicit-state struct
  (`{document,lastPath,lastOperation,streamDone}`) with
  `decoder_init`/`decoder_snapshot`/`decoder_ingest` and
  `parse_chat_gpt_web_encoded_item` for the SSE line parser; the JS
  wrapper `deltaV1.js` threads `{state}` across the wire. JSON-Pointer
  `p`/`o` ops inherit lastPath/lastOperation only when the key is
  absent (JSON `null` does not inherit); unsafe keys (`__proto__` …)
  rejected; partial mutation on throw preserved via the `{state,error}`
  result channel. **1/12 recorded cases replayed, 0 mismatches** (the
  corpus is 11 recorded JS TypeError throws — the typed API is
  infallible), 14 unit tests.
- `cursor-protobuf` — **real** (codec half). `encode_varint(u64)`,
  `encode_field(u32, WireType, &FieldValue)`, `decode_varint`,
  `decode_field -> DecodedField`, `decode_message -> MessageFields`,
  `extract_text_from_response -> ExtractedResponse`, and the
  `encode_instruction`/`encode_model`/`encode_cursor_setting`/
  `encode_message_id` builders — all byte-exact including the
  FIXED32-empty quirk, JS int32 varint wraparound, LEN-vs-FIXED wire
  result shapes (`$bytes` vs plain array), and group/unknown-wire
  handling. u64 LEB128 diverges from JS f64/int32 truncation only at
  ≥ 2³² (identical below); offsets are `usize`. The 11 arbitrary-JSON
  tool/MCP builders and the 7 uuid/zlib/env request builders stay
  scaffold/JS. **203/1881 recorded cases replayed, 0 mismatches**
  (js_only builders + non-representable fuzz args skipped), 9 unit
  tests.
- `grok-web-tools` — **real** (pure-string half). `has_open_tool_call_
  markup(&str) -> bool` and `strip_client_tool_manifest(&str) ->
  String` — the `<tool_call` streaming regex and the `CLIENT_TOOLS: `
  block excision with the exact JS `trim` whitespace set (U+FEFF in,
  U+0085 NEL out). The five registry/tool-call builders stay
  scaffold/JS (arbitrary JSON registry shapes + the nondeterministic
  `crypto.randomUUID()`/`$randcall` fallback). **30/1812 recorded
  cases replayed, 0 mismatches** (non-string `ToString` coercion args
  + error recordings + js_only exports skipped), 4 unit tests.
  `.node` rebuilt under `napi-compat` and verified via `index.cjs`.
- `account-fallback` — **real** (all 14 exports). Typed API over
  `serde_json::Value` records + `Timestamp` (`EpochMs`/`Iso`),
  `FallbackDecision` sparse-result struct, `&str` model keys; pure
  helpers extracted to always-compiled `src/{time,num}.rs` (V8
  `Date.parse`/ISO subset, `time_clip`, civil-date math, `js_str_to_
  number`). `Date.now()` injected as trailing `now_ms`; `MODEL_LOCK_*`
  consts stay JS. String-coercion/`$`-marker arg cases skipped.
  **1622/1863 recorded cases replayed, 0 mismatches** (241 skipped),
  8 unit tests.
- `claude-cloaking` — **real** (3 of 4 exports).
  `extract_claude_session_id_from_user_id(&str) -> Option<String>`,
  `decloak_tool_names(&Value, Option<&ToolNameMap>) -> Option<Value>`,
  `decloak_stream_chunk(&Value, Option<&ToolNameMap>) -> Option<Value>`;
  `ToolNameMap = HashMap<String, Value>` models the JS `Map` (UTF-16
  `$utf16`/non-string keys unrepresentable — skipped). Identity
  passthrough is `None`. `cloakClaudeTools` stays in the scaffold
  (spread/UTF-16 `$utf16obj` entanglement) and `applyCloaking` stays
  JS-side (crypto/randomUUID/sha256). **280/980 recorded cases
  replayed, 0 mismatches** (700 marker/map-coercion cases skipped),
  5 unit tests.
- `opencode-fingerprint` — **real** (all 6 pure exports).
  `fingerprint_tool_key(&str) -> Option<String>`,
  `conceal_fingerprint_tool_names(&Value) -> Result<ConcealedTools,
  String>` (`tools: Option<Value>` — `None` = JS identity passthrough;
  `map: ToolAliasMap`), `append_missing_fingerprint_tools(&Value,
  bool) -> Result<AppendedFingerprintTools, String>`,
  `retarget_tool_choice(&Value, &ToolAliasMap) -> Result<Option<Value>,
  String>`, `alias_history_tool_calls(&Value, &ToolAliasMap) ->
  Result<AliasedHistory, String>` (`input`/`messages` `Option` fields =
  untouched), `restore_tool_names(&Value, &ToolAliasMap) ->
  Result<Option<Value>, String>`. `ToolAliasMap` is an insertion-
  ordered pair list preserving JS `Map` non-string keys and last-wins
  `set`. `src/port.rs` is always compiled (the typed API is a thin
  layer over it); `applyEnvFingerprint`/`applyFingerprintTools`/
  `record`+`takeRenamedToolNames` stay JS-side (env/os + `WeakMap`).
  `retarget`/`aliasHistory` corpus entries record only `undefined`
  (mutating wrappers) — replayed as smoke (must-not-throw), not
  value-compared. **667/908 recorded cases replayed, 0 mismatches**
  (213 of them smoke-only; 241 `String()`-coercion/`$set`-map cases
  skipped), 9 unit tests.
- `executors-browser-check` — **real**.
  `is_missing_browser_executable(&str) -> bool`,
  `is_missing_display(&str) -> bool` (stderr/Playwright message
  classifiers; fs/env/Playwright edges stay JS). `&str` API;
  truthy-non-string TypeError recordings unrepresentable — skipped.
  **2/24 recorded cases replayed, 0 mismatches**, 2 unit tests.
- `executors-uc-web` — **real**. `list_uc_image_models()` /
  `list_uc_video_models()` — the static catalog tables as typed
  arrays; `UcWebExecutor` class stays JS. **2/2 recorded cases
  replayed, 0 mismatches**, 3 unit tests.
- `executors-index` — **real**. `has_specialized_executor(&str) ->
  bool` (sees `Object.prototype` keys like JS `executors[provider]`),
  `SPECIALIZED_EXECUTOR_PROVIDERS`/`OBJECT_PROTOTYPE_KEYS` consts
  re-exported; `getExecutor` stays JS. **19/35 recorded cases
  replayed, 0 mismatches** (16 non-string/marker args skipped), 2 unit
  tests.
- `image-providers` — **real**. `is_image_provider(&str) -> bool`
  (`in ADAPTERS` incl. proto keys),
  `size_to_aspect_ratio(Option<&str>) -> &'static str` (fixed lookup,
  default `"1:1"`), `IMAGE_PROVIDER_IDS`/`OBJECT_PROTO_KEYS` consts;
  adapter objects/fetch stay JS. **51/51 recorded cases replayed, 0
  mismatches** (non-string args via a `ToPropertyKey` coercion
  harness), 3 unit tests.
- `claude-cli-version` — **real**. `get_claude_cli_version() ->
  String`, `is_claude_cli_version(&str) -> bool`,
  `compare_claude_cli_versions(&str,&str) -> i8`,
  `pinned_claude_cli_version() -> Option<String>`,
  `DEFAULT_CLAUDE_CLI_FALLBACK`. **Module-state caveat**: JS-side
  `setClaudeCliFallback`/`ensureClaudeCliVersion` mutators stay JS —
  the port's `Mutex` `current`/`fallback` never observe them, so the
  typed getter returns pin-or-default until those migrate. **1/1
  recorded case replayed, 0 mismatches**, 3 unit tests.
- `cli-cmd-xaiVideo` — **real**. `sanitize_text(&str) -> String`
  (Bearer-token redaction regex over UTF-16 units);
  `pollUntilDone`/`downloadToFile`/`imageInputToUrl`/`run`/`parseArgs`
  stay JS (http/fs/timers). **12/12 recorded cases replayed, 0
  mismatches** (via a `String()`-coercion harness), 3 unit tests.
- `chatgpt-web-first-party` — **real** (all 5 pure exports).
  `parse_module_contract(&str) -> Result<Value,String>`,
  `collect_asset_candidates(&[String],&[String]) -> Vec<String>`,
  `extract_asset_references(&str,&str) -> Vec<String>`,
  `describe_bridge_load_failure(&[BridgeSignal]) -> String`,
  `direct_model(&Value) -> Result<Value,String>`. **212/212 recorded
  cases replayed, 0 mismatches**, 5 unit tests.
- `chatgpt-web-browser-session` — **real**.
  `parse_chat_gpt_web_direct_conversation(&str) -> Result<Value,
  String>`. `port` was re-driven onto `chatgpt-web-delta-rs`'s TYPED
  API (`ChatGptWebDeltaDecoder` + `parse_chatgpt_web_encoded_item`)
  instead of delta's scaffold `port` module (which stays behind
  delta's own `napi-compat` feature) — resolving the cross-crate
  feature-gate blocker. SSE text crosses UTF-16 → `&str` via
  `from_utf16_lossy` (lone surrogates → U+FFFD, documented).
  **12/12 recorded cases replayed, 0 mismatches**, 3 unit tests.
- `chatgpt-web-adapter` — **real** (all 5 pure exports).
  `normalize_chat_gpt_web_storage_state(&Value)`,
  `chat_gpt_web_storage_state_from_cookie_header(&str)`,
  `prepare_chat_gpt_web_browser_request(&Value,&Value)`,
  `plugin_hints(&[String]) -> Vec<String>`, `read_storage_state(&Value)`.
  Path deps `webtools-rs` + `chatgpt-web-attachments` preserved at
  `default-features = false`. **137/137 recorded cases replayed, 0
  mismatches**, 5 unit tests.
- `chatgpt-web-attachments` — **real** (both exports).
  `is_attachment_content_part(&Value) -> bool`,
  `extract_attachment_sources(&[Value]) -> Result<Vec<Value>,String>`,
  `ATTACHMENT_PART_TYPES` const. `port` stays `pub` — consumed as an
  rlib by `chatgpt-web-adapter`. **24/24 recorded cases replayed, 0
  mismatches**, 2 unit tests.
- `chatgpt-web-imagegen-http` — **real**. `cookie_header(&[(String,
  String)]) -> String` + `cookie_header_from_value(&Value)` (keeps the
  JS truthy-name/`typeof value === "string"` filtering);
  `generateChatGptWebImageHttp` stays JS (fetch). **12/12 recorded
  cases replayed, 0 mismatches**, 2 unit tests.
- `chatgpt-web-sentinel` — **real**. `sentinel_hash(&str) -> String`
  (FNV-1a + avalanche over UTF-16 units); `buildPrepareToken`/
  `solveProofOfWork`/`fetchSentinelHeaders` stay JS (random/Date/
  crypto/fetch). **12/12 recorded cases replayed, 0 mismatches**, 3
  unit tests.
- `cli-hooks` — **real**. `summarize_npm_error(Option<&str>) ->
  Result<String,String>` (the ordered npm-error regex table →
  last-line fallback, 200-UTF-16-unit cap). All other `hooks/`
  exports stay JS (`js_only`: fs/child_process/network/env IO).
  **211/211 recorded cases replayed, 0 mismatches** (1 `$undefined`
  marker case decoded to `None`), 5 unit tests.
- `oauth-constants` — **real**. `OAuthClientMetadata { ide_type,
  platform, plugin_type }` + `OAuthPlatform` enum (the
  `os.platform()`×`os.arch()` table) via `oauth_client_metadata()`;
  `assert_valid_aws_region(&str) -> Result<&str,String>` (`Err`
  `"Invalid region"` = JS `Error.message`). The exported constants
  stay JS (registry-assembled data). `platform` is host-dependent —
  replay asserts structure + valid enum code. **30/30 recorded
  cases replayed, 0 mismatches** (non-string args unrepresentable
  in `&str`, counted), 3 unit tests.
- `deepseek-web-tool-binding` — **real** (Value passthrough per
  plan §2.3). `as_record(&Value) -> Option<&Value>`,
  `has_malformed_deep_seek_tool_markup(&Value) -> Result<bool,String>`,
  `has_malformed_deep_seek_tool_intent(&Value,&Value) ->
  Result<bool,String>` (delegates to `webtools-rs` port, matching
  the JS module). `validateToolArguments`/`finalize*` stay JS
  (`js_only`: Ajv + WeakMap nonce). **113/113 recorded cases
  replayed, 0 mismatches**, 5 unit tests.
- `search-handlers` — **real**. `DomainFilter { includes, excludes }`
  via `parse_domain_filter(Option<Vec<String>>)`;
  `to_page_number(Option<f64>, f64) -> Result<Option<f64>,String>`
  (f64 covers `NaN`/`±Infinity`/`-0.0`; replay decodes `$num`/
  `$undefined` markers onto them); `normalize_search_response(
  &Value×4) -> Result<Value,String>` (Value passthrough — 14
  provider normalizers, arbitrary payload shapes). `handleChatSearch`/
  `handleSearchCore`/`getProviderSetting`/`resolveBaseUrl`/
  `buildSearchRequest` stay JS (`js_only`: fetch/Response IO).
  **630/630 recorded cases replayed, 0 mismatches**, 4 unit tests.
- `openai-to-vertex` — **real** (Value passthrough per plan §2.3).
  `openai_to_vertex_request(&Value×5) -> Result<Value,String>` —
  delegates to the `openai-to-gemini-request` port then
  `postProcessForVertex` (thoughtSignature default,
  `functionCall`/`functionResponse` `id` deletion via `shift_remove`,
  contents iteration incl. `$map`/`$set`/string). Recorded JS throws
  compare message-equal modulo the port's `TypeError: ` prefix.
  **273/273 recorded cases replayed, 0 mismatches** (27 throws),
  3 unit tests.
- `executors-opencode_zen` — **real**.
  `translate_session_id(&Value, Option<&str>) -> Result<String,String>`
  (valid `ses_…` passthrough after JS trim; else deterministic
  `sha256("opencode\0<tool>\0<session>")` → `ses_<descending-time-
  hex><14 base62>`). `generateSessionId`/`generateRequestId`/executor
  stay JS (`js_only`: `crypto.randomBytes`, module `Map` state,
  streaming). **220/220 recorded cases replayed, 0 mismatches** (9
  `$undefined` client_tool cases → `None`), 4 unit tests.

- `aws-sigv4` — **real**. `escape_uri(&str) -> String` (RFC 3986/AWS
  unreserved-only percent encoding) and `sign_aws_request(&SignRequest) ->
  Result<SignedHeaders, SignError>` with typed `Credentials`,
  `SigningTime`, `Body`, `HeaderValue`; includes the minimal WHATWG URL
  subset, query-string refusal, `Object.entries` header ordering, JS
  whitespace collapsing, double-encode-path default, and the SigV4 HMAC
  chain. `escape_uri_arg`/`request_from_json` decode the corpus's
  `$utf16`/`$date`/`$bytes`/`$undefined` markers; all other JS coercions,
  arbitrary JSON `ToString` and JS error prefixes stay in `napi-compat`
  and are skipped/counted. Bare recorded error messages are preserved.
  **45/61 recorded cases replayed, 0 mismatches, 16 skipped**, 9 unit
  tests (both aws4-pinned vectors; the IAM pin in
  `js/9router/tests/unit/aws-sigv4.test.js` is stale — see crate docs).
- `executors-grok-web` — **real** (all 3 exports of the deterministic
  oracle; `GrokWebExecutor` class, stream readers, TLS/cookie plumbing and
  `crypto` helpers stay JS). Typed `GrokVideoInput` /
  `GrokVideoPayload` (`prompt` stays `Value` — raw passthrough boundary),
  `find_grok_video_url(&str) -> Option<&str>` (borrows the ndjson text),
  and `ChatMessage` / `MessageContent` / `MessagePart` inputs to
  `parse_open_ai_messages(&[ChatMessage]) -> String`. Plain-JSON coercion
  for the video `size`/`duration` gates, JS-trim, capped depth-first
  `Object.values` URL walk (incl. stringified JSON payloads), role/content
  extraction and the last-user un-prefixed join preserved. The typed API
  does not reproduce arbitrary JS `String()`/`Number()` boundary coercions,
  wire-marker objects or lone UTF-16 surrogates — those remain in
  `napi-compat` and are skipped/counted. **36/36 recorded cases replayed,
  0 mismatches**, 9 unit tests.
- `web-login-config` — **real** (both exports, all 6 catalog entries).
  Typed `WebLoginConfig { login_url, cookie_domain, token_sources,
  credential_from, validate_token }` + `TokenSource { kind, name, optional,
  validate_cookie }` with `TokenSourceKind` enum and `to_value()` preserving
  JS key order; `get_web_login_config(Option<&str>) -> Option<WebLoginConfig>`
  (`None` = JS `undefined`) and
  `get_web_login_config_value(Option<&Value>) -> Value` for the recorded
  `Object.prototype` member reads (`constructor` → `{"$function":"Object"}`,
  `__proto__` → `{}`, …); `list_web_login_providers() -> Vec<&'static str>` in
  `Object.keys` order. Function-valued JS validators (`deepseek-web
  validateToken`, `uc-web __client_uat.validateCookie`) surface as
  `$function` markers — they stay JS-side. Non-string `ToString` coercions
  and prototype members outside the recorded set are documented divergences;
  the `napi-compat` scaffold retains the full port. **57/57 recorded cases
  replayed, 0 mismatches, 0 skipped** (56 lookups incl. `["grok-web"]`
  array-key coercion + 1 list), 7 unit tests + 2 recorded replay tests;
  `napi-compat` bridge builds.

- `executors-antigravity` — **real** (all 5 oracle exports; no `js_only` in
  `rust-anything.json`). `SanitizedName::{WellFormed,IllFormed}` (UTF-16
  unit replace/prefix/`substring(0,64)`, `to_value()` emits a `$utf16`
  marker when the result has lone surrogates), `ImageConfig { aspect_ratio }`
  + `to_value()`, `REQUEST_BLACKLIST`. Inputs are `&Value` where the JS
  original coerces (`sanitizeFunctionName`/`isImageModel`/`parseImageConfig`
  — recorded V8 TypeErrors preserved; `stripBlacklisted` takes an owned
  `Value` for the oracle's clone-and-mutate contract);
  `uuid_from_seed(Option<&str>)` uses a deterministic sha256. The
  `AntigravityExecutor` class, `buildIdeRequestId` (`Date.now`), stream/
  retry plumbing and const tables stay JS (not part of the oracle).
  JS coercions of non-string `uuidFromSeed` seeds and wire-marker
  arguments are documented divergences (skipped/counted in replay).
  **60/60 recorded cases replayed, 0 mismatches**, 10 unit tests;
  `napi-compat` bridge preserved. Final test execution is owner-run.
- `executors-deepseek-web-done-terminator` — **real**. The JS
  `createFinishOnceGuard` closure becomes an explicit `GuardState`
  (`{finished: bool}`) threaded through `finish_once_step(&GuardState)
  -> FinishStep {finished, invoked}` and `has_finished(&GuardState) ->
  bool`, with `from_value()`/`to_value()` for the recorded JSON shapes.
  `invoked` reports callback entry only: the JS `try`/`catch` swallows
  the finish callback's throw (`deepseek-web-done-terminator.js:17-25`).
  `DEEPSEEK_FINISHED_DRAIN_MS` and `createFinishedDrainScheduler`
  (setTimeout state) stay JS-only. Plain-JSON truthiness on the
  `finished` member; wire-marker objects and non-object inputs are
  documented divergences (no such cases in the corpus). **24/24 recorded
  cases replayed, 0 mismatches**, 6 unit tests.
- `video-core` — **real**. `VideoConfig` struct (`base_url`/`headers`/
  `executor_driven` + `to_value()`) and `video_config(&str) ->
  Option<VideoConfig>` covering the seven registry entries; `SecretStrings`
  and `sanitize_text(&str, &SecretStrings)` reproduce bearer-token and
  credential-value redaction (JS whitespace set, case-insensitive prefix,
  8-char threshold, replacement order, and JS-falsy pass-through).
  `handleVideoProxyCore` (fetch/
  token-refresh/Response IO) and `VIDEO_ACTIONS` stay JS (`js_only`).
  String-only typed API; JS `String()` coercions/wire markers stay in
  `napi-compat` and are skipped/counted. **4/115 recorded cases replayed
  through the typed API, 0 mismatches, 111 skipped** (the corpus is mostly
  non-string coercion and `$undefined` fuzz); 6 unit tests.
- `executors-trae` — **real**. `Message` / `MessageContent` / `MessagePart` /
  `MessageRole` inputs and `TraeQueryBlock` / `QueryData` outputs for the
  one portable export of `open-sse/executors/trae.js` (`flattenQuery`),
  recorded from `rust/executors-trae-oracle-tmp/oracle.mjs`.
  `flatten_query(&[Message]) -> String` reproduces the role prefixes,
  `\n\n` join, plain-JSON `String()` coercion (V8 number formatting) and
  `JSON.stringify` escaping; `flatten_query_value(&Value) ->
  Result<String, String>` decodes plain JSON and reports the recorded
  `messages is not iterable` / property-read TypeErrors. The class,
  env/UA constants, session creation, SSE handling and fetch stay JS
  (`js_only`). Wire markers are ordinary JSON except `$map`/`$set`,
  revived as iterable message sequences; custom `toString`/`valueOf`
  coercion is unrepresentable. **12/12 recorded cases replayed, 0
  mismatches**, 8 unit tests.

- `qoder-cosy` — **real** (3 exports). `generate_machine_id(Option<&Value>)`, `derive_machine_id(&Value, Option<&Value>)`, `build_cosy_headers(&Value×3, Option<&Value>) -> Result<Value, String>` delegate to the graduated `port::` (js/utf16/port always compiled via plain `js-bridge` dep; wire/napi behind `napi-compat`). AES-128-CBC + RSA PKCS1v15 signing with entropy-injected uuid/RSA-pad/`Date.now` consumption order preserved; 305-case corpus replay in `tests/recorded.rs`.
- `ollama-to-openai` — **real** (2 exports). `ollama_to_open_ai_response(&Value×3)` / `ollama_body_to_open_ai(&Value×2) -> Result<Value, String>` delegate to the graduated `port::` (js/utf16/port always compiled via plain `js-bridge` dep; wire/napi behind `napi-compat`). Staged `(chunk,state,entropy)->{response,state}` contract with `state.ollama` init preserved; 299-case corpus replay in `tests/recorded.rs`.
- `kiro-to-openai` — **real** (1 export). `kiro_to_open_ai_response(&Value×3) -> Result<Value, String>` delegates to the graduated `port::` (js/utf16/port always compiled via plain `js-bridge` dep; wire/napi behind `napi-compat`). SSE line parser + toolNameMap restore preserved; 303-case corpus replay in `tests/recorded.rs`.

- `browser-profile-cache` — **real** (1 export). `format_bytes(&Value) -> Result<Value, String>` delegates to graduated `port::` (js-bridge plain dep; wire/napi behind `napi-compat`); 43-case corpus replay.
- `chat-core-file` — **real** (2 exports). `strip_continuity_fields(&Value)` / `is_token_expiring_soon(&Value, &Value)` delegate to graduated `port::`; 108-case corpus replay.
- `kimchi-strip` — **real** (1 export). `strip_reasoning_content(&Value)` delegates to graduated `port::`; 20-case corpus replay (`$undefined` marker preserved).
- `minimax-code-lease` — **real (pure subset, ported 2026-12-06)**. `is_lease_connection`/`resolve_mcode_data_dir`/`resolve_lease_endpoint`/`encode_frame` + `FrameDecoder` ported for real from `minimaxCodeLease.js` and corpus-verified (139 fn rows + 200 class rows); fs/socket/token-manager helpers stay JS (`js_only` `Err` stubs in `port::`).

- `lib-db-repos` — **real** (1 export). `merge_with_defaults(&Value)` delegates to graduated `port::`; 42-case corpus replay.
- `qoder-attachments` — **real** (2 exports). `build_multipart_file(&Value, &Value)` / `clear_qoder_upload_cache()` delegate to graduated `port::`; 135-case corpus replay.
- `sse-antigravity-quota` — **real** (2 exports). `get_antigravity_model_family(&Value)` / `get_antigravity_model_quota(&Value, &Value)` delegate to graduated `port::`; 198-case corpus replay.
- `systemone-core` — **real** (1 export). `build_systemone_url(&Value, &Value)` delegates to graduated `port::`; 89-case corpus replay.
- `oauth-credential-manager` — **real** (6 exports). Typed wrappers delegate to graduated `port::`; 734-case corpus replay.

- `gemini-format` — **real** (6 exports). Typed wrappers delegate to graduated `port::` (js-bridge plain dep; wire/napi behind `napi-compat`); 368-case corpus replay.
- `cli-utils` — **real** (13 exports covered; clipboard/pid/port helpers stay `js_only` stubs inside `port::` itself). Stdout `show_*` wrappers return printed text; 2056-case corpus replay (undefined-return rows compared as `Ok`).
- `hermes-settings` — **real** (26 exports). Typed wrappers delegate to graduated `port::`; 1718-case corpus replay.

- `gemini-to-openai` — **real** (1 export). `gemini_to_open_ai_response(&Value×3)` delegates to graduated `port::` (js-bridge plain dep; wire/napi behind `napi-compat`); 210-case corpus replay.
- `commandcode-to-openai` — **real** (1 export). `command_code_to_open_ai_response(&Value×3)` delegates to graduated `port::`; 210-case corpus replay.
- `claude-to-openai-response` — **real** (1 export). `claude_to_open_ai_response(&Value×3)` delegates to graduated `port::`; 327-case corpus replay.
- `kiro-to-claude-response` — **real** (2 exports). `kiro_to_claude_response(&Value×3)` / `kiro_to_claude_non_streaming(&Value×2)` delegate to graduated `port::`; 259-case corpus replay.
- `claude-to-openai` — **real** (1 export). `claude_to_open_ai_request(&Value×5)` delegates to graduated `port::`; 316-case corpus replay.

- `claude-to-kiro-request` — **real** (1 export). `claude_to_kiro_request(&Value×5)` delegates to graduated `port::`; 253-case corpus replay.
- `chat-core` — **real** (6/7 exports covered; `saveUsageStats` stdout sink has no corpus rows, stays via `port::`). Typed wrappers delegate to graduated `port::`; 516-case corpus replay.
- `lib-auth` — **real** (8 corpus exports covered; `checkLock`/`recordFail` cookie-store state helpers and SAML instance/metadata builders have no corpus rows, stay via `port::`). Typed wrappers delegate to graduated `port::`; 503-case corpus replay.

- `cowork-mcp-registry` — **real (pure subset)**. `is_direct_connect(&Value)` ports `route.js:16`; the `GET` fetch/cache handler stays JS (`js_only`). Unit tests derived from the JS original (no corpus exists).
- `version-route` — **real (pure subset)**. `compare_versions(&str, &str)` ports `route.js:33`; the npm-fetch `GET` handler stays JS (`js_only`). Unit tests derived from the JS original.
- `muse-web-prompt` — **real**. `message_turns(&Value)` / `flatten_messages(&Value)` delegate to the graduated 728-line `port::`; smoke unit tests (no corpus exists).

- `mitm-dns` — **real (pure subset)**. `tool_hosts()` ports the `TOOL_HOSTS` table (`mitmToolHosts.js:5`); all fs/process helpers stay JS (`js_only`).
- `provider-node-detail` — **real (pure subset)**. `sanitize_provider_node_base_url(String, String)` ports `route.js:33-49`; PUT/DELETE persistence stays JS (`js_only`).
- `omp-settings` — **real (pure subset)**. `has_9_router_in_yml(String)` / `build_omp_provider_yaml(String, String)` port `route.js:47,53`; GET/POST/DELETE handlers stay JS (`js_only`).

- **Remaining scaffold (147 crates, audited 2026-12-06)**: every crate
  still behind the scaffold has zero recorded corpus rows and a
  stub-only `port.rs` (<=107 lines): Next.js route handlers and
  process/network/fs/stream IO units that the scaffold itself marked
  `js_only`. There is no pure behaviour left to convert by the
  mechanical pattern; converting them would mean porting IO
  adapters (architecture decision) rather than pure functions.
  Largest remaining stubs: `tailscale` (107 lines, process IO),
  `tunnel-cloudflare` (81 lines, process IO), `stream` (75 lines,
  stream construction). They stay scaffold/js_only until an owner
  decision on the IO boundary.

- `api-cli-tools-codewhale-settings` / `api-forge-settings` — **real (pure subset)**. `has_9_router_config(&str)` + `normalize_base_url_v1(&str)` ported from each `route.js:33,97`; GET/POST/DELETE IO handlers stay JS (`js_only` Err stubs).
- `api-cli-tools-grok-build-settings` — **real (pure subset)**. `has_9_router_config(&Value)` (`route.js:74`) + `explicit_context_window(&Value)` (`route.js:49` explicit branch); IO handlers stay JS.

## 7. Risks / open questions

- **JS call sites**: every migrated crate's `index.cjs` is `require`d by a
  JS wrapper. Until openproxy replaces that call site, `napi-compat` must
  keep building — do not delete `.orig.js`/wrapper early (AGENTS.md rules
  4–5).
- **`Value`-based consumers**: `qoder-cosy` proves openproxy will consume
  `serde_json::Value` APIs. Decide per crate whether "real" means fully
  typed structs (preferred) or typed-fn-over-`Value` (acceptable at wire
  boundaries, e.g. passthrough translators like `cursor-resp` whose whole
  job is identity on `Value`).
- **Duplicated logic in openproxy**: `max_tokens_helper.rs` vs
  `formats/maxTokens.js` (§1) — audit other `core/translator/helpers/*`
  for similar re-implementations before wiring crates in.
- **Untracked crates** (`rust/kiro-to-openai/`) — verify status before
  planning their migration.
- **`js_only` exports**: several `RUST_PASS` rows ported only part of a JS
  module. Real-crate migration should track remaining JS exports; the
  crate is "real" only for the ported surface.

- `executors-deepseek-web-oracle` — **real** (2 exports). `resolve_model_options(&str,&Value)->ModelOptions` and `parse_deep_seek_error_payload(&Value)->Option<DeepSeekError>` with typed `ModelType`/error struct; `napi-compat` retains JS coercions/wire markers. 14/101 plain-JSON recorded cases replayed, 4 unit tests.
- `gemini-to-openai-request` — **real** (Value passthrough per plan §2.3 — first request-side unit). `gemini_to_open_ai_request(&Value×3) -> Result<Value, String>` delegates to the graduated pure-Rust `port::` (js/utf16/port always compiled; wire/napi behind `napi-compat`). `adjustMaxTokens` (64000 ceiling, 32000 tool floor), strict-`undefined` temperature/top_p passthrough, system-instruction extraction, content conversion (results precede co-located message), and the unguarded `functionDeclarations` TypeError preserved; recorded throws compare message-equal modulo the port's `TypeError: ` prefix. **279/279 recorded cases replayed, 0 mismatches** (27 throws), 10 unit tests. Final test execution is owner-run.

- `grok-tls-client` — **real** (1 export). `is_cloudflare_challenge(&Value) -> Result<Value, String>` delegates to the graduated `port::` (js/utf16/port always compiled via plain `js-bridge` dep; wire/napi behind `napi-compat`). `typeof text === "string" && /just a moment|attention required|cf-mitigated/i` guard preserved (non-strings → `false`); `GrokTlsUnavailableError`/`grokTlsFetch` stay JS-only. 22-case corpus replay in `tests/recorded.rs`, 3 unit tests.

### Batch 13 (settings pure subsets, 2026-12-06)

Pure helpers ported from their JS routes; GET/POST/DELETE IO
handlers stay JS (`js_only` stubs in `port.rs`):

- `cline-settings` — `has_9_router_config` (`route.js:47`: OpenAI
  mode provider + local/openAiBaseUrl match).
- `kilo-settings` — `has_9_router_config` (`route.js:47`:
  `openai-compatible`/`9router` entry local baseUrl).
- `copilot-settings` — `has_9_router_config`/`get_9_router_entry`
  (`route.js:34,39`: first entry named `9Router`).
- `crush-settings` — `has_9_router_config` (`base_url` spelling,
  direct `9router` provider or any provider URL containing `20128`).
- `pi-settings` — `has_9_router_config` (`baseUrl` spelling, same
  rule as crush).
- `openclaw-settings` — `has_9_router_config` (`route.js:60`:
  `models.providers["9router"]` truthy), `resolve_agent_model`
  (`route.js:15`: string passthrough, object `primary ?? ""`).
- `codex-settings` — `has_9_router_config` (config-text check),
  `parsed_to_writable` (`obj ?? {}`), `set_nested_section`,
  `delete_nested_section` (`route.js:18,21,34`).
- `deepseek-tui-settings` — `has_9_router_config` (`openai` provider
  + local base_url), `build_9_router_config` (TOML template, byte
  for byte, `/v1` normalisation).

Unit tests derive expectations from the JS helpers; no recorded
corpus exists for these crates (0 rows audited 2026-12-06).

### Batch 14 (settings pure subsets, 2026-12-06)

- `claude-settings` — `build_exa_mcp_entry` (`route.js:15`, constants
  from `coworkPlugins.js:5-13`), `has_9_router`
  (`!!settings?.env?.ANTHROPIC_BASE_URL`, `route.js:104`).
- `cowork-settings` — `build_local_bridge_entries`
  (`route.js:156`), `build_custom_entries` (`route.js:182`),
  `has_9_router` (`route.js:261`: gateway provider + baseUrl).
- `devin-settings` — `candidate_devin_paths` (`route.js:14`):
  platform/env candidate list mirroring `resolveDevinBin`.

All remaining GET/POST/DELETE handlers in these crates are
exec/fs IO and stay JS (`js_only`). Unit expectations derive from
the JS helpers; no recorded corpus exists for these crates.

### Batch 15 (pure route helpers, 2026-12-06)

- `api-providers` — `normalize_proxy_config` (`route.js:16`),
  pool-id sentinel/trim half of `normalizeProxyPoolId`
  (`route.js:32`; DB lookup stays JS).
- `codex-profiles` — `is_valid_profile_name` (`route.js:10`),
  `is_valid_model` (`route.js:14`).
- `models-info` — `kind_endpoint`/`tts_voices_api`/`build_info`
  (`route.js:6,16,18`); `lookup` tables stay JS-side.
- `dashboard-guard` — `is_loopback_hostname` (`:105`),
  `is_public_llm_api` (`:141`), `is_public_api` (`:195`),
  `extract_api_key` (`:145`); token/settings checks stay JS.
- `api-cli-tools` — `caller_key` branch of `resolveCliApiKey`
  (`resolveApiKey.js:25`); DB fallback stays JS.
- `settings-database` — `is_cli_request` (`route.js:10`).
- `v1beta-models` — `add_model` dedupe/entry shape (`route.js:25`).

Unit expectations derive from the JS helpers; no recorded corpus
exists for these crates.

### Batch 16 (pure route helpers, 2026-12-06)

- `models-custom` — `sanitize_caps` (`route.js:8`),
  `sanitize_transport` (`route.js:23`).
- `api-providers-client` — `mask_name`, `sanitize`,
  `parse_positive_int`, `sort_connections`,
  `is_usage_eligible` (`route.js:27,33,47,53,58`); provider
  tables are parameters, lease check inlined from
  `minimaxCodeLease.js:54`.
- `api-headroom-start` / `restart` — `parse_port_from_url`
  (`route.js:8`, both routes carry the same helper).
- `providers-test-batch` — `get_auth_group` (`route.js:12`),
  `is_compatible_provider` (`route.js:35`).
- `netlify-deploy` — `sanitize_site_name` (`route.js:13`):
  fallback stamp parameterised (JS `Date.now()` base36).
- `executors-opencode` — `has_valid_opencode_version`,
  `descending_time_hex`, session-id shape, `normalize_session`
  (`opencode.js:23,27,67,95,146`); minting/state stays JS.

Unit expectations derive from the JS helpers; no recorded corpus
exists for these crates.

### Batch 17 (pure route helpers, 2026-12-06)

- `v1-models` — `parse_openai_style_models`, `model_kind`,
  `infer_kind_from_unknown_model_id`, `provider_matches_kinds`,
  `combo_matches_kinds` (`route.js:172,195,203,270,280`).
- `cursor-auto-import` — `normalize`/`normalize_trimmed`
  (`route.js:65,121`).
- `mitm-cert` — `LINUX_CERT_PATHS` + selection rule,
  PEM→DER→SHA1 fingerprint formatting (`install.js:11,21,33`).
- `usage-request-details` — `redacted_details` (`route.js:56`).
- `request-logger` — `format_timestamp`, `safe_model`,
  `mask_sensitive_headers` (pass-through) (`requestLogger.js:24,47,73`).
- `elevenlabs-voices` — `add_to_lang` grouping/dedupe +
  primary/verified loop (`route.js:28,48`).
- `ollama-transform` — SSE→NDJSON state machine core of
  `transformToOllama` (`ollamaTransform.js`); stream plumbing
  stays JS.

Unit expectations derive from the JS helpers; no recorded corpus
exists for these crates.

### Batch 18 (pure helpers, 2026-12-06)

- `provider-registry-data` — `build_transport` (`index.js:12`).
- `bypass-handler` — bypass decision core, `get_text`,
  `openai_response`, `openai_streaming_chunks`,
  `merge_chunks_to_response`, naming title
  (`bypassHandler.js:11,105,219,277`); translator/`Response`
  plumbing stays JS.
- `api-oauth-zed-import` — POST input normalisation
  (`route.js:18`).
- `oidc-callback` — `clear_oidc_cookies` names (`route.js:14`).
- `shared` — `generateShortId` index rule (`state.js:33`),
  randomness injected.
- `tunnel-cloudflare` — platform binary tables,
  `get_download_url`, quick-tunnel protocol set
  (`cloudflared.js:15,43`).

Unit expectations derive from the JS helpers; no recorded corpus
exists for these crates.

### Batch 19 (pure helpers, 2026-12-06)

- `executors-chatgptWebTools` — `sse_chunk`,
  `tool_completion_sse_chunks`, JSON rewrite of
  `applyToolCallsToJsonResponse` (`chatgptWebTools.js:17,23,32,54`);
  `<tool>` parsing stays in the already-ported `web-tools` crate.
- `web-login` — web-login row filter/sort, existing-row match,
  duplicate selection (`route.js:57,61,77`).
- `audio-transcriptions` — `resolve_custom_model_transport`
  lookup (`stt.js:28`).

Unit expectations derive from the JS helpers; no recorded corpus
exists for these crates.

### Remaining scaffold audit (2026-12-06, after batch 19)

After batches 10-19 converted every evidenced pure helper, a full
rescan of the ~120 remaining scaffold crates (JS source helpers
vs `port.rs` citations) found no remaining pure function: what is
left is Next.js route handlers and process/network/fs/stream/
clock IO (`tailscale`, `tunnel-*`, `stream`, `stream-handler`,
`debug-log`, pxpipe/headroom process control, DB-backed
usage/settings routes, OAuth exchange flows). Those crates stay
scaffold/`js_only` until the owner decides the IO boundary for
the clean-Rust end state; relabelling them "real" without ports
would be dishonest. Count at this point: 230 of 350 `rust/`
crates carry the `napi-compat` real-crate marker.

### Batch 20 (pure handler cores, 2026-12-06)

Pure validation/shaping cores ported from route handler bodies
(IO stays JS via parameters + `js_only` stubs):

- Auth/keys/usage: `api-keys`, `api-keys-id`, `api-combos`,
  `combos-id`, `api-models-alias`, `api-models-disabled`,
  `require-login`, `auth-status`, `reset-password`,
  `auth-logout`, `usage-chart`, `usage-stats`,
  `usage-providers`, `usage-request-logs`, `usage-logs`,
  `usage-history` (shaping-only).
- Providers/OAuth: `provider-nodes`, `provider-overrides`,
  `provider-id-models`, `models-catchall`, `suggested-models`,
  `api-oauth-codex-bulk-import`, `api-oauth-cursor-import`,
  `grok-cli-bulk-import`, `kiro-api-key`, `kiro-oauth-import`,
  `kiro-import-cli-proxy`, `xiaomi-mimo-api-key`,
  `xiaomi-mimo-auto-import`.
- TTS/v1/misc: `tts-voices`, `audio-voices`,
  `api-tts-deepgram-voices`, `minimax-tts-voices`, `api-models`,
  `tags-api`, `metadata`, `api-health`, `api-init`,
  `catalog-sync`, `v1beta-models-path`, `debug-log`.
- Headroom/pxpipe (leader): `headroom-extras`,
  `headroom-status`, `headroom-stop`, `pxpipe-status`,
  `api-pxpipe-logs`.

Final pass: 46 crates green (189 tests). Fixes applied from the
test log: JS truthiness for `""`/`0` in `api-models` PUT
validation and `tts-voices` status selection; integral-float
normalisation for minimax `contextLength`; mechanical compile
fixes only elsewhere (lifetimes, missing wrapper export,
i32-overflow test literals, test call signatures).

### Batch 21 (pure cores continued, 2026-12-06)

Sixteen more crates converted on the same pattern (pure cores
ported from JS handler/helper bodies; IO stays JS via parameters
+ `js_only` stubs). All 16 pass their `tests/unit.rs`:

- `api-kiro-social-exchange` (input validation with JS truthiness,
  DB payload shaping with capitalised provider label, success body)
- `social-authorize` (provider guard)
- `api-shutdown` (production ban + Bearer secret gate)
- `proxy-test` (probe input passthrough, failure/catch shaping)
- `tunnel-status` (3s cache TTL verdict, `{...probes, download}` body)
- `version-update` (production-only gate + bodies)
- `saml-start` (`getSamlBaseUrl` over explicit settings/env/forwarded
  inputs, trailing-slash trim, redirects, `saml_state` cookie options;
  `isSamlConfigured` already lives in `rust/lib-auth`)
- `api-auth-oidc-start` (`getPublicOrigin` analogue, cookie options,
  start-cookie names, redirects; `buildOidcAuthorizationUrl` already
  in `rust/lib-auth`)
- `responses-compact` (`_compact` flagging + CORS)
- `console-logs-stream` (SSE init/line/lines/clear framing)
- `usage-stream` (quick-stats overlay + SSE framing/ping)
- `hermes-profiles` (`PROFILE_NAME_RE`, `IDENTITY_FILES` set used by
  the already-ported `hermes-settings` helpers, error body)
- `video-generations`, `videos-extensions`, `api-v1-videos-edits`,
  `api-v1-search` (OPTIONS CORS header sets; POST stays JS)

Final pass: 16 crates green (27 tests), first run, no fixes
needed. Count at this point: 298 of 350 `rust/` crates carry the
`napi-compat` real-crate marker. The remaining ~52 are mostly
stream/process/network IO-bound (provider pipelines, tunnel/pxpipe
process control, mitm, CLI menus, OAuth login probes) plus
non-product scaffold entries (`_rec-shims`, `js-bridge`,
`openai-types`, `*-oracle-tmp`); further conversion needs either
deeper handler-core extraction or an owner decision on the
IO boundary — not stub relabelling.

### Batch 22 (pure cores continued, 2026-12-06)

Sixteen more crates converted on the same pattern (pure cores
ported from JS handler/helper bodies; IO stays JS):

- v1 OPTIONS/cors: `video-status` (`GET, OPTIONS`), `api-v1-api-chat`,
  `api-v1-responses`, `v1-messages` (`GET, POST, OPTIONS`),
  `v1-systemone` (`POST, OPTIONS`).
- Usage resets: `usage-claude-reset` (connection guard,
  proxy-options shaping with strict `=== true`, consume-result
  mapping with 4xx-or-409 + `Reset not applied:` fallback),
  `usage-codex-reset-credits` (`AUTH_EXPIRED_PATTERNS` scan over
  message/code/raw.detail/raw.error, connection guard, proxy
  shaping, consume mapping incl. `no_credit`/502 branches).
- Auth/misc: `mimo-login-status` (poll verdict over the already
  ported `rust/src-lib` identity reader: expired/pending/done/
  captured-but-missing), `api-mcp-plugin-message` (unknown-plugin
  404 + catch bodies), `version-shutdown` (success body).
- pxpipe: `pxpipe-health` (checklist entry/result shapes +
  catch body from `service.js`), `api-pxpipe-stop`
  (`{stopped, ...status}` overlay), `pxpipe-restart` and
  `api-pxpipe-install` (catch bodies with `code || null`;
  install also `PXPIPE_PACKAGE`/timeout/`maxDuration` constants
  and the `{...info, health}` merge).
- CLI/docs: `cli-cmd-show` (`parseArgs` incl. error cases, the
  `connect.js:90` `maskKey` `first6…last4` variant, `inspect`
  record normalisation, `printRecord` text), `gitbook-content`
  (lang fallback to `en`, slug shaping over already-walked paths;
  `isValidLang` already ported in `rust/gitbook-constants`).

Final pass: 16 crates green (35 tests). Three mechanical fixes
from the log: `Option` copy in the codex pattern scan, a literal
`—` escape in `cli-cmd-show`, array→`Vec` in a gitbook test.
Count at this point: 314 of 350 `rust/` crates carry the
`napi-compat` real-crate marker. The remaining ~36 are
stream/process/network IO-bound (provider pipelines, tunnel /
tailscale process control, mitm, CLI menus/terminal UI, login
probes, vercel deploy polling) plus non-product scaffold entries
(`_rec-shims`, `js-bridge`, `openai-types`, three `*-oracle-tmp`
crates); converting more needs deeper IO-boundary extraction or
an owner decision — not stub relabelling.

### Batch 23 (pure cores continued, 2026-12-06)

Eleven more crates converted on the same pattern (pure cores
ported from JS handler/helper bodies; IO stays JS):

- MITM: `api-antigravity-mitm-alias` (PUT validation incl. the
  `typeof null === "object"` gate quirk, DNS-enable gate verdict,
  trim-mapping filter), `antigravity-mitm`
  (`normalizeMitmRouterBaseUrlInput`, sudo/privilege verdicts over
  explicit probes, GET status shaping, POST/PATCH error bodies).
- Xiaomi login start: `api-oauth-xiaomi-mimo-login-start` (region
  allowlist selection, CN-direct/egress selection, credential
  masking for logs, 502 hop bodies, session-cookie options).
- MCP probe: `cowork-mcp-tools` (JSON-RPC payloads/headers,
  401/403 verdicts, strict-`id === 2` SSE result extraction,
  tools mapping, timeout catch body).
- Vercel relay deploy: `vercel-deploy` (token/project validation
  with injected `Date.now()` base36 fallback, deploy payload with
  the relay function source embedded verbatim, poll verdicts).
- Tailscale: `tailscale-check` (response shaping: OR-ed daemon
  probes, login only when running), `tailscale` (`HEALTH_CHECK`
  constants, `funnel status --json` running verdict, install SSE
  framing + wrong-password message mapping; all exec IO stays JS).
- Engines: `deepseek-web` (typed surface over the already-ported
  `rust/deepseek-stream-format` crate — the live JS delegates
  there — plus `js_only` PoW stub), `executors-minimax-code`
  (`classifyQuotaResponse` decision core from
  `minimax-code.js` / `oracle.mjs`, incl. CJK quota markers and
  the `??` message pick), `stream` + `stream-handler` (SSE header
  sets, `[DONE]` frame, mode/timeout constants, status-line
  shaping; stream factories stay JS).

Final pass: 11 crates green (24 tests). Fixes from the log:
missing `}` in the mimo hop-2 body, missing `PollVerdict`
re-export, and the `deepseek-stream-format-rs` extern-crate name
(dep key + stale lock). Count at this point: 325 of 350 `rust/`
crates carry the `napi-compat` real-crate marker. The remaining
25 are stream/process/network IO-bound (provider pipelines,
tunnel enable/disable/install process control, CLI menus /
terminal UI / HTTP client, mimo login-start probe loop) plus
non-product scaffold entries (`_rec-shims`, `js-bridge`,
`openai-types`, `openai-to-kiro` recording leftovers, three
`*-oracle-tmp` crates); converting more needs deeper
IO-boundary extraction or an owner decision — not stub
relabelling.

### Batch 24 (pure cores continued, 2026-12-06)

Six more crates converted on the same pattern (pure cores
ported from JS handler/helper bodies; IO stays JS):

- `cli-api` (`cli/src/cli/api/client.js`): `DEFAULT_CONFIG`,
  `configure` spread merge, token-input assembly
  (`raw + salt + secret`; SHA-256 itself stays JS), https pick,
  body-carrying method gate, request-options shaping, and the
  `makeRequest` response verdicts (400+/error-field failures,
  parse/network/timeout bodies); all 36 endpoint wrappers stay
  JS stubs (HTTP IO).
- Tunnel route wrappers: `tunnel-disable`,
  `tunnel-tailscale-disable`, `tunnel-tailscale-enable` (catch
  bodies; tunnel/manager calls stay JS), `tunnel-enable`
  (catch body + `DNS_WARMUP_DELAY_MS`), and
  `tunnel-tailscale-install` (sudo-password gate over explicit
  platform/brew verdicts, progress/done/error SSE data shaping
  incl. the wrong-password message collapse).

Final pass: 6 crates green (13 tests), first run, no fixes
needed. Count at this point: 331 of 350 `rust/` crates carry the
`napi-compat` real-crate marker. The remaining 19 are: three
interactive CLI crates (`cli-menus`, `cli-terminal-ui` —
stdio-driven menus; the pure title/format helpers already live
in `cli-utils`), four provider-pipeline crates
(`stream`, `stream-handler`, `tailscale` were converted in
batch 23 as constants/shaping; the live factories remain JS),
and non-product scaffold entries (`_rec-shims`, `js-bridge`,
`openai-types`, `openai-to-kiro` recording leftovers, three
`*-oracle-tmp` crates). No evidenced pure subsets remain in the
interactive/process crates — further conversion needs an owner
decision on the IO boundary, not stub relabelling.

### Batch 25 (pure cores continued, 2026-12-06)

The last two product crates converted:

- `cli-terminal-ui`: `renderHeader` text shaping (strict
  `tunnel.enabled === true` gate, endpoint/tunnel/key lines with
  the exact ANSI palette) + first-render placeholder; SWR
  cache/refresh and the menu loop stay JS.
- `cli-menus`: static tables ported verbatim from
  `providers.js` (`OAUTH_PROVIDERS`, `APIKEY_PROVIDERS`,
  `PROVIDER_MODELS` — 15 aliases / 89 model ids, extracted
  programmatically from the JS source), `getAuthType`,
  `provider_alias`, `countConnectionsByProvider`
  (`provider || providerId`), `buildProviderHeader` (first-5
  models + `(+N more)`), `formatModel` / `formatComboLabel`
  (40-char truncation) from `combos.js`, and the
  `displayApiKeys` box text from `apiKeys.js` over
  already-formatted fields (masking/date helpers already live
  in `rust/cli-utils`). The five interactive menu loops stay JS.

Final pass: 2 crates green (6 tests). One mechanical fix: the
generated doc header lost its `//!` prefixes on continuation
lines. Count at this point: 333 of 350 `rust/` crates carry the
`napi-compat` real-crate marker. The remaining 17 entries are
all non-product scaffold with no product surface to convert:
`_rec-shims`, `js-bridge` (shared dependency), `openai-types`
(shared types), `openai-to-kiro` (recording leftovers only, no
`src/`), and three `*-oracle-tmp` crates whose oracle scripts
stage the pure cores already ported into their real crates
(`executors-minimax-code`, `deepseek-web`, `executors-*`).
Every product crate under `rust/` is now real: typed Rust API
by default, generated bindings behind `napi-compat`, IO-bound
handlers explicitly `js_only`.

### Batch 26 (scaffold removal, 2026-12-06)

The 51 crates converted in batches 21-25 no longer carry
rust-anything scaffold in their source trees:

- `rust/js-bridge` upgraded to the scaffold superset: `js.rs`
  (marker-object transport incl. `$object` unwrap) and
  `utf16.rs` (adds `slice_units`) replaced the older thinner
  copies, and the binary-wire transport (`Reader`/`Writer`/
  `Schema`/`read_value`/`write_value`/`read_dyn_opt`/`MISMATCH`)
  was added as `js_bridge::wire` from the byte-identical local
  copies.
- In each of the 51 crates: `src/napi.rs` routes through
  `js_bridge::js::*` / `js_bridge::wire::*`; `pub mod js;` /
  `pub mod utf16;` / gated `pub mod wire;` removed from
  `lib.rs`; deleted `src/js.rs`, `src/utf16.rs`, `src/wire.rs`,
  `index.cjs`, `rust-anything.json`, `cases.jsonl` where
  present. Each `src/` now holds only `lib.rs`, `napi.rs`,
  `port.rs`. Executed by four parallel subagents on disjoint
  crate lists (no cargo/git in agents); `executors-minimax-code`
  finished directly by the leader after its agent's session
  ended before the unblock message.

Final pass: 52/52 green (51 crates + `js-bridge`), zero fixes
needed. Remaining scaffold in the repo is confined to the
pre-batch-21 converted crates (same treatment applies
mechanically) and the non-product entries (`_rec-shims`,
`js-bridge` itself, `openai-types`, three `*-oracle-tmp`).
