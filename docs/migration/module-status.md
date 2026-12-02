# Module Status Tracker

One row per migration PR. Update in the same PR that migrates a module.

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/lib/db/migrations/` (`latestVersion`) | behavioral-spec/05-data-behavior | local | yes | diff 1/1, gate pass; crate converted to real API (`latest_version() -> u32`, `MIGRATIONS` metadata) with `napi-compat` bridge | RUST_PASS |
| `src/lib/modelCatalog/` (`build`) | behavioral-spec/04-core-engine (model-resolution area) | local | yes | diff 88/88, gate pass | RUST_PASS |
| `src/sse/utils/` (`fmtThink`, `maskKey`) | behavioral-spec/04-core-engine | local | yes | diff 24/24, gate pass; crate converted to real API (`ThinkMode` enum + `fmt_think`/`mask_key`, UTF-16-unit masking) with `napi-compat` bridge; 18/24 recorded cases replayed | RUST_PASS |
| `open-sse/providers/models/` (all 13 exports) | behavioral-spec/04-core-engine | local | yes | diff 156/156, gate pass | RUST_PASS |
| `src/lib/oauth/providerHelpers.js` (5 of 6 exports) | behavioral-spec — oauth area | local | yes | diff 136/136, gate pass | RUST_PASS |
| `open-sse/shared/qoder/encoding.js` (`qoderEncodeBody`) | behavioral-spec — qoder area | local | yes | diff 200/200, gate pass; crate converted to real API (`qoder_encode_body(&[u8]) -> String`, `QODER_CUSTOM_ALPHABET`, `Buffer.from` coercion documented as divergence) with `napi-compat` bridge; 194/200 recorded cases replayed (6 JS TypeError cases skipped) | RUST_PASS |
| `src/lib/oauth/kiroExternalIdp.js` (4 of 5 exports) | behavioral-spec — oauth area | local | yes | diff 48/48 + manual parity, gate pass | RUST_PASS |
| `open-sse/shared/qoder/contextTier.js` (4 of 5 exports) | behavioral-spec — qoder area | local | yes | diff 239/239, gate pass | RUST_PASS |
| `open-sse/shared/qoder/sse.js` (`canonicalizeQoderUsage`) | behavioral-spec — qoder area | local | yes | diff 12/12 + 37-case manual parity, gate pass | RUST_PASS |
| `open-sse/shared/qoder/constants.js` (13 function exports) | behavioral-spec — qoder area | local | yes | diff 248/248 + 44-case manual parity, gate pass | RUST_PASS |
| `open-sse/shared/qoder/queue.js` (4 of 6 exports) | behavioral-spec — qoder area | local | yes | diff 135/135 + 24-case manual parity, gate pass | RUST_PASS |
| `src/lib/db/helpers/` (`parseJson`, `stringifyJson`, `stripNullBytes`) | behavioral-spec/05-data-behavior | local | yes | diff 127/127 + 60-case manual parity, gate pass; crate converted to real API (`parse_json`/`stringify_json`/`strip_null_bytes` over `serde_json::Value`, V8-exact numbers via js-bridge, `$undefined` fallback → `Option::None`, marker/overflow divergences documented) with `napi-compat` bridge; 127/127 recorded cases replayed | RUST_PASS |
| `open-sse/translator/concerns/` (35 exports ported, 3 js_only) | behavioral-spec/04-core-engine (request/response-translation, tool-calling, streaming-sse) | local | yes | diff 6867/6867 + adapter parity (17k+ combos), translator suite regression-clean; gate DoD items pass individually, gate wrapper hung in coverage phase — documented below | RUST_PASS |
| `open-sse/lib/deepseek-pow{,-hash}.js` (`findDeepSeekPowNonce`, `solveDeepSeekPow`; async worker stays js_only) | behavioral-spec/04-core-engine/deepseek-pow | local | yes | diff 431/431 + 60-case manual parity (real nonce vectors), cli-build-artifacts test pass | RUST_PASS |
| `open-sse/rtk/filters/` (all 12 filter fns; regex consts + filterName stay JS) | behavioral-spec/04-core-engine/rtk-filters | local | yes | diff 414/414 + 34-case manual parity, rtk suites 104 pass / 0 fail | RUST_PASS |
| `open-sse/rtk/systemInject.js` (`injectSystemPrompt`; prompt constants + RTK orchestration stay JS) | behavioral-spec/04-core-engine/rtk-system-inject | local | yes | diff 48/48 + 10152-case manual mutation parity (incl. frozen fail-open), consumer tests 66/66 | RUST_PASS |
| `open-sse/rtk/autodetect.js` (`autoDetectFilter`; filters + constants stay JS) | behavioral-spec/04-core-engine/rtk-autodetect | local | yes | diff 461/461 ($function oracle) + 60 targeted + 4000 fuzz parity, rtk suites 57 pass / 0 fail | RUST_PASS |
| `open-sse/services/provider.js` (all 7 exports; PROVIDERS embedded as providers.json snapshot) | behavioral-spec/04-core-engine/provider-utils | local | yes | diff 950/950 + 896 manual + 35000 fuzz parity, consumer tests 101/101 | RUST_PASS |
| `open-sse/services/model.js` (3 sync exports + private inferProvider; getModelInfoCore js_only async) | behavioral-spec/04-core-engine/model-utils | local | yes | diff 478/478 + 1524 manual + 12000 fuzz parity, consumer tests 127/127 | RUST_PASS |
| `open-sse/services/emptyFailover.js` (4 sync exports; peekStreamForContent/reconstructStream js_only streams) | behavioral-spec/04-core-engine/empty-failover | local | yes | diff 357/357 + 200-case manual parity, combo-empty-failover tests 68/68 | RUST_PASS |
| `open-sse/services/cursorModels.js` (4 sync parse exports + inlined protobuf decode trio; fetch/cache/http2 js_only) | behavioral-spec/04-core-engine/cursor-models | local | yes | diff 211/211 + 107 manual + 13500 fuzz parity, cursor tests 12/12 | RUST_PASS |
| `open-sse/services/kimchiModels.js` (buildKimchiModelsUrl + normalizeKimchiModel; fetch/cache/metadata-map js_only) | behavioral-spec/04-core-engine/kimchi-models | local | yes | diff 1749/1749 + 3461 manual parity, kimchi tests 30/30 | RUST_PASS |
| `open-sse/services/grokCliModels.js` (parseGrokCliModels; resolveGrokCliModels fetch/refresh js_only) | behavioral-spec/04-core-engine/grok-cli-models | local | yes | diff 1228/1228 + 4028 manual parity, grok-cli-models test 2/2 | RUST_PASS |
| `open-sse/services/copilotModels.js` (private expandCatalog; resolve/clear/cache js_only) | behavioral-spec/04-core-engine/copilot-models | local | yes | 4036 manual parity (no recordable exports), github-model-catalog test 31/31 | RUST_PASS |
| `open-sse/services/commandcodeModels.js` (parseCommandCodeModels; resolveCommandCodeModels fetch js_only) | behavioral-spec/04-core-engine/commandcode-models | local | yes | diff 1223/1223 + 4023 manual parity, commandcode model tests 11/11 | RUST_PASS |
| `open-sse/shared/clineAuth.js` (`getClineAccessToken`, `getClineAuthorizationHeader`; buildClineHeaders stays js_only) | behavioral-spec/04-core-engine/cline-auth | local | yes | diff 24/24 + 34-case manual parity, cline-auth test 4/4; crate converted to real API (`cline_access_token`/`cline_authorization_header` &str→String) with `napi-compat` bridge | RUST_PASS |
| `open-sse/utils/claudeSignature.js` (both fns) | behavioral-spec/04-core-engine/claude-signature | local | yes | diff 24/24 + 44-case manual parity (real E/R-form sigs); crate converted to real API (`has_claude_signature_prefix`/`is_valid_claude_signature` &str→bool, Node-lenient base64, UTF-16 length cap) with `napi-compat` bridge; 6/24 recorded cases replayed (rest are JS TypeErrors) | RUST_PASS |
| `open-sse/utils/modelMarkers.js` (`stripModelContextMarker`) | behavioral-spec/04-core-engine/model-markers | local | yes | diff 12/12 + 15-case manual parity, model-context-marker test 6/6; crate converted to real API (`strip_model_context_marker(&str) -> StrippedModel`, `ContextMarker` enum) with `napi-compat` bridge | RUST_PASS |
| `open-sse/shared/commandCodeHeaders.js` (`slugifyPath`; uuid/headers/env stay js_only) | behavioral-spec/04-core-engine/commandcode-headers | local | yes | diff 12/12 + 20-case manual parity, commandcode-headers test 18/18; crate converted to real API (`slugify_path(&str) -> String`, `String()` coercion documented as divergence) with `napi-compat` bridge; 12/12 recorded cases replayed | RUST_PASS |
| `open-sse/utils/clientDetector.js` (both exports) | behavioral-spec/04-core-engine/client-detector | local | yes | diff 344/344 pre-integration corpus (post-delegation stale-hash warning expected), consumer tests 4/4; crate converted to real API (`ClientTool` enum, `detect_client_tool`/`is_native_passthrough` over `Option<&Value>`/`&Value`, JS truthiness + TypeError messages preserved, `js-bridge` number_to_string for key coercion) with `napi-compat` bridge; 344/344 recorded cases replayed | RUST_PASS |
| `open-sse/utils/codexToolSchema.js` (both exports; stats mutation stays JS) | behavioral-spec/04-core-engine/codex-tool-schema | local | yes | diff 116/116 + 40-case manual parity incl. stats TypeErrors, codex tests 7/7; crate converted to real API (`has_unicode_property_escape`/`strip_codex_unsupported_patterns -> StrippedSchema{schema,removed}`, return-by-value per §queue decision) with `napi-compat` bridge; 116/116 recorded cases replayed | RUST_PASS |
| `open-sse/utils/responsesStreamHelpers.js` (2/4 exports; encoder/formatSSE fns stay js_only) | behavioral-spec/04-core-engine/responses-stream-helpers | local | yes | diff 176/176 ported cases, responses-abort-terminal test 6/6; crate converted to real API (`openai_responses_event_name`/`is_openai_responses_terminal_event` over `serde_json::Value` boundary, passthrough exception per plan §2.3) with `napi-compat` bridge; 178/178 recorded cases replayed in `tests/recorded.rs` | RUST_PASS |
| `open-sse/utils/error.js` (`buildErrorBody`; Response/async fns stay js_only) | behavioral-spec/04-core-engine/error-utils | local | yes | all buildErrorBody recorded cases match, consumer tests 15/15; crate converted to real API (`build_error_body -> ErrorBody{message,error_type,code}` + `to_value()`, JS ToPropertyKey/ToNumber coercion incl. radix literals, `js-bridge` number_to_string; `$num` non-finite status codes documented divergence) with `napi-compat` bridge; 421/521 recorded cases replayed (100 `$num` skipped) | RUST_PASS |

Notes:

- `src/lib/modelCatalog/`: only the pure `build(catalog, entries)` function
  was ported. `getSyncState`, `syncModelCatalog`, `startModelCatalogSync`
  stay in TS (`js_only` in `rust/model-catalog/rust-anything.json`) —
  they need fs/network/timers/env, tracked for a later Rust runtime.
- `src/sse/utils/`: only the two pure functions `fmtThink` and `maskKey`
  were ported. The console-logging helpers (`line`, `errorLine`, `debug`,
  `info`, `warn`, `error`, `request`, `response`, `stream`) and the
  stateful tag allocators (`nextTag`, `tagForSession`) stay in TS —
  console side effects and module-level mutable cursor, marked `js_only`
  in `rust/sse-utils/rust-anything.json`.
- `open-sse/providers/models/`: all 13 exported functions ported
  (`withCodexReviewModels`, `isMuseSparkModel`, `isDeepSeekModel`,
  `isOpencodeFreeTierModel`, `opencodeFamilyFormats`, `deriveModelName`,
  `normalizeModelId`, `normalizeModel`, `modelKind`, `modelQuotaFamily`,
  `modelStrip`, `modelTargetFormat`, `modelSupportedFormats`). Constants
  (`NAME_PATTERNS`, `MODEL_DEFAULTS`, `OPENCODE_FAMILIES`,
  `CODEX_REVIEW_SUFFIX`) remain JS data. `opencodeFamilyFormats` returns a
  family descriptor whose `match` field is a JS RegExp; the Rust port emits
  `{}` for it (RegExp has no JSON-serializable state) — verified consumers
  only read `supportedFormats`/`targetFormat`.
- `src/lib/oauth/providerHelpers.js`: ported `validateXaiOAuthEndpoint`,
  `decodeXaiIdTokenEmail`, `decodeJwtPayload`, `extractEmailFromAccessToken`,
  `extractCodexAccountInfo`. `fetchKiroProfileArn` stays JS (`js_only` —
  live HTTPS fetch to AWS). JWT/base64url decoding replicates Node's
  lenient `Buffer.from(.., "base64")`; `undefined` results use the
  `{$undefined:true}` wire marker, unwrapped by `index.cjs`.
- `open-sse/shared/qoder/encoding.js`: `qoderEncodeBody` ported — WAF-bypass
  base64 rearrange+substitute. `Buffer.from(array)` element coercion
  replicates ToUint8 semantics ("a"→0, verified by diff case
  `["a",1]` → `$_T_`).
- `src/lib/oauth/kiroExternalIdp.js`: ported `validateMicrosoftTokenEndpoint`,
  `normalizeScope`, `decodeJwtPayload`, `normalizeKiroExternalIdpAuth`.
  `buildExternalIdpRefreshParams` stays JS (`js_only` — returns a
  `URLSearchParams` instance). `resolveExpiresAt` implements Date parsing
  for numbers, booleans and ISO-8601 strings; V8's broader `Date.parse`
  formats (e.g. "Nov 19 2026") are a documented gap — they fall through to
  the expires_in/default path. Recorded fuzz cases never reached the
  success path, so parity was additionally verified manually on valid
  inputs (expires_in, JWT exp, error messages all identical).
- `open-sse/shared/qoder/contextTier.js`: ported `parseTierTokenCount`,
  `getQoderContextTiers`, `estimateQoderPromptTokens`,
  `resolveQoderContextTier`. `applyQoderContextTier` stays JS (`js_only` —
  mutates the payload object in place; object identity cannot cross the
  JSON wire). `estimateQoderPromptTokens` replicates `JSON.stringify`
  undefined semantics (dropped object props, `null` in arrays) and counts
  CJK over UTF-16 code units. `resolveQoderContextTier` reads
  `options.preference` only after the empty-tiers early return, matching
  source order (verified by diff: `options=null` + no tiers → `null`,
  not a throw). The generated wire used `read_dyn_opt`, which collapses
  `undefined`/`null`; the bindings were adjusted to `read_dyn` so the
  `{$undefined:true}` marker survives and `null` still throws where the
  source does.
- `open-sse/shared/qoder/sse.js`: `canonicalizeQoderUsage` ported.
  `createQoderSseCoalescer` stays JS (`js_only` — holds a
  ReadableStream controller, TextEncoder and mutable cursor; its internal
  call to `canonicalizeQoderUsage` now routes through the Rust export).
  The port replicates JS `Number()` coercion (radix literals, array join,
  bool/null/string), `??`-before-`num()` ordering, object/array spread,
  and `-0` normalization. Recorded fuzz covered only 12 cases, so a
  37-case manual parity sweep was run (cached_tokens top-level +
  details duplication, details arrays, reasoning_tokens fallback,
  non-finite/hex/array coercions — one real bug found and fixed:
  `out.cached_tokens` was initially missed).
- `open-sse/shared/qoder/constants.js`: all 13 function exports ported
  (region bases/URL builders, `qoderInferenceBase`,
  `getQoderStaticModelConfig`); all `QODER_*` data constants stay JS.
  The port replicates JS `ToPropertyKey` coercion on object lookups
  (`["cn"]` → `"cn"`, `{}` → `"[object Object]"`) and `Object.prototype`
  member hits (`"__proto__"`, `"constructor"`, `"toString"`, …): URL
  builders yield `"undefined/…"` strings or `undefined` exactly like the
  source, and `qoderInferenceBase` reproduces the V8 TypeError when a
  truthy non-string `accessToken` reaches `.startsWith`. Documented gap:
  `qoderRegionBases("constructor"|"toString"|…)` returns a JS function in
  the source — unrepresentable over JSON — approximated as `{}`.
- `open-sse/shared/qoder/queue.js`: ported `parseQoderQueueInfo`,
  `isQoderQueuedBody`, `computeQoderQueueDelayMs`, `parseQoderQueueStatus`
  (BFS walk over nested objects + JSON-encoded string fields, `undefined`
  markers preserved in the info object). `qoderQueueMaxWaitMs` stays JS
  (`js_only` — reads `process.env`); `qoderQueueStatusUrl` stays JS
  (`js_only` — URLSearchParams encoding). The options arg of
  `computeQoderQueueDelayMs` uses `read_dyn` so `null` still throws the
  destructure TypeError.
- `src/lib/db/helpers/`: ported `parseJson`, `stringifyJson`
  (`jsonCol.js`) and `stripNullBytes` (`nullBytes.js`). `stringifyJson`
  reimplements `JSON.stringify` over wire values — JS `Number::toString`
  formatting (`1e+21`), `undefined` object-prop drop / array `null`,
  `$num`/`$utf16` markers, non-finite → `null`. `parseJson` reproduces
  `JSON.parse` accepting f64-overflow literals (`"1e999"` → `Infinity`)
  that serde_json rejects. `makeKv`, `getMeta`, `setMeta`, `getMetaSync`,
  `setMetaSync` stay JS (`js_only` — SQLite adapter I/O).
- Wire fix in `rust/db-helpers/index.cjs`: object decode used `o[k] = v`,
  which routes `"__proto__"` keys through the prototype setter and loses
  the own property `JSON.parse` creates; now `Object.defineProperty`.
  Note: `rust-anything refresh` regenerates this file — reapply if the
  crate is refreshed. Other crates' `index.cjs` have the same latent bug.
- `open-sse/translator/concerns/`: 35 exports ported across
  `finishReason.js`, `image.js` (data-URI only), `json.js`, `reasoning.js`,
  `thinking.js`, `thinkingUnified.js`, `toolCall.js` (all but
  `buildChunk`), `usage.js`, `message.js`, `kiroConversation.js`,
  `claudeMessage.js` (`openAICompletionToClaudeMessage`;
  `Date.now()` fallback ids `msg_<ts>`/`toolu_<ts>_<n>` are
  nondeterministic — deterministic surface diffed, fallbacks
  smoke-verified), `modality.js` (`stripUnsupportedModalities`),
  `paramSupport.js` (`stripUnsupportedParams`), and
  `thinkingUnified.js` `applyThinking`.
  `toolCall.js` mutators (`ensureToolCallIds`,
  `fixMissingToolResponses`) use edits/`$ref`-items replay adapters;
  `fallbackToolCallId` is `Date.now()`-nondeterministic (smoke-verified).
  `stripUnsupportedModalities` uses an edits-replay adapter too
  (`op:"delete"` + `op:"set"` with `items` of `{"$ref":i}`/placeholders;
  `{edits,error}` on mid-mutation throws — verified edit-for-edit vs JS
  on 1120 body×format×caps combinations). `stripUnsupportedParams` uses
  the same edits-replay shape; its only capability-table read
  (`getCapabilitiesForModel().maxOutput` for the volcengine-ark clamps)
  stays in the JS adapter and is passed lazily under the exact rule-match
  conditions — verified edit-for-edit vs JS on 3528 provider×model×body
  combinations incl. real capability lookups. The plain diff export
  treats that ceiling as unavailable (recorded cases avoid the
  modelCeiling<cap divergence window). `applyThinking` uses the same
  edits-replay adapter; its capability/provider-table reads
  (`getCapabilitiesForModel`, `getThinkingLevels`, `PROVIDERS`
  transports/`thinkingFormat`) stay in the JS adapter and are passed via
  a `deps` arg — the ported core covers all 16 resolved thinking
  formats (openai, openai-responses, claude-adaptive, claude-budget,
  gemini-level, gemini-budget, zai, qwen, deepseek, kimi, minimax,
  hunyuan, step, nous, tokenrouter, kiro, commandcode) plus
  `stripAll`/`resolveFormat`/suffix-override/`display` semantics.
  Recorded diff cases pass `deps` as a 6th arg the JS original ignores
  (5100 cases → diff 6867/6867 total); adapter↔original parity verified
  on 17k+ body×provider×model×target×intent combinations. 3 stay
  `js_only`: `buildChunk`
  (returned chunk embeds the caller `delta` **by reference** —
  `claude-to-openai.js` mutates `toolCall.function.arguments` after emit
  and deferred readers must see it; object identity cannot cross the
  bridge — caught by `golden-response-stream.test.js`),
  `fetchImageAsBase64` + `prefetchRemoteImages` (network/SSRF),
  Kiro `nameMap`-adjacent stateful helpers. JS wrappers delegate via `createRequire` +
  `rust/translator-concerns/index.cjs`; Rust errors propagate (no fallback).
- serde_json ordering caveat (found porting `stripUnsupportedParams`):
  `Map::insert` on an existing key moves it to the END, and `Map::remove`
  swap-removes (last key fills the slot) — both diverge from JS
  `obj[k]=v`/`delete obj[k]` order. `js_set_prop`/`js_delete_prop` in
  `port.rs` rebuild the map to preserve order; use them for any mutation
  whose result is observable (returned objects). Edits replayed in JS are
  unaffected.
- `rust/translator-concerns/index.cjs`: the binary wire cannot express
  `undefined`/`NaN`/`-0`/`Map`/`Set`/`Date`/bytes — Rust emits single-key
  marker objects and `rDyn`/`rDynV` revive them (`$map` → real `Map`, required
  by `normalizeKiroToolSpecs().nameMap`). **`rust-anything refresh`
  regenerates `index.cjs` and wipes this fix — reapply after any refresh**
  (same caveat as the `__proto__` decode fix in `rust/db-helpers`).
- Translator suite after integration: 489 passed / 7 failed — all 7 are
  `golden-url-header.test.js` provider-header snapshots differing on
  environment values (app version 0.5.104→0.5.116, `linux`→`win32`, node
  v22→v24, local timezone offset, random UUIDs) — pre-existing baseline
  failures unrelated to this unit. Accidental snapshot additions were
  reverted; no snapshot was updated to hide a regression.
- `rust-anything gate` on this crate: every definition-of-done item passes
  when run individually (`cargo fmt --check`, `cargo clippy --all-targets
  -- -D warnings`, `cargo test` 3/3, `rust-anything build`,
  `rust-anything diff` 1539/1539, `rust-anything bench` ~1.03x parity).
  The `gate` wrapper itself did not terminate: across two runs (~75min and
  ~65min) it stayed at ~1 core in its post-diff coverage-measurement phase
  without emitting results — the largest recorded corpus to date (1539
  cases vs ≤248 for all previous units), likely a tooling performance
  issue rather than a correctness one. Documented per the "gate must
  finish or its hang must be explicitly documented" rule; revisit if a
  smaller/faster coverage path appears.
- Workflow note: `rust-anything gate` verifies the JS source still matches
  the recorded hash, so gate must run BEFORE disabling the JS bodies.
  Integrate into JS only after gate passes.
- Next.js route handlers returning `Response` objects are NOT portable via
  the JSON-value bridge (recordings capture `{}`); they need a
  `{status, headers, body}` contract — see `docs/migration/decisions.md`.
| `open-sse/utils/awsEventStream.js` (`crc32`, `encodeEventFrame`; `parseEventFrame` stays js_only — `instanceof Uint8Array`) | behavioral-spec/04-core-engine/aws-event-stream | local | yes | diff 123/123 + JS smoke (crc32("123456789")=0xCBF43926, encode→parse round-trip) | RUST_PASS |
| `open-sse/utils/reasoningContentInjector.js` (`injectReasoningContent`, whole module) | behavioral-spec/04-core-engine/reasoning-content-injector | local | yes | diff 53/53 (4 throws) + repo test 12/12 + JS smoke | RUST_PASS |
| `open-sse/utils/toolDeduper.js` (`dedupeTools`, whole module; edits-replay adapter for in-place message mutation) | behavioral-spec/04-core-engine/tool-deduper | local | yes | diff 233/233 (2 throws) + repo test 11/11 + edits replay verified vs JS | RUST_PASS |
| `open-sse/utils/geminiCookies.js` (`normalizeGeminiCookieInput`, `normalizeGeminiValidationCookie`, whole module) | behavioral-spec/04-core-engine/gemini-cookies | local | yes | diff 275/275 (219 throws) + repo test 13/13 + JS smoke | RUST_PASS |
| `open-sse/utils/webCookieAuth.js` (all 8 exports, whole module) | behavioral-spec/04-core-engine/web-cookie-auth | local | yes | diff 484/484 + repo tests 67/67 (muse-json-cookies, web-cookie-validation, perplexity-web, xiaomi-mimo) | RUST_PASS |
| `open-sse/utils/awsSigv4.js` (`escapeUri`, `signAwsRequest`, whole module; SigV4 for Bedrock) | behavioral-spec/04-core-engine/aws-sigv4 | local | yes | diff 61/61 (aws4-pinned vectors) + repo test 8/8 | RUST_PASS |
| `open-sse/utils/kiroSessionReplay.js` (`applyKiroSessionReplay`, `clearKiroSessionReplayStore`, whole module; msg0 freeze/replay store) | behavioral-spec/04-core-engine/kiro-session-replay | local | yes | diff 26/26 (2 throws) + repo test 14/14 | RUST_PASS |
| `open-sse/utils/upstreamHeaders.js` (`upstreamResponseHeaders`, whole module; pairs-flattening adapter for Headers-like args) | behavioral-spec/04-core-engine/upstream-headers | local | yes | diff 25/25 (6 throws) + repo test 7/7 + Headers/Map smoke; crate converted to real API (`upstream_response_headers` generic over `(name, value)` pairs → `Vec<(String, V)>`, string-only names, forEach dispatch stays in `napi-compat` scaffold) | RUST_PASS |
| `open-sse/utils/sessionManager.js` (all 8 exports, whole module; session-id stores + extraction) | behavioral-spec/04-core-engine/session-manager | local | yes | diff 49/49 (2 throws, deterministic subset — nondet ids can't diff) + repo tests 36/36 + store smoke; post-fix: `deriveSessionId` accepts `undefined`/`null` (was napi `String` rejection — caught by `coverage-all-models` 'ag' case, now 127/127) | RUST_PASS |
| `open-sse/utils/sse.js` (`sseChunk`, `chatChunkSse`, whole module; JSON.stringify reimplemented in Rust) | behavioral-spec/04-core-engine/sse | local | yes | diff 51/51 (4 throws) + JS smoke; gate size FAIL accepted (JSON.stringify engine vs 12-line JS) | RUST_PASS |
| `open-sse/utils/streamHelpers.js` (all 6 exports; edits-replay adapter for chunk/seenIds mutation) | behavioral-spec/04-core-engine/stream-helpers | local | yes | diff 614/614 (73 throws) + repo tests 22/22 + edits replay verified; nondet Date.now ids smoke-only | RUST_PASS |
| `open-sse/services/qoderModels.js` (isQoderPat + routableQoderModels; credential/catalog fetch + caches js_only) | behavioral-spec/04-core-engine/qoder-models | local | yes | diff 83/83 + 116 manual parity (orig + adapter), qoder catalog/context tests 22 pass (proxy-replay 6 pre-existing env fails) | RUST_PASS |
| `open-sse/services/systemoneRouter.js` (extractPromptState + buildChoiceCriteria + parseSystemOneRouteAnswer + orderModelsByChoice; sticky-session store fns js_only) | behavioral-spec/04-core-engine/systemone-router | local | yes | diff 479/479 + 262 curated + 15000 fuzz parity + 262 adapter parity, combo-smart-router tests 19/19 | RUST_PASS |
| `open-sse/services/tokenRefresh.js` (isUnrecoverableRefreshError + getRefreshLeadMs + parseVertexSaJson + formatProviderCredentials; provider refresh dispatch/vertex/retry js_only) | behavioral-spec/04-core-engine/token-refresh | local | yes | diff 1161/1161 (38 throws) + 1504 curated + 20000 fuzz + 1161 adapter parity; token-refresh-generic 7 fails pre-existing env | RUST_PASS |
| `open-sse/services/capacityAdapter.js` (getCapacityAdapterConfig/Models/Strategy + getActiveAdapterStrategy + stripHistoryForContext as indices plan; augment/withCapacityAdapterStripping js_only — need getCapabilitiesForModel) | behavioral-spec/04-core-engine/capacity-adapter | local | yes | diff 5666/5666 (215 throws) + 7363 curated + 20000 fuzz + identity-aware strip parity; glm53/hermes-vision 18/18 + combo-smart-router 19/19 | RUST_PASS |
| `open-sse/services/combo.js` (detectRequiredCapabilities + getComboModelsFromData + isZeroContentResponse; reorderByCapabilities/getRotatedModels/resetComboRotation/handleComboChat/handleFusionChat js_only — caps/state/stream-bound) | behavioral-spec/04-core-engine/combo-utils | local | yes | diff 7818/7818 (1163 throws) + 914 curated + 18000 fuzz parity; combo suite 152/155 (3 pre-existing fails verified against original), combo-smart-router 19/19 | RUST_PASS |
| `open-sse/services/accountFallback.js` (all 14 function exports; MODEL_LOCK_* consts stay JS; Date.now injected trailing arg + auto-append for recorded diffs) | behavioral-spec/04-core-engine/account-fallback | local | yes | diff 1430/1430 + 1823 curated + 8000 fuzz + adapter parity; account-fallback consumers 36/36 (nvidia-params has no suite — pre-existing); V8 legacy Date.parse fallback incl. ~115 probed forms | RUST_PASS |
| `open-sse/utils/cursorChecksum.js` (generateHashed64Hex + generateSessionId + generateCursorChecksum; buildCursorHeaders js_only — randomUUID/tz/env) | behavioral-spec/04-core-engine/cursor-checksum | local | yes | diff 444/444 (deterministic exports only — checksum output embeds Date.now) + 922 curated + 48000 fuzz parity; cursor suite 78/78; uuid@13 v35 byte semantics + URIError/RangeError/TypeError paths replicated | RUST_PASS |
| `open-sse/utils/claudeCloaking.js` (extractClaudeSessionIdFromUserId + cloakClaudeTools + decloakToolNames + decloakStreamChunk; applyCloaking js_only — randomBytes/randomUUID/sha256; $passthrough identity sentinel; hand-rolled JSON.parse) | behavioral-spec/04-core-engine/claude-cloaking | local | yes | diff 980/980 (128 throws) + 1037 curated + 80000 fuzz; claude-cloaking + stream-decloak suites 21/21 | RUST_PASS |
| `open-sse/utils/opencodeFingerprint.js` (fingerprintToolKey + concealFingerprintToolNames + appendMissingFingerprintTools + retargetToolChoice + aliasHistoryToolCalls + restoreToolNames as mutation/passthrough plans; applyEnvFingerprint/applyFingerprintTools/record+takeRenamedToolNames js_only — env/WeakMap-bound) | behavioral-spec/04-core-engine/opencode-fingerprint | local | yes | diff 908/908 + 793 curated + 40000 fuzz parity; opencode fingerprint suites 53/53 | RUST_PASS |
| `open-sse/utils/cursorProtobuf.js` (22 codec exports — encode/decode varint+field+message, agent-value, MCP tool/args/result, extractTextFromResponse; encodeMetadata/encodeRequest/buildChatRequest/wrapConnectRPCFrame/generateCursorBody/generateToolResultBody/parseConnectRPCFrame js_only — uuidv4/zlib/env) | behavioral-spec/04-core-engine/cursor-protobuf | local | yes | diff 1688/1688 + 315 curated + 420000 fuzz parity; cursor suite 97/97 (oauth-cursor-auto-import 8 known-fails); generic-indexing decode primitives replicate orig non-termination on malformed input | RUST_PASS |
| `open-sse/executors/chatgpt-web/deltaV1.js` (parseChatGptWebEncodedItem + ChatGptWebDeltaV1Decoder as decoderInit/Snapshot/Ingest state machine — class js_only at JS boundary; partial-mutation-on-throw preserved via {state,error} channel) | behavioral-spec/04-core-engine/chatgpt-web-delta | local | yes | diff 12/12 (parse export) + 103 curated + 30000 fuzz parity incl. per-step snapshot; $utf16obj revive fix shared with claude-cloaking/cursor-protobuf adapters | RUST_PASS |
| `open-sse/executors/chatgpt-web/imageSniff.js` (sniffImageFormat + sniffImageDimensions — full port; MAX_IMAGE_* consts stay JS) | behavioral-spec/04-core-engine/image-sniff | local | yes | diff 1064/1064 (49 throws) + 74 curated + 80000 fuzz parity; attachments.js imports clean; generic byte-view model replicates Buffer-only method TypeErrors on Uint8Array/arrays/objects | RUST_PASS |
| `open-sse/executors/gemini-web/capabilities.js` (isForcingToolChoice + requestsThinkingBudget + checkGeminiWebUnsupportedControls — full port; GEMINI_WEB_UNSUPPORTED_CONTROL_CODE stays JS) | behavioral-spec/04-core-engine/gemini-web-capabilities | local | yes | diff 468/468 + 297 curated + 90000 fuzz parity; gemini-web.js imports clean; crate converted to real API (`is_forcing_tool_choice`/`requests_thinking_budget`/`check_gemini_web_unsupported_controls` over `serde_json::Value`, `UnsupportedControl` struct) with `napi-compat` bridge; 468/468 recorded cases replayed | RUST_PASS |
| `open-sse/executors/deepseek-web/stream-format.js` (all 5 exports — isThinkingModel/isSearchModel/cleanDeepSeekToken/formatStreamContent/appendSearchCitations) | behavioral-spec/04-core-engine/deepseek-stream-format | local | yes | diff 1387/1387 (402 throws) + 1377 curated + 72049 fuzz parity; deepseek-web.js imports clean | RUST_PASS |
| `open-sse/services/minimaxCodeUsage.js` (parseMembership + parsePlanWindows — full port; signedAccountRequest/fetch orchestrators js_only — md5/env/clock) | behavioral-spec/04-core-engine/minimax-code-usage | local | yes | diff 502/502 (58 throws) + 178 curated + 60000 fuzz parity; minimax-code-usage+code+lease+usage-dispatch suites 56/56 | RUST_PASS |
| `open-sse/executors/gemini-web/modeSelection.js` (resolveGeminiModelMode + describeModeSelectionFailure — full port; page-bound selectors js_only) | behavioral-spec/04-core-engine/gemini-web-mode-selection | local | yes | diff 1089/1089 + 1256 curated + 80000 fuzz parity; $date→toString tz-bound divergence documented | RUST_PASS |
| `open-sse/executors/grok-web-tools.js` (all 7 exports — full port; crypto.randomUUID fallback -> $randcall marker) | behavioral-spec/04-core-engine/grok-web-tools | local | yes | diff 1812/1812 (158 throws) + 589 curated + 80000 fuzz parity; grok-web.js loads clean | RUST_PASS |
| `open-sse/providers/pricing.js` (all 6 exports + 5 data tables via pricing-data.json — full port) | behavioral-spec/04-core-engine/provider-pricing | local | yes | diff 7120/7120 (1876 throws) + 4021 curated + 200000 fuzz parity; pricing consumer suites 33/33; $date toString tz-bound divergence documented | RUST_PASS |
| `open-sse/providers/capabilities.js` (4 fns ported + 4 tables via capabilities-data.json; visionPatterns.js folded in; aggregateComboCapabilities/setCatalogSource js_only) | behavioral-spec/04-core-engine/provider-capabilities | local | yes | diff 1429/1429 (129 throws) + 1423 curated + sampled fuzz parity; 363 consumer tests; two-phase resolve preserves lazy catalog calls | RUST_PASS |
| `open-sse/providers/thinkingLevels.js` (getThinkingLevels — full port; kiro effort-path predicate inlined from kiroConstants.js, gated pre-caps in index.cjs) | behavioral-spec/04-core-engine/thinking-levels | local | yes | diff 943/943 + 3409 curated + 120000 fuzz parity (incl. direct kiroEffortPath vs resolveKiroEffortPath); 92 consumer tests | RUST_PASS |
| `open-sse/services/nous.js` (all 5 function exports — full port; URL/OAuth constants stay JS for providers/registry/nous.js) | behavioral-spec/04-core-engine/nous | local | yes | diff 281/281 + 299 manual (2 $date toString tz-bound fails) + 40000 fuzz parity; nous consumer tests 36/36; gate size FAIL accepted (JS ToNumber/ToString engine vs 92-line JS) | RUST_PASS |
| `open-sse/shared/clineEnvelope.js` (unwrapClineEnvelope — full port; provider opt-in via quirks-data.json registry snapshot; provider arg widened to Value for ToPropertyKey fidelity) | behavioral-spec/04-core-engine/cline-envelope | local | yes | diff 338/338 + 316 manual (2 prototype-chain wire fails) + 60000 fuzz parity; cline-free-models-envelope tests 14/14; gate all pass | RUST_PASS |
| `open-sse/utils/usageTracking.js` (11 pure exports ported — addBufferToUsage/filterUsageForFormat/normalizeUsage/canonicalizeUsage/hasValidUsage/extractUsage/mergeUsage/estimateInputTokens/estimateOutputTokens/formatUsage/estimateUsage; COLORS/DEBUG_USAGE/logUsage stay JS) | behavioral-spec/04-core-engine/usage-tracking | local | yes | diff 913/913 (5 throws) + 493 manual (1 callable-toString wire fail) + 79648 fuzz (352 $date toString tz-bound fails); usage consumer tests pass; gate all pass | RUST_PASS |
| `open-sse/shared/zedAuth.js` (6 pure exports ported — encode/decodeZedPrivateKeyVerifier, parseZedCallbackPayload, buildZedUserAuthHeader, resolveZedOrganizationId, mapZedModel; RSA decrypt/keygen + fetch/cache stay js_only) | behavioral-spec/04-core-engine/zed-auth | local | yes | diff 506/506 (156 throws, recorded via --module .orig) + 1366 manual + 18927 fuzz parity; gate all pass; zed consumer suites 41/41 assertions (2 EPERM temp-dir cleanup flakes, pre-existing) | RUST_PASS |
| `open-sse/shared/qoder/cosy.js` (all 3 exports — generateMachineId/deriveMachineId/buildCosyHeaders; AES-128-CBC key=IV + RSA PKCS1v15 + MD5 sig + 19-header map; entropy-injected trailing arg for uuid×4/RSA pad/Date.now) | behavioral-spec/04-core-engine/qoder-cosy | local | yes | diff 305/305 (157 throws, deterministic oracle.mjs) + 749 manual + 20000 fuzz parity; gate all pass except accepted size FAIL (JS-semantics engine); qoder.test.js buildCosyHeaders suite green; 6 qoder-proxy-replay fails are pre-existing undici/global-fetch mock gap, unrelated | RUST_PASS |
| `open-sse/translator/webTools.js` (9 pure exports ported — getRequestedToolNames/resolveRequestedToolName/parseLooseJsonObject/stripRanges/toArgumentsString/serializeToolsToPrompt/parseToolCallsFromText/prepareToolMessages/buildToolAwareResult; getToolNonce stays JS WeakMap+random, nonce/now passed via trailing entropy arg) | behavioral-spec/04-core-engine/web-tools | local | yes | diff 178/178 (11 throws, deterministic oracle.mjs) + 1566 manual + 20000 fuzz parity; gate all pass except accepted size FAIL (JS-semantics engine); web-cookie consumer suites 84/84 + adapter nonce roundtrip verified | RUST_PASS |
| `open-sse/shared/awsCredentials.js` (2 pure exports ported — detectCredentialMode/resolveRegion; resolveAwsCredentials/clearAwsCredentialCache stay js_only async+cache+lazy SDK, call Rust-backed mode/region) | behavioral-spec/04-core-engine/aws-credentials | local | yes | diff 940/940 (447 throws, recorded via --module .orig) + 1941 manual + 30000 fuzz parity; gate all pass; aws-credentials.test.js 27/27 | RUST_PASS |
| `open-sse/translator/deepseekWebTools.js` (3 pure exports ported — serializeDeepSeekToolPrompt/buildToolConversationPrompt/parseDeepSeekToolCalls staged pipeline; getToolNonce stays JS WeakMap+random via entropy arg, parseFullWidthDsmlCalls/finalize* stay JS Ajv-bound as staged forkDsml input; reuses webtools-rs rlib) | behavioral-spec/04-core-engine/deepseek-web-tools | local | yes | diff 924/924 (57 threw, deterministic oracle.mjs staged contract) + 513 manual + 20000 fuzz parity; gate all pass; adapter nonce roundtrip verified (correct _nonce → tool_calls, wrong → rejected) | RUST_PASS |
| `open-sse/translator/formats/responsesApi.js` (all 5 exports ported — normalizeResponsesInput/clampResponsesCallId/coerceResponsesArguments/coerceResponsesOutput/convertResponsesApiFormat; MAX_RESPONSES_CALL_ID_LEN re-exported; Date.now via entropy arg; wire-unencodable args delegate to .orig) | behavioral-spec/04-core-engine/responses-api | local | yes | diff 130/130 (--count 0, deterministic inputs) + 145 manual + 4000 fuzz parity; gate all pass except accepted size FAIL (JS-semantics engine); responses-parallel-tool-calls 7/7, broader responses suites 122/124 (2 fails reproduce on baseline) | RUST_PASS |
| `open-sse/translator/formats/openai.js` (filterToOpenAIFormat — full port; VALID_OPENAI_* constants re-exported from schema; opts as required Value so null-vs-undefined default preserved; adapter copies mutated messages/tools/tool_choice keys back for in-place-mutation contract; wire-unencodable args delegate to .orig) | behavioral-spec/04-core-engine/openai-format | local | yes | diff 102/102 (11 throws, recorded via --module .orig) + 125 manual + 20000 fuzz parity; gate all pass; alicode-cache-control-2069 4/4 (in-place mutation verified); format-roundtrip/bugs-openai-bridge suite fails reproduce on baseline (@/ alias env issue) | RUST_PASS |
| `open-sse/translator/formats/maxTokens.js` (adjustMaxTokens — full port returning Value: JS `||`/relational/`+`/ToNumber coercion incl. string-concat and BigInt-throw edges; ceiling default applies only on undefined; $date exact via valueOf-ms in numeric paths, "Invalid Date" approximation documented for string paths; wire-unencodable args delegate to .orig) | behavioral-spec/04-core-engine/max-tokens | local | yes | diff 2130/2130 (6 throws, recorded via --module .orig) + 2165 manual + 20000 fuzz parity; gate all pass; bugs-toClaude-context/golden-request/format-roundtrip 22 pass + 4 expected-fail | RUST_PASS |
| `open-sse/translator/response/cursor-to-openai.js` (cursorToOpenAIResponse — passthrough port: falsy→null, truthy→identity; register() side-effect stays in JS wrapper; unit recorded via standalone oracle.mjs since registry import hangs plain-node record; wire-unencodable args delegate to .orig) | behavioral-spec/04-core-engine/cursor-to-openai | local | yes | diff 272/272 + 291 manual + 20000 fuzz parity; gate all pass (size 5.5x accepted — helper-dominated tiny fn); crate converted to real API (`cursor_to_openai_response(&Value) -> Option<&Value>` passthrough) with `napi-compat` bridge | RUST_PASS |
| `open-sse/translator/response/openai-to-antigravity.js` (openaiToAntigravityResponse — staged contract (chunk,state,{now})->{response,state}: tool_call accumulation across chunks, toolNameMap $map lookup, proto-member finish_reason approximation ($undefined≡function over JSON), faithful JSON.parse incl. 1e999→Infinity, array-state named-prop normalization, register() stays JS; wire-unencodable args + array state delegate to .orig) | behavioral-spec/04-core-engine/openai-to-antigravity | local | yes | diff 212/212 (17 throws) + 70 manual + 20000 fuzz parity; gate all pass (size 1.4x); bugs-antigravity/format-roundtrip/golden-response-stream 22/22 | RUST_PASS |
| `open-sse/translator/response/ollama-to-openai.js` (ollamaToOpenAIResponse + ollamaBodyToOpenAI — staged contract (chunk,state,{now})->{response,state}: state.ollama init + accumulatedContent/Thinking/hadToolCalls mutations, inlined toOpenAIUsage(ollama)/toOpenAIFinish(ollama)/fallbackToolCallId/buildChunk (concerns-rs rlib has napi collision), faithful JSON.stringify for tool arguments, array/Map/Set/Date state + wire-unencodable args delegate to .orig) | behavioral-spec/04-core-engine/ollama-to-openai | local | yes | diff 299/299 (74 throws) + 103 manual + 20000 fuzz parity; gate all pass except size 12.2x (shared JS-semantics toolkit); golden-response-stream/ollama-usage/ollama-stream-tail/finish-reason/usage-concern/usage-dispatch 64/64 | RUST_PASS |
| `open-sse/translator/response/gemini-to-openai.js` (geminiToOpenAIResponse — staged contract (chunk,state,{now})->{response,state,effects}: inlined toOpenAIUsage(gemini)/toOpenAIFinish/reasoningDelta/encodeDataUri/buildChunk, effects replay storeGeminiThoughtSignature, array/Map/Set/Date state + wire-unencodable args delegate to .orig) | behavioral-spec/04-core-engine/gemini-to-openai | local | yes | diff 210/210 (21 throws) + 86 manual + 20000 fuzz parity; gate all pass except size 10.3x (shared JS-semantics toolkit); golden-response-stream/antigravity-thought-signature-family/gemini-usage-projectid/gemini-unknown-schema-fields/claude-trailing-user-turn-source-formats 33/33 | RUST_PASS |
| `open-sse/translator/response/commandcode-to-openai.js` (commandCodeToOpenAIResponse — staged contract (chunk,state,{now})->{response,state}: NDJSON AI-SDK event switch, inlined toOpenAIUsage(commandcode)/toOpenAIFinish(commandcode)/reasoningDelta/buildChunk/fallbackToolCallId(now), Map/Set state via $map/$set markers + SameValueZero, array/Map/Set/Date state + wire-unencodable args delegate to .orig, revive() markers on wire-path results) | behavioral-spec/04-core-engine/commandcode-to-openai | local | yes | diff 210/210 (25 throws) + 172 manual + 20000 fuzz parity; gate all pass except size 8.9x (shared JS-semantics toolkit); commandcode-to-openai/usage/executor/finish-reason-concern/golden-response-stream/headers/kimi-k3-1-pro/live-models/new-models 94/94 | RUST_PASS |
| `open-sse/translator/response/kiro-to-openai.js` (kiroToOpenAIResponse — staged contract (chunk,state,{now})->{response,state}: SSE event:/data: line parser + :event-type:/:content-type: variants, OpenAI pass-through with toolNameMap name restore (Map .size/.get via $map + SameValueZero), assistantResponseEvent/reasoningContentEvent/toolUseEvent/messageStopEvent/done/usageEvent dispatch, inlined toOpenAIUsage(kiro n()-coercion + pick)/toOpenAIFinish(kiro)/reasoningDelta/buildChunk/fallbackToolCallId(call_<now>), array/Map/Set/Date state + wire-unencodable args delegate to .orig, pass-through returns chunk by reference via adapter shortcut, revive() markers on wire-path results) | behavioral-spec/04-core-engine/kiro-to-openai | local | yes | diff 303/303 (99 throws, 200 generated + 93 inputs) + 106 manual + 20000 fuzz parity; gate all pass except size 9.1x (shared JS-semantics toolkit); bugs-kiro/kiro-tool-name-roundtrip/golden-response-stream/claude-kiro-direct/agent-client-fixes/golden-request/golden-translator-concerns/format-roundtrip all pass | RUST_PASS |
| `open-sse/translator/request/gemini-to-openai.js` (geminiToOpenAIRequest — first request-side unit; pure fn (model,body,stream)->result, no state/mutation/entropy; inlined adjustMaxTokens/encodeDataUri/collapseTextParts + ROLE/GEMINI_ROLE/OPENAI_BLOCK consts; contents/tools/parts loops Array.isArray-guarded, tool.functionDeclarations for-of is the only unguarded iterable (V8 "tool.functionDeclarations is not iterable" source-text error); wire-unencodable args delegate to .orig, revive() markers on wire-path result) | behavioral-spec/04-core-engine/gemini-to-openai-request | local | yes | diff 279/279 (27 throws) + 41 manual + 20000 fuzz parity; gate all pass except size 11.3x (shared JS-semantics toolkit); golden-request/gemini-request-tool-results/gemini-36-integration/embeddingsCore 70/70 | RUST_PASS |
| `open-sse/translator/request/openai-to-cursor.js` (openaiToCursorRequest — pure (model,body,stream,credentials)->result, model/stream/credentials unused; two-pass convertMessages: for..of meta-map pass + indexed .length pass, toolCallMetaMap Vec+SameValueZero internal, tool_use/tool_result Claude-block scan, <tool_result> XML blocks with control-char sanitize + entity escape, rest-destructure strips user/metadata/tool_choice/stream_options/system, max_tokens=32000; wire-unencodable args delegate to .orig, revive() markers on result) | behavioral-spec/04-core-engine/openai-to-cursor | local | yes | diff 215/215 (25 throws) + 36 manual + 20000 fuzz parity; gate all pass except size 11.3x (shared JS-semantics toolkit); bugs-gemini-cursor-commandcode/golden-request/cursor-agent-exec-request/cursor-kv-metadata-roundtrip 32 pass + 3 expected-fail | RUST_PASS |
| `open-sse/translator/request/openai-to-ollama.js` (openaiToOllamaRequest — pure (model,body,stream)->result; two-pass normalizeMessages: pass1 assistant tool_calls -> toolCallMap (Map, any key type), pass2 tool msgs -> {role:tool,tool_name,content} skipping empty, assistant+tool_calls -> Ollama format with safeParseJSON on string arguments, normal msgs skip empty non-assistant; normalizeContent join("\\n") with ToString coercion; extractImagesFromContent data-URI base64 via inlined parseDataUri; options lazily created temperature->num_predict->top_p; wire-unencodable args delegate to .orig, revive() markers on result) | behavioral-spec/04-core-engine/openai-to-ollama | local | yes | diff 209/209 (26 throws) + 30 manual + 20000 fuzz parity; gate all pass except size 13.0x (shared JS-semantics toolkit); openai-to-ollama-malformed/prefetch-images/ollama-systemone 27/27 (translator-request-normalization 4 fails = known baseline) | RUST_PASS |
| `open-sse/translator/request/antigravity-to-openai.js` (antigravityToOpenAIRequest — pure (model,body,stream)->result; body.request||body unwrapping; generationConfig -> max_tokens(adjustMaxTokens)/temperature/top_p/top_k/reasoning_effort(budgetToEffort Number()-ctor semantics); systemInstruction extractText parts-join; convertContent thought/thoughtSignature/text(!=="" strict)/inlineData/functionCall/functionResponse -> tool_calls+tool_results with collapseTextParts; tools.functionDeclarations UNGUARDED for-of (V8 source-text error); normalizeSchemaTypes recursive lowercase-type/strip-enumDescriptions/Object.entries-props/items with marker-faithful spread; BigInt-aware relational compare (StringToBigInt SyntaxError path); wire-unencodable args delegate to .orig, revive() markers on result) | behavioral-spec/04-core-engine/antigravity-to-openai | local | yes | diff 211/211 (33 throws) + 41 manual + 20000 fuzz parity (fuzz caught BigInt rel divergence, fixed); gate all pass except size 9.2x (shared JS-semantics toolkit); bugs-antigravity/thinking-unified/antigravity-cache/antigravity-billing-header-rewrite 84 + golden-request/format-roundtrip 12/12 | RUST_PASS |
| `open-sse/translator/request/openai-to-commandcode.js` (openaiToCommandCodeRequest — (model,body,stream,credentials)+staged entropy{now,uuid,cwd,platform}; convertMessages two-pass: toolCallIdToName Map from assistant tool_calls then per-role conversion (system->flattenText join "

", tool->tool-result blocks w/ name fallback chain, assistant->reasoning+text+tool-call blocks safeParseJson, else->user toContentBlocks); toNativeImageBlock image_url/image data-URI + claude source base64; convertTools function/plain-schema; params order model/messages/stream!==false/max_tokens??max_output_tokens??64000/temperature??0.3 + system/tools/top_p!=null/reasoning_effort chain; toCommandCodeSessionUuid sha256->UUID or entropy.uuid; config.date new Date(now).toISOString slice(0,10) w/ Date-ctor coercion (bigint->TypeError, string->Date.parse~NaN); cwd/platform injected via entropy (record/diff temp-cwd divergence proven)) | behavioral-spec/04-core-engine/openai-to-commandcode | local | yes | diff 302/302 (225 throws) + 52 manual + 20000 fuzz parity (fuzz caught Date("")->NaN vs ToNumber->0 + BigInt TypeError, fixed); gate all pass except size 8.8x (shared JS-semantics toolkit); openai-to-commandcode/commandcode-headers/headroom-commandcode/agent-client-fixes/bugs-gemini-cursor-commandcode/golden-request/golden-translator-concerns 74+3xfail | RUST_PASS |
| `open-sse/translator/request/claude-to-openai.js` (claudeToOpenAIRequest — pure (model,body,stream,credentials,opts={}); eval order max_tokens(adjustMaxTokens 64000/32000/thinking+1024)->temperature!==undefined->system->messages->fixMissingToolResponses->tools->tool_choice->reasoning_effort chain->reasoning; system strip billing-header regex + preserveCacheControl parts/cache_control-on-last-part; convertClaudeMessage normalize-then-role, system->systemReminderText <instructions>, blocks text/image(base64->data-uri)/tool_use(JSON.stringify input||{})/tool_result(content+image parts+[Image from tool result] marker), tool_results+parts -> multi-msg [tools...,user], tool_calls->assistant, collapseTextParts cache_control-aware, fixMissing splices "[No response received]" SameValueZero; opts read lazily (null opts throws only on preserve-gated paths; wire reads opts as required Dyn — read_dyn_opt collapses null->None); full ToPrimitive Abstract Relational Compare in ct_rel (objects->toString, $date->valueOf-ms, both-strings lexicographic, BigInt StringToBigInt path); msg.content bare-object->array mutation approximated locally (input untouched); wireSafe gates fns/symbols/bigint/custom-proto to .orig, revive() markers on result) | behavioral-spec/04-core-engine/claude-to-openai-request | local | yes | diff 316/316 + 143 manual + 20000 fuzz parity (fuzz caught ToPrimitive rel gap + null-opts wire collapse, both fixed); gate all pass except size 7.9x (shared JS-semantics toolkit); claude-cache-budget/bugs-claudeCode-context/bugs-openai-bridge/claude-refusal-stream/claude-thinking-stream-boundaries 34+3xfail, golden-request/format-roundtrip 12/12 | RUST_PASS |
| `open-sse/translator/response/claude-to-openai.js` (claudeToOpenAIResponse — staged contract (chunk,state,{now})->{response,state} returning ARRAY-or-null; message_start id/model/toolCallIndex=0 + usage capture (typeof-number coercion, prompt=input+cacheRead+cacheCreate, cache keys only >0); content_block_start server_tool_use->serverToolBlockIndex skip / text->textBlockStarted / tool_use->toolCallIndex++ postfix + toolNameMap.get||name + toolCalls.set(block-index, shared toolCall obj); content_block_delta strict-eq serverToolBlockIndex skip, text_delta/thinking_delta(reasoningDelta)/input_json_delta(toolCalls.get + arguments += partial_json, fresh emit obj); content_block_stop serverTool reset -1 else clears started flags; message_delta usage merge (output_tokens never falls back, prev=state.usage||{}) + stop_reason->toOpenAIFinish(claude) + refusal stop_details.explanation content-first + finalChunk usage=toOpenAIUsage(claude) + finishReasonSent; message_stop fallback finishReason (toolCalls?.size>0) + usageObj spread; inlined buildChunk/reasoningDelta/toOpenAIUsage(claude)/toOpenAIFinish(claude); Map state via $map + SameValueZero; adapter linkToolCallArgs getter re-links shared toolCall arguments aliasing (JS_ONLY buildChunk by-reference embed); array/Map/Set/Date state + wire-unencodable args delegate to .orig, revive() markers) | behavioral-spec/04-core-engine/claude-to-openai-response | local | yes | diff 327/327 (36 throws) + 114 manual + 20000 fuzz parity; gate all pass except size 8.9x (shared JS-semantics toolkit); golden-response-stream/claude-refusal-stream/claude-thinking-stream-boundaries/golden-translator-concerns/claude-cache-budget-single-object 37/37 + bugs-claudeCode-context/bugs-openai-bridge/claude-claude-stream-decloak/anthropic-gateway-passthrough/openai-responses-usage-pivot 23+3xfail | RUST_PASS |
| `open-sse/translator/response/openai-to-claude.js` (openaiToClaudeResponse — staged contract (chunk,state,{now})->{response,state} returning ARRAY-or-null; usage capture (typeof-number prompt/completion, cached/cache_creation via prompt_tokens_details, input=prompt-read-create, cache keys only >0); message_start messageId=chunk.id.replace(chatcmpl-)||msg_<now> with falsy/'chat'/len<8 -> extend_fields.requestId||traceId||msg_<now>, model||MODEL_FALLBACK, nextBlockIndex=0; extractReasoningText inlined (reasoning_content>reasoning>reasoning_details text/content) -> thinking block + thinking_delta; delta.content -> text block + text_delta; tool_calls for-of idx??0, id&&!has -> block start w/ proxy_ strip, arguments truthy -> toolArgBuffers lazy Map concat (get||"")+arg; finish_reason -> stop blocks, for-of state.toolCalls buffered->sanitizeToolArgs(JSON.parse, proxy_ strip, Read limit/offset clamp+pages PDF check)->input_json_delta then content_block_stop, finishReason, message_delta stop_reason=fromOpenAIFinish(claude)+usage ref, message_stop; V8 error fidelity incl '.for is not iterable' destructure label; Map state via $map+$set SameValueZero; array/Map/Set/Date state + wire-unencodable args delegate to .orig, revive() markers) | behavioral-spec/04-core-engine/openai-to-claude-response | local | yes | diff 333/333 (50 throws) + 106 manual + 20000 fuzz parity; gate all pass except size 9.4x (shared JS-semantics toolkit); openai-to-claude-response-tools/openai-to-claude-tools-no-type/bugs-toClaude-context/claude-claude-stream-decloak/openai-thinking-display 40+4xfail (openai-to-claude.test.js failure is catalogued known-fail, original fails identically) | RUST_PASS |
