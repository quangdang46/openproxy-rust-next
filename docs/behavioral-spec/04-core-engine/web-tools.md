# `open-sse/translator/webTools.js` — web-cookie tool-call translation (full port)

Source: `js/9router/open-sse/translator/webTools.js` (572 lines, 10 exports).
Port: `rust/web-tools` (`webtools-rs` N-API crate).
Adapter: `webTools.js` delegates the 9 pure exports to
`rust/web-tools/index.cjs`; `getToolNonce` stays in JS (see below).
Original kept at `open-sse/translator/.webTools.orig.js`; the deterministic
recording/parity oracle is `rust/web-tools/oracle.mjs` (a copy of the
original consuming a trailing `entropy` arg).

Consumers: `open-sse/executors/chatgpt-web/{adapter,chatHttp}.js`,
`open-sse/executors/chatgptWebTools.js`, `open-sse/executors/gemini-web.js`,
`open-sse/translator/deepseekWebTools.js`,
`open-sse/translator/deepseekWebToolBinding.js` (the latter two also import
`getToolNonce` — re-exported unchanged so the shared WeakMap nonce stays
consistent).

Web-cookie providers accept only a plain prompt string with no native
function calling. This module (a) serializes the OpenAI `tools` array into a
system-prompt `<tool>{...}</tool>` contract, and (b) parses upstream tool
text back into OpenAI `tool_calls`. All strings are handled as UTF-16 code
units; JSON semantics follow `JSON.parse`/`JSON.stringify` including lone
surrogates, `Infinity`, and unpaired `undefined`.

## Exports

| Export | Behavior | Status |
|---|---|---|
| `getRequestedToolNames(tools)` | `tools` record `.tools` (or the arg itself when it is the array?) — returns deduplicated requested tool names; non-arrays → `[]`. | **Ported** |
| `resolveRequestedToolName(emitted, requestedTools)` | Empty `requestedTools` (`.length === 0`) → `emitted`. Otherwise scores each requested tool's `original` name against `emitted` (normalize + case + Levenshtein) and returns the best `.original` when it beats the runner-up; ties/ambiguous → `emitted`. Nullish `requestedTools` throws the `length` read TypeError; nullish elements throw on `.original`/`.normalized` reads. | **Ported** |
| `parseLooseJsonObject(raw)` | Lenient JSON-object parser: strips code fences, converts single-quoted strings, Python literals (`True`/`False`/`None`), trailing commas; returns the object or `null`. | **Ported** |
| `stripRanges(text, ranges)` | Removes `{start,end}` ranges line-aware: expands to whole lines when the line is otherwise blank, collapses `\n{3,}`→`\n\n`, trims. `[...ranges]` spread runs before any `content` access; `.sort((a,b)=>b.start-a.start)` runs before the loop for **every** content type — `undefined` elements never reach the comparator (appended at end per spec), comparator reads `b.start` before `a.start`, BigInt mixes throw, NaN→+0. Non-string content reproduces V8 member-access/argument-eval error order (`lastIndexOf`/`indexOf`/`slice`/`trim`/`replace` TypeErrors). | **Ported** |
| `toArgumentsString(value)` | `undefined`→`"{}"`; string→`parseLooseJsonObject` then `JSON.stringify` (or raw string when unparseable); else `JSON.stringify` with `"{}"` on throw (BigInt/circular). Typed arrays/Buffer serialize as `{"0":b,…}` / `{"type":"Buffer","data":[…]}`. | **Ported** |
| `serializeToolsToPrompt(tools)` | Non-array/empty → `""`; `getToolNonce(tools)` empty → `""`. Emits the `<tool>` contract block with the per-request `_nonce` binding instruction. | **Ported** (nonce via entropy) |
| `parseToolCallsFromText(text, idSeed="call", requestedTools)` | DSML-normalizes `<｜DSML｜invoke>`/`｜DSML｜` blocks to `<tool>`; non-string or no `<tool`/`<tool_call` → `{content: text ?? "", toolCalls: null}`. Extracts `<tool>`/`<tool_call name=…>` candidates (unterminated `<tool_call ` cannot scan to EOF — quadratic guard), strips fenced/prose JSON via `stripRanges`, parses each body; `_nonce` mismatch (present but wrong) rejects the call, missing `_nonce` tolerated; fuzzy name resolution via `resolveRequestedToolName`; ids `${idSeed}_${counter}`; returns `{content, toolCalls}` with blocks stripped. | **Ported** (nonce via entropy) |
| `prepareToolMessages(bodyObj, messages)` | `bodyObj.tools` non-array/empty → `{hasTools:false,…}` passthrough. Else serializes the contract, appends a one-line reminder to the last `user` message (string concat or `{type:"text"}` part push), pushes `{role:"system",content:toolPrompt}`; `{hasTools:true, requestedTools, effectiveMessages}`. | **Ported** (nonce via entropy) |
| `buildToolAwareResult(rawContent, requestedTools, idSeed="call")` | `parseToolCallsFromText(rawContent, \`${idSeed}-${Date.now()}\`, requestedTools)` → `{content, toolCalls, finishReason: toolCalls ? "tool_calls" : "stop"}`. | **Ported** (nonce + `now` via entropy) |
| `getToolNonce(tools)` | **JS-only.** WeakMap keyed on the `tools[]` array identity + `Math.random().toString(36)` nonce; non-array/empty → `""`. Cannot cross the JSON wire (identity + randomness). | **JS** (re-exported by the adapter) |

## Entropy injection (port-specific, not JS behavior)

The four entropy-consuming exports take a trailing optional
`{"nonce": <string>, "now": <epoch ms>}` argument. The JS adapter
(`webTools.js`) computes `nonce = getToolNonce(<the same tools arg the
original used>)` and `now = Date.now()`. Absent/invalid entropy degrades
gracefully: a missing or non-string `nonce` reads as `""` (the nonce check
is skipped, matching `getToolNonce` returning `""` for unusable tools),
and a missing/non-finite `now` falls back to the system clock — the
adapter always supplies both, and recorded cases pin them.

- `serializeToolsToPrompt` / `parseToolCallsFromText` /
  `prepareToolMessages` / `buildToolAwareResult` consume `nonce`
  (via the same `tools[]`/`requestedTools`/`bodyObj.tools` reference the
  original passed to `getToolNonce`).
- `buildToolAwareResult` consumes `now` for the `${idSeed}-${Date.now()}`
  id seed.

## Evidence

- `rust-anything diff`: **178/178** recorded cases match (11 throws).
- `rust/web-tools/parity-manual.mjs`: **1566 pass / 0 fail** (replays
  `inputs.jsonl` + marker/exotic matrices; entropy pinned through
  `oracle.getToolNonce` mirroring the adapter contract).
- `rust/web-tools/fuzz-parity.mjs`: **20000 pass / 0 fail**.
- `rust-anything gate`: all pass except `size` (2246 Rust lines vs 457 JS —
  accepted JS-semantics engine: UTF-16 strings, hand-rolled JSON parser,
  V8 coercion/error-order emulation; same class as `nous`).
- Consumer suites: `deepseek-claude-tools`, `perplexity-web`,
  `web-cookie-validation`, `tinyfish-web-provider`, `muse-json-cookies`,
  `ollama-web-fetch-provider`, `web-fetch-formats` — **84/84 pass**;
  adapter smoke test confirms nonce roundtrip (correct nonce →
  `tool_calls`, wrong nonce → rejected).

## Known wire limits (documented, unreachable by real callers)

- Callable `toString`/`valueOf`/`Symbol.toPrimitive` cannot cross the wire
  (binary wire encodes plain objects/arrays/primitives only; JSON path
  sees data properties).
- `getToolNonce`'s WeakMap identity and `Math.random` are resolved JS-side.
- Sparse-array holes in `ranges` cannot be distinguished from `null` on the
  wire (JSON has no holes).
