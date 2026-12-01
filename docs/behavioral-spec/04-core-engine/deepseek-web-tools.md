# `open-sse/translator/deepseekWebTools.js` — DeepSeek-web tool-call dialects (full port)

Source: `js/9router/open-sse/translator/deepseekWebTools.js` (~1300 lines, 6 exports).
Port: `rust/deepseekwebtools-rs` (`deepseekwebtools_rs` N-API crate, `rlib` dep on
`webtools-rs` for the shared canonical parser/helpers).
Adapter: `deepseekWebTools.js` delegates the 3 pure exports to
`rust/deepseekwebtools-rs/index.cjs`; Ajv-bound pieces stay in JS (below).
Original kept at `open-sse/translator/.deepseekWebTools.orig.js`; the staged
recording/parity oracle is `rust/deepseekwebtools-rs/oracle.mjs` (a copy of the
original with `parseFullWidthDsmlCalls`/`finalize*` replaced by staged-contract
stubs so the Rust port's `{stage, rawText, …}` result compares like-for-like).

Consumers: `open-sse/executors/deepseek-web.js`, `open-sse/translator/
deepseekWebToolBinding.js` (imports `getToolNonce` — re-exported unchanged so
the shared WeakMap nonce stays consistent).

DeepSeek-web replies arrive as plain text. This module (a) serializes the
OpenAI `tools` array into a DeepSeek-specific system prompt with a per-request
`_nonce` binding, (b) replays the whole conversation (prior `<tool>` calls +
`role:"tool"` results) into the flat prompt the endpoint accepts, and (c)
parses the reply's tool markup back into OpenAI `tool_calls`. All strings are
UTF-16 code units; the port reproduces V8 `JSON.parse`/`stringify`, regex,
and coercion semantics exactly (see `web-tools.md` for the shared helpers it
reuses via `webtools_rs::port`).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `serializeDeepSeekToolPrompt(tools)` | `getToolNonce(tools)` empty → `""`. Emits the strict `<tool>{json}</tool>` contract block: forbids `<tool:name>`/`<tool_call>`/`<name>`/`<parameter>`/DSML markers/fences, requires the `_nonce` binding, explains the DSML `_nonce` parameter fallback. "Available tools" lines: `- name[: desc]\n  parameters: <json>` where the schema is rebound with `properties._nonce={type:"string",const:nonce}` and `required` deduped + `_nonce`; non-object `parameters` pass through `JSON.stringify` verbatim (`"str"`, `[1,2]`, `true`); nullish → no parameters line. | **Ported** (nonce via entropy) |
| `buildToolConversationPrompt(messages, toolSystemPrompt)` | Flattens the trajectory into one prompt: `system`→systemParts, `user`→`User: …`, `assistant`→text + one `<tool>{"name":…,"arguments":…}</tool>` line per `tool_calls` entry (args stringified when non-string), `tool`→`Tool result (name): …` with name resolved via `tool_call_id`→prior call name else `m.name` else `"tool"`. Image-markdown `![…](…)` stripped; returns `{prompt, hasToolActivity}`-shaped result (see source). | **Ported** |
| `parseDeepSeekToolCalls(text, idSeed="call", requestedTools)` | Staged pipeline (below). Public result `{content, toolCalls}` — recognized-but-empty → `{content:text, toolCalls:null}`. | **Ported** (nonce + forkDsml staged inputs) |
| `getToolNonce(tools)` | WeakMap identity + `Math.random` — **JS-only**, re-exported. | **JS** |
| `hasMalformedDeepSeekToolIntent` / `hasMalformedDeepSeekToolMarkup` | Re-exported unchanged from `deepseekWebToolBinding.js`. | **JS** |

## `parseDeepSeekToolCalls` staged pipeline

The Rust port returns a **staged** object; the JS adapter applies the
Ajv-bound finalize steps. Stage contract (mirrored by `oracle.mjs`):

- `{stage:"none", content, toolCalls:null}` — non-string/empty input
  (`content: text ?? ""` verbatim), or tags present but nothing parsed
  (no canonical fallback — rejected tagged output must not be re-promoted).
- `{stage:"parsed", rawText, content, toolCalls, recognized?}` —
  `finalizeParsedToolCalls` input: fork-DSML result, native-DSML result, or
  the canonical `webTools.parseToolCallsFromText` defer. `rawText` is the
  post-disclaimer/post-normalize text; `content`/`toolCalls`/`recognized`
  copied verbatim (`recognized` omitted when undefined).
- `{stage:"bound", rawText, content, toolCalls}` —
  `finalizeBoundCalls` input: DSML/`<tool>` blocks parsed and nonce-checked.

Pipeline order (evidence: `oracle.mjs` `parseDeepSeekToolCalls`):

1. Non-string or empty → `none`.
2. Strip trailing `This response is AI-generated, for reference only.`
   (case-insensitive, `\s*` both sides).
3. `hasDsmlTags` → `parseDsmlBlocks` (double-pipe `｜｜DSML｜｜` dialect:
   `<… calls>` envelopes, `<… invoke name="…">` + `<… parameter name="…">`
   children, sloppy closes `<… invoke>` without slash, `content=`/`string=`
   attrs). Calls found → used directly; else fall through.
4. `forkDsml` (JS-computed `parseFullWidthDsmlCalls`: single-pipe `|DSML|`
   ASCII + full-width `｜DSML｜` variants with `string=""` attrs, Ajv
   `validateToolArguments`) and `parseNativeDeepSeekCalls` (single-pipe
   `|DSML|`/full-width fork dialect, nonce-bound + schema-validated,
   `salvageLeadingJsonObject`, `normalizeDeepSeekNativeArguments`, WMAdapter
   `▁` tokens, native `<|tool_call_begin|>` tokens). Each claims the turn
   only when `recognized && (toolCalls.length > 0 || !hasTagBlock)` —
   a recognized-but-empty result must not swallow a valid `<tool>` block.
5. `normalizeDeepSeekMarkup` rewrites remaining DSML/`parameter` dialects
   into canonical `<tool>`/`<parameter>` tags.
6. `tokenizeToolTags` + `pairToolBlocks`; only **leaf** blocks (no nested
   block inside) are extracted — a doubled `<tool><tool>…</tool></tool>`
   wrapper yields one call from the inner block.
7. Per leaf block: `tagName` = open suffix `</tool:name>` else `name=`/`id=`
   attr; inner text stripped of DSML-any tags; `extractCall` resolves the
   name (`resolveRequestedToolName`) and arguments (`toArgumentsString`,
   XML `<parameter>`/`<name>`/`<arguments>` children, bare-JSON salvage).
   Nonce check applies **only** to JSON-body blocks carrying an explicit
   `_nonce` — wrong nonce rejects the call; missing `_nonce` tolerated;
   XML/tag-suffix blocks carry no JSON body so no check.
8. DSML calls merge into `found`; document-order sort; ids
   `${idSeed}_${counter}`; `stripRanges` removes accepted blocks + stray
   tool tags + DSML strip ranges; `content` cleanup strips leftover
   `<parameter>`/wrapper tags and collapses `\n{3,}`→`\n\n`, `.trim()`.
9. `found` empty → `none` (content = normalized text, **no** canonical
   fallback).

Canonical defer (step between 5 and 6): when `tokens` is empty and no DSML
calls exist, the port calls `webtools_rs::parse_tool_calls_from_text`
directly (bare JSON / plain `<tool>` behavior identical to shared impl).

## Entropy / staged inputs (port-specific, not JS behavior)

- `entropy = {nonce, now?}` — adapter resolves `getToolNonce(requestedTools)`
  (WeakMap + `Math.random`, cannot cross the wire) and passes it as a
  trailing arg; the port uses `nonce` for `_nonce` binding checks and
  `now` where the original calls `Date.now()`.
- `forkDsml` — `parseFullWidthDsmlCalls` needs Ajv (`validateToolArguments`
  in `deepseekWebToolBinding.js`), which cannot cross the wire. The adapter
  computes it in JS on the disclaimer-stripped text and passes the result
  (`{content, toolCalls, recognized}` or `undefined`) as a staged input;
  the port treats `$undefined` as `recognized:false`.

## Verification

- `rust-anything diff`: **924/924** recorded cases match (57 threw),
  recorded via `record --module oracle.mjs --inputs inputs.jsonl`
  (deterministic staged oracle).
- `parity-manual.mjs`: **513 pass / 0 fail** vs `.deepseekWebTools.orig.js`.
- `fuzz-parity.mjs`: **20000 pass / 0 fail** (seeded PRNG, random
  texts/tools/messages across all dialect markers).
- `rust-anything gate`: **all pass** (fmt, clippy -D warnings, cargo test,
  unsafe comments, lockfile, no unimplemented, size 3372 vs 1308 = 2.6x,
  panics, api, behavior).
- Adapter smoke: nonce roundtrip verified — correct `_nonce` → `tool_calls`,
  wrong nonce → `{content: <original>, toolCalls: null}`.
