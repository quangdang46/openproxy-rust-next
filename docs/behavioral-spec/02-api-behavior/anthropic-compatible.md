# Anthropic-Compatible Endpoints

Covers `POST /v1/messages` and `POST /v1/messages/count_tokens`.

## API-ANT-01 — `POST /v1/messages`

- **Description:** Anthropic Messages API entry point. Reuses the entire
  `handleChat` pipeline; the source format is pinned to `claude` by URL,
  not by body sniffing.
- **Source:** `reference/9router/src/app/api/v1/messages/route.js`
  (POST lines ~30–36 → `handleChat`; OPTIONS lines 22–27); format pinning
  in `open-sse/translator/formats.js::detectFormatByEndpoint` lines 26–27
  (`pathname.includes("/v1/messages") → FORMATS.CLAUDE`); consumed at
  `open-sse/handlers/chatCore.js:345` via `sourceFormatOverride`.
- **Trigger:** `POST /v1/messages` (Claude Code, Anthropic SDKs).
- **Inputs:** Anthropic JSON body (`model`, `messages` with typed content
  blocks, `system`, `tools`, `max_tokens`, `stream`, `thinking`,
  `anthropic-beta` header etc.).
- **Processing:** identical to API-OC-01 from JSON parse onward — the
  only differences are (a) `sourceFormatOverride = "claude"` forces the
  translator source format regardless of body heuristics, (b) Claude
  passthrough for native claude-cli/claude-code clients
  (`isNativePassthrough`, chatCore.js:177–178, 199–215), (c) Claude
  cache anchoring `anchorClaudeCache` on passthrough (chatCore.js:335),
  (d) `normalizeClaudePassthrough` rewrites newer beta shapes
  (chatCore.js:215).
- **Outputs:**
  - Streaming: Anthropic SSE event sequence (`message_start`,
    `content_block_*`, `message_delta`, `message_stop`) translated from
    the provider stream; error mid-stream uses `event: error` +
    `{"type":"error","error":{…}}` with **no** `[DONE]` sentinel
    (see API-SSE-04, `streamHelpers.js` via openproxy chat.rs:5646–5650
    comment; 9router equivalent in `open-sse/utils/stream.js` `formatSSE`
    CLAUDE branch — file not fully read, PARTIAL).
  - Non-streaming: Anthropic `message` object
    (`{"type":"message","role":"assistant","content":[…],"usage":{…}}`)
    — produced either by Claude response translation
    (`nonStreamingHandler.js` CLAUDE branch handles provider→OpenAI;
    the OpenAI→Claude client direction goes through
    `translateNonStreamingResponse`/translator) or passthrough.
- **Side effects:** same as chat (usage logs, locks, refresh).
- **Dependencies:** `open-sse/translator/formats/claude.js`,
  `translator/concerns/*`, `utils/claudeCloaking.js` (tool-name
  cloak/decloak), `utils/opencodeFingerprint.js`.
- **Error cases:** same family as API-OC-01; error body for non-stream
  failures is the OpenAI-shaped `{"error":{message,type,code}}` even on
  `/v1/messages` (error.js is format-agnostic — PARTIAL: verify whether
  Claude clients ever see Anthropic-shaped pre-flight errors; evidence
  suggests they do NOT, since `errorResponse` is used uniformly).
- **Edge cases:**
  - `[1m]` context marker stripped before resolution (chat.js:55–59).
  - `anthropic-beta` header forwarded upstream untouched.
  - Claude-format request to `/v1/chat/completions` is also detected as
    claude by `detectFormat` heuristics — endpoint override only applies
    to `/v1/messages` and `/v1/responses`.
- **Test evidence:** `tests/unit/anthropic-gateway-passthrough.test.js`,
  `claude-*.test.js` (many), `translator` golden tests → PARTIAL
  (translator-level, not route-level).
- **OpenProxy comparison:** `src/server/api/mod.rs:131–141` mounts
  `/v1/messages` (+ `/v1/v1/messages`) → `chat::chat_completions` with
  format detection; `compat.rs` handles count_tokens. Claude passthrough
  and `anchorClaudeCache` equivalents claimed in parity docs — PARTIAL.
- **Rust migration requirements:** preserve endpoint-forced format,
  passthrough detection (`user-agent`/headers/body heuristics in
  `clientDetector.js`), SSE `event:` framing, and error-body shape.
- **Verification status:** VERIFIED for routing/format pinning; PARTIAL
  for Claude SSE event details (translator files not exhaustively read).
- **Unresolved questions:** exact Anthropic error envelope on pre-flight
  failures (appears OpenAI-shaped — confirm with a live probe or deeper
  translator read); whether `anthropic-version` header is validated
  (no evidence of validation → likely ignored).

## API-ANT-02 — `POST /v1/messages/count_tokens`

- **Description:** Mock token counter — **no provider call**. Estimates
  input tokens as `ceil(totalChars / 4)` over `system`, `tools`, and every
  message content block.
- **Source:** `reference/9router/src/app/api/v1/messages/count_tokens/route.js`
  (whole file, ~94 lines).
- **Trigger:** `POST /v1/messages/count_tokens`.
- **Inputs:** JSON body `{ system?, tools?, messages? }`.
- **Processing:**
  - `request.json()` failure → 400 `{"error":"Invalid JSON body"}` with
    `Content-Type: application/json` + CORS headers
    (`Access-Control-Allow-Origin:*`, `Allow-Methods: POST, OPTIONS`,
    `Allow-Headers:*`).
  - `estimateAnthropicInputTokens(body)`: sums `countValueChars(system)`
    + `countValueChars(tools)` + per-message `countMessageChars`.
    - strings → length; numbers/booleans → `String(v).length`;
      arrays → recursive sum; objects → sum of `key.length +
      countValueChars(value)` over entries.
    - message content: string → length; array → per-block
      `countContentBlockChars`; `text`→text len; `tool_use`→
      `name+input` lens; `tool_result`→content len; `thinking`→thinking
      len; other block types → whole-block `countValueChars`.
  - Returns `Math.ceil(totalChars / 4)`.
- **Outputs:** 200 `{"input_tokens": <int>}` JSON + CORS headers.
- **Side effects:** none (pure function; no auth check at all — NOTE: no
  `requireApiKey` enforcement on this route).
- **Dependencies:** none.
- **Error cases:** invalid JSON → 400 only. Missing fields → treated as
  empty (no error).
- **Edge cases:** `messages` non-array → ignored; non-object messages →
  0; nested objects counted by key+value chars (so JSON syntax overhead
  is partially counted).
- **Test evidence:** `tests/unit/count-tokens.test.js` → VERIFIED.
- **OpenProxy comparison:** `compat.rs::count_tokens` mounted at
  mod.rs:143–152 (three path variants) → PARTIAL (formula parity
  claimed; verify `compat.rs` implements same char-count rules).
- **Rust migration requirements:** replicate the exact char-counting
  rules (object keys count, `tool_use` counts name+input, etc.) and the
  `/4` ceiling; no auth.
- **Verification status:** VERIFIED.
- **Unresolved questions:** whether OpenProxy's port matches the object
  key-counting rule exactly.
