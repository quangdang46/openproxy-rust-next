# openai-to-cursor-request — behavioral spec

Source: `js/9router/open-sse/translator/request/openai-to-cursor.js` (185 lines).
Port: `rust/openai-to-cursor-request` (RUST_PASS).
Registers OPENAI → CURSOR (`reqFn` slot; response translator `null`).

## Contract

`openaiToCursorRequest(model, body, stream, credentials)` → fresh result
object `{...rest, messages, max_tokens: 32000}`. **Pure** — no state, no
mutation, no entropy; `model`/`stream`/`credentials` are accepted but
completely unused (same as the original).

Converts OpenAI chat messages to Cursor's ask/agent format. Tool outputs are
emitted as `<tool_result>` XML-ish text blocks inside `role:"user"` messages
(Cursor loops on protobuf tool_results with schema mismatches).

## Behavior

1. `body.messages || []` → `convertMessages`; `null`/`undefined` body throws
   `TypeError: Cannot read properties of null/undefined (reading 'messages')`.
2. **Pass 1** (`for..of messages` — iterable semantics: arrays, strings →
   code points, Map/Set/typed-array markers; plain objects throw
   `TypeError: messages is not iterable`): for `role==="assistant"` msgs,
   `msg.tool_calls` truthy → `for..of` (expr error `msg.tool_calls is not
   iterable`) collecting `rememberToolMeta(tc.id || "",
   tc.function?.name || "tool")`; and `Array.isArray(msg.content)` →
   `tool_use` blocks → `rememberToolMeta(part.id || "", part.name || "tool")`.
   `rememberToolMeta`: falsy id → skip; `name = toolName || "tool"`;
   `map.set(id, {name})`; `normalizeToolCallId(id)` (string → before first
   `\n`, else `""`) non-empty and `!== id` → `map.set(normalized, {name})`.
   Map keys use SameValueZero (any value type, incl. numbers/objects).
3. **Pass 2** (`for i < messages.length` — INDEXED, not for..of):
   - `.length`: arrays/strings(UTF-16 units)/typed arrays real length;
     objects read own `length` prop; Map/Set/etc → undefined → `i < NaN`
     → loop skipped entirely.
   - `messages[i]`: arrays → element; strings → UTF-16 code UNIT (lone
     surrogates preserved); objects → own prop `"i"`; missing → undefined
     (whose `.role` read then throws faithfully).
   - `system` → `{role:"user", content:"[System Instructions]\n" +
     extractContent(msg.content)}`.
   - `tool` → `{role:"user", content: buildToolResultBlock(toolName,
     toolCallId, extractContent(msg.content))}` where `toolCallId =
     msg.tool_call_id || ""`, `toolMeta = map.get(toolCallId) || {}`,
     `toolName = msg.name || toolMeta.name || "tool"`.
   - `user`/`assistant` with `Array.isArray(content)` (user only): scan
     blocks — non-objects skipped; `type==="text"` + string text → push
     `block.text || ""`; `type==="tool_result"` → toolCallId =
     `block.tool_use_id || ""`, `toolMeta = map.get(toolCallId) ||
     map.get(normalizeToolCallId(toolCallId))` (NO `|| {}` — `toolMeta?.name`),
     name `|| "tool"`, content `extractContent(block.content)` →
     buildToolResultBlock. `parts.filter(Boolean).join("\n")` truthy →
     push `{role:"user", content}`; then `continue`.
   - Otherwise `content = extractContent(msg.content)`:
     - assistant + truthy `tool_calls` + `.length > 0` →
       `assistantMsg = {role:"assistant", content: content || "",
       tool_calls: msg.tool_calls.map(tc => { const {index, ...rest} =
       tc || {}; return rest })}` — `.map` exists only on arrays (and typed
       arrays → zero-filled approximation); anything else throws
       `TypeError: msg.tool_calls.map is not a function`. Rest destructuring
       copies own enumerable props minus `index` — string `tc` yields
       `{0:..,1:..}` index keys, primitives yield `{}`.
     - else assistant + `Array.isArray(content)` → `tool_use` blocks →
       `{id: b.id||"", type:"function", function:{name: b.name||"tool",
       arguments: JSON.stringify(b.input || {})}}`, `.filter(tc => tc.id)`;
       non-empty → push with `tool_calls`; else truthy content →
       `{role:"assistant", content}`.
     - else truthy content → `{role: msg.role, content}`.
4. **extractContent**: string → itself; array → filter
   (`part` truthy, `typeof === "object"`, `type === "text"`,
   `typeof text === "string"`) → map `part.text || ""` → `join("")`;
   anything else → `""`.
5. **buildToolResultBlock**: `cleanResult = sanitize(resultText || "")`
   (strip U+0000-U+0008, U+000B, U+000C, U+000E-U+001F, U+007F per UTF-16
   code unit); lines joined `\n`:
   `<tool_result>`, `<tool_name>${escapeXml(toolName || "tool")}</tool_name>`,
   `<tool_call_id>${escapeXml(toolCallId || "")}</tool_call_id>`,
   `<result>${escapeXml(cleanResult)}</result>`, `</tool_result>`.
   escapeXml: `&`→`&amp;`, `<`→`&lt;`, `>`→`&gt;` (single pass ≡ chained
   /g replaces); non-string receiver → `TypeError: text.replace is not a
   function`.
6. **Result**: `{user, metadata, tool_choice, stream_options, system, ...rest}
   = body` — rest keeps ALL other own enumerable props (incl. `messages`,
   `max_tokens` — overwritten by the literal tail); then `messages` and
   `max_tokens: 32000` (`DEFAULT_MIN_TOKENS`). Rest on primitives/arrays/
   strings yields index keys; Map/Set/Date markers yield `{}`.

## Wire/adapter notes

- Internal `toolCallMetaMap` is a `Vec<(Value,Value)>` with SameValueZero
  key equality — never crosses the wire.
- `revive()` on the result for `$undefined` markers (`arguments:
  JSON.stringify(undefined)` → `undefined`, not a string).
- `wireSafe` gate delegates functions/symbols/bigint/circular/proto-less
  objects to `.openai-to-cursor.orig.js` (register stripped; wrapper
  re-registers OPENAI→CURSOR).
