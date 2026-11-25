# `open-sse/services/emptyFailover.js` — empty-stream detection for combo failover

Source: `js/9router/open-sse/services/emptyFailover.js` (220 lines, 6 exports).
Port: `rust/empty-failover` (`emptyfailover-rs` N-API crate).
Adapter: `emptyFailover.js` delegates the 4 sync exports; the two stream
functions stay JS-side (ReadableStream plumbing).

Purpose: detect a streamed completion that finished without usable content so
`handleComboChat` can fall through to the next combo candidate instead of
returning a 200 carrying nothing (e.g. Gemini `MALFORMED_FUNCTION_CALL` aborts).

## Exports

| Export | Behavior |
|---|---|
| `deltaHasClientContent(delta)` | `false` unless `delta` is a truthy object with: `content` non-empty string or non-empty array, `tool_calls` non-empty array, or `output_text` non-empty string. `role`/`reasoning_content` deliberately do NOT count. |
| `inspectSSELine(line)` | `parseSSELine(line.trimStart())`; falsy/`done` → `{content:false, finishReason:null}`. String `type` + non-array `choices` → Claude (`type` not starting `response.`) or Responses (`response.` prefix) event inspection. Otherwise iterate `parsed.choices \|\| []` collecting content/finish. |
| `scanSSEBuffer(text, state = {sawContent:false, finishReason:null})` | `state.pending = text.split("\n").pop()`; each complete line goes through `inspectSSELine`, latching `state.sawContent`/`state.finishReason`. Returns `state` (mutated). |
| `isNoRetryFinish(finishReason)` | falsy → `false`; else `NO_RETRY_EMPTY_FINISH.has(String(finishReason).toLowerCase())`. |
| `peekStreamForContent` | **js_only** — async reader + deadline race; calls ported `scanSSEBuffer` per chunk. |
| `reconstructStream` | **js_only** — ReadableStream replay; no portable logic. |

## Event inspection details

- **Claude** (`inspectClaudeEvent`): `content_block_delta` counts `text_delta`
  non-empty `text` and `input_json_delta` non-empty `partial_json`;
  `content_block_start` counts `tool_use` blocks and non-empty `text` blocks;
  `message_delta` with truthy `delta.stop_reason` → `toOpenAIFinish(stop_reason,
  FORMATS.CLAUDE)` (refusal → content_filter).
- **Responses** (`inspectResponsesEvent`): `output_text.delta` /
  `function_call_arguments.delta` / `custom_tool_call_input.delta` →
  non-empty `delta` string; `output_text.done` → non-empty `text`;
  `output_item.added`/`done` → `item.type ∈ {function_call, custom_tool_call}`;
  `completed` → `stop`; `incomplete` → map `incomplete_details.reason`
  (content_filter→content_filter, max_output_tokens→length) else `incomplete`;
  `failed` → `failed`.
- Chat path: per choice, `choice.delta || choice.message || {}` through
  `deltaHasClientContent`; truthy `choice.finish_reason` overwrites
  `finishReason` (last wins).

## Fidelity details

- **`parseSSELine` inlined** (non-ollama branch only — `format` is always the
  default here): `data:` prefix trim, JSON.parse, `[DONE]` → `{done:true}`.
- **`for (const choice of parsed.choices || [])` iteration**: strings iterate
  UTF-16 code units (`$utf16` markers split astral chars), arrays iterate
  elements, `$map`/`$set`/`$bytes` markers iterate as JS Map/Set/Uint8Array
  would. Other truthy values throw the V8 member-receiver message
  `<desc> is not iterable (cannot read property Symbol(Symbol.iterator))`
  where desc is `object` / `number N` / `boolean B` / `bigint N`.
- **`state` mutation → edits replay**: the port returns `{edits, state}`;
  `scanSSEBufferEdits` emits `{"op":"set","path":[key],"value":…}` in JS
  key-insertion order (`pending` assigned before `sawContent`/`finishReason`
  first-touch). The adapter replays each set inside its own try/catch — a
  primitive `state` throws `Cannot create property 'pending' on <type> '<v>'`
  (null → `Cannot set properties of null (setting 'pending')`) with partial
  edits already applied, matching JS's progressive mutation.
- **`scanSSEBuffer` default state**: explicit `undefined` arg → fresh
  `{sawContent:false, finishReason:null}`; `null`/other falsy non-undefined →
  used as-is (primitive → throw on `state.pending =`).
- **Finish reason last-wins**: later choices with truthy `finish_reason`
  overwrite earlier ones; `null` finish does not clear.

## Evidence

- `parity-manual.mjs`: **200/200** hand cases (all branches + error paths).
- `cases.jsonl`: **357 recorded cases** (164 throws) → diff **357/357**
  through the adapter (stale-fingerprint warning expected — adapter is the
  new module surface; recorded oracle is the original).
- Consumer suite `tests/unit/combo-empty-failover.test.js`: **68/68**.
- `gen-inputs.mjs` reproduces `inputs.jsonl` (219 authored cases; recorder
  expanded to 357).
- fmt / clippy `-D warnings` / `cargo test` clean.
