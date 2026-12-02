# openai-to-commandcode — behavioral spec

Source: `js/9router/open-sse/translator/request/openai-to-commandcode.js`
(260 lines).
Port: `rust/openai-to-commandcode` (RUST_PASS).
Registers OPENAI → COMMANDCODE (`reqFn` slot).

## Contract

`openaiToCommandCodeRequest(model, body, stream, credentials)` → result
object `{threadId, memory:null, taste:null, skills:null,
permissionMode:"standard", config:{…}, params:{…}}`.

The staged oracle/port contract adds a trailing `entropy` argument
`{now, uuid, cwd, platform}` replacing the JS-side nondeterminism and
non-portable env reads:

- `entropy.now` → `new Date()` ms epoch for `config.date`
  (`toISOString().slice(0,10)`).
- `entropy.uuid` → `randomUUID()` fallback inside
  `toCommandCodeSessionUuid` when `credentials?._clientSessionId` is
  falsy.
- `entropy.cwd` → `process.cwd()` for `config.workingDir`.
- `entropy.platform` → `process.platform` for `config.environment`.

The JS adapter supplies `{now: Date.now(), uuid: randomUUID(),
cwd: process.cwd(), platform: process.platform}`; record/diff run under
different temp cwds, so env reads MUST be injected (verified: real
`process.cwd()` diverges between record and diff sandboxes).

Deps inlined: `flattenText`, `toNativeImageBlock`, `toContentBlocks`,
`safeParseJson`, `convertMessages` (incl. internal `toolCallIdToName`
Map), `convertTools`, `toCommandCodeSessionUuid` (sha256→UUID shape),
`parseDataUri`/`encodeDataUri`, `ROLE`/`OPENAI_BLOCK`/`CLAUDE_BLOCK`
constants, `COMMAND_CODE_MAX_TOKENS=64000`.

## Behavior

1. `convertMessages(body.messages)` runs FIRST — `body` null/undefined
   throws `TypeError: Cannot read properties of null/undefined (reading
   'messages')`. `messages` default `[]` applies only for `undefined`;
   `null`/non-iterable throws `TypeError: messages is not iterable`
   (strings DO iterate — each char becomes an empty user message).
2. **Pass 1** builds `toolCallIdToName`: for each `m` where
   `m?.role === "assistant"` && `Array.isArray(m.tool_calls)`, per `tc`:
   `name = tc?.function?.name || tc?.name`; `tc?.id && name` →
   `Map.set(tc.id, name)` (last wins; internal map — wire loses object
   identity, port compares by value ≈ SameValueZero).
3. **Pass 2** per message (`if (!m) continue` — falsy skipped):
   - `system`: `flattenText(m.content)` truthy → `systemTexts.push`;
     result joined `"\n\n"` → `params.system` only when truthy.
   - `tool`: `value` = string content or `flattenText`; `isError =
     Boolean(m.is_error || m.status === "error")`; `toolName = m.name ||
     (m.tool_call_id ? map.get(m.tool_call_id) : null) || "unknown"`;
     pushes `{role:"tool", content:[{type:"tool-result",
     toolCallId: m.tool_call_id || "", toolName, output:{type:
     isError?"error-text":"text", value}}]}`.
   - `assistant`: optional `reasoning` block when
     `(m.reasoning_content || m.thought || m.reasoning)` is a string with
     non-empty `trim()` (`text` = raw untrimmed); text via
     `flattenText` when truthy; `tool_calls` array → per `tc`:
     `fn = tc.function || {}` (**tc null throws** reading `'function'`),
     `name = fn.name || tc.name || ""`, `input =
     safeParseJson(fn.arguments ?? tc.input)`; empty blocks →
     `[{type:"text",text:""}]`.
   - anything else (incl. `developer`, primitives): `{role:"user",
     content: toContentBlocks(m.content)}` — role FORCED to `"user"`.
4. `flattenText`: null→`""`; string→itself; array→string parts +
   `p.text`-string parts joined `"\n"`; else `String(content)`.
5. `toContentBlocks`: null→`[{type:"text",text:""}]`; string→text
   block; array→per part: string→text; object→`type==="text"` &&
   `typeof text==="string"`→text, else `toNativeImageBlock` hit→image,
   else `text`-string→text, else dropped; empty→`[{text:""}]`; other→
   `String(content)`.
6. `toNativeImageBlock`: `type==="image_url"`→`image_url` string or
   `?.url` → `parseDataUri` (regex `^data:([^;]+);base64,([\s\S]+)$` —
   mime = up to FIRST `;` must be non-empty + `;base64,` + non-empty
   payload) → `{type:"image", image: encodeDataUri(mime,b64),
   mimeType, mediaType}`; `type==="image"`(OPENAI/CLAUDE same value)→
   `image` string `startsWith("data:")`→parsed mime fallback
   `part.mimeType || parsed?.mimeType || "image/png"` (image kept RAW),
   else `source?.type==="base64"` && `typeof source.data==="string"`→
   `encodeDataUri(source.media_type || "image/png", data)`; else null.
7. `safeParseJson`: null→`{}`; non-string→itself; string→trim→empty→`{}`;
   `JSON.parse`→object (arrays count)→itself, primitive→`{value:p}`;
   throw→`{raw: s}` (**untrimmed** original). Faithful `JSON.parse`
   (`1e999`→Infinity etc. via toolkit).
8. `params` literal order: `model, messages, stream
   (stream !== false — only literal false→false), max_tokens
   (body.max_tokens ?? body.max_output_tokens ?? 64000 — `??` keeps 0/""),
   temperature (?? 0.3)`; then `system` (truthy), `tools`
   (convertTools non-undefined), `top_p` (`!= null` — 0/""/false
   INCLUDED), `reasoning_effort` (`reasoning_effort ??
   output_config?.effort ?? (typeof reasoning === "object" ?
   reasoning?.effort : null)` then `effort && typeof === "string"`).
9. `convertTools`: non-array/empty→undefined; per truthy `t`:
   `type==="function" && t.function`→`{name, description,
   input_schema: parameters || {type:"object"}}`; elif `t.name &&
   (input_schema || parameters)`→`{name, description, input_schema:
   input_schema || parameters}`; empty→undefined.
10. `toCommandCodeSessionUuid(sessionId)`: falsy→`entropy.uuid`;
    truthy→`String(sessionId)` UTF-8 → SHA-256 hex →
    `h[0:8]-h[8:12]-4h[13:16]-Vh[17:20]-h[20:32]` where
    `V = ((parseInt(h[16],16)&3)|8).toString(16)` (single hex digit).
11. `config.date`: `new Date(entropy.now).toISOString().slice(0,10)` —
    Date-ctor coercion: number→ms; **bigint→TypeError "Cannot convert a
    BigInt value to a number"**; string→`Date.parse` (port approximates
    as NaN — staged contract supplies ms numbers; non-date strings →
    NaN → RangeError identically); boolean/null→ToNumber; $date→ms;
    other objects→NaN. `!finite || |ms|>8.64e15` → `RangeError:
    Invalid time value`. Year formatting: 0–9999→`%04d`, else sign+6
    digits; `slice(0,10)` taken AFTER full ISO build.
12. Result key order: `threadId, memory, taste, skills,
    permissionMode, config{workingDir,date,environment,structure:[],
    isGitRepo:false,currentBranch:"",mainBranch:"",gitStatus:"",
    recentCommits:[]}, params`.

## Verification

- `diff`: **302/302** recorded cases match (225 throws — edge coverage:
  null body/messages, non-iterables, Invalid-Date entropy, BigInt now).
- `parity-manual`: **52/52** vs staged `oracle.mjs`.
- `fuzz-parity`: **20000/20000** (fuzz caught the `new Date("")`→NaN vs
  ToNumber→0 divergence and BigInt→TypeError — fixed via
  `cc_date_ctor_ms`).
- `gate`: all pass except accepted `size` FAIL (8.8x — shared
  JS-semantics toolkit).
- Consumer tests: `openai-to-commandcode`, `commandcode-headers`,
  `headroom-commandcode`, `agent-client-fixes`,
  `bugs-gemini-cursor-commandcode`, `golden-request`,
  `golden-translator-concerns` — **74 passed, 3 expected-fail**.

## Adapter notes

- `wireSafe` gates bigint/function/symbol and cycles to `.orig` (custom
  `toString`/`valueOf` on e.g. `_clientSessionId` cannot cross the wire).
- Result runs through shared `revive.mjs` (`$undefined` markers on the
  binary-wire path).
