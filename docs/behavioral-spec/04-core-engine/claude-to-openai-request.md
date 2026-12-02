# claude-to-openai (request) — behavioral spec

Source: `js/9router/open-sse/translator/request/claude-to-openai.js`
(307 lines).
Port: `rust/claude-to-openai` (RUST_PASS).
Registers CLAUDE → OPENAI (`reqFn` slot).

## Contract

`claudeToOpenAIRequest(model, body, stream, credentials, opts = {})` →
result object `{model, messages, stream, max_tokens?, temperature?,
tools?, tool_choice?, reasoning_effort?, reasoning?}` (keys appended in
that order; `credentials` unused).

Pure function — no state, no entropy, no env reads. The staged
oracle/port contract is the plain 5-arg call; `opts` absent/`undefined`
defaults to `{}` inside the port (the wire reads it as a required Dyn so
an explicit `null` opts — which throws `TypeError: Cannot read
properties of null (reading 'preserveCacheControl')` on the first
preserve-gated read — is NOT collapsed to `{}`; `read_dyn_opt` was
rejected for exactly this reason).

Deps inlined: `adjustMaxTokens` (formats/maxTokens.js — ceiling 64000,
tools<32000 bump, thinking.budget_tokens+1024, `>` ceiling clamp),
`encodeDataUri`, `collapseTextParts` (the **cache_control-aware**
concerns version — NOT the antigravity simplification),
`stripAnthropicBillingHeader`, `fixMissingToolResponsesOpenAI`,
`systemReminderText`, `convertClaudeMessage`, `convertToolChoice`,
`ROLE`/`OPENAI_BLOCK`/`CLAUDE_BLOCK` consts.

## Behavior

Evaluation order inside the original (error order is observable):
`body.max_tokens` (truthy → `result.max_tokens = adjustMaxTokens(body)`)
→ `body.temperature !== undefined` (null IS copied; only `undefined`
skips) → `body.system` → `body.messages` →
`fixMissingToolResponsesOpenAI(result.messages)` → `body.tools` →
`body.tool_choice` (truthy) → `reasoning_effort ??
output_config.effort ?? reasoning.effort` (`!== undefined` chain, null
counts as present) → `body.reasoning !== undefined` (copied raw).
First `body` access is `max_tokens` — `null`/`undefined` body throws
`TypeError: Cannot read properties of null/undefined (reading
'max_tokens')`.

### system

- Truthy `body.system`: array → `map(s => strip(s.text || ""))` —
  `s.text` on `null` element throws — `.filter(Boolean).join("\n")`;
  non-array → `stripAnthropicBillingHeader(system)` (non-string → "").
- `stripAnthropicBillingHeader`: `/^x-anthropic-billing-header:[^\n]*(?:\r?\n)?/i`
  — port scans prefix (ASCII-ci) then to `\n` (`[^\n]` consumes `\r`),
  consumes the `\n`; non-string input → `""`.
- `opts.preserveCacheControl && Array.isArray(system) &&
  system.some(s => s.cache_control)`: builds `systemParts` — per block
  `text = strip(block.text || "")`; truthy text → `{type:"text",
  text, cache_control?}` part; falsy text with truthy `cache_control`
  AND non-empty parts → sets `cache_control` on the LAST part (no new
  part). Result content = parts array if `systemParts.some(s =>
  s.cache_control)` else `parts.map(s => s.text).join("\n")`.
- Push `{role:"system", content}` iff `Array.isArray(content) ?
  content.length > 0 : truthy(content)`.

### messages → convertClaudeMessage

`body.messages` truthy AND `Array.isArray` (non-array truthy skipped
silently); per `msg` (falsy → `null` → skipped):

- `msg.content` normalized FIRST: truthy non-array object → `[content]`
  (**the JS mutates the caller's `msg.content`; the port normalizes
  locally — identical return, input untouched; documented
  approximation**).
- `role === "system"` → `systemReminderText(content)`: array →
  `c?.type === "text"` parts' `c.text || ""` → `filter(Boolean)` →
  `join("\n")`; non-array → `[typeof content === "string" ? content :
  ""]` same pipeline; `!text.trim()` → `""`; else
  `<instructions>\n${text}\n</instructions>` (JS trim incl. FEFF).
  Truthy → `{role:"user", content:text}`; falsy → `null`.
- Other roles → `"user"` for `user`/`tool`, else `"assistant"`.
- String content → `{role, content}`.
- Array content → block loop (`block.type` read throws on `null`
  block):
  - `text` → part `{type:"text", text:block.text}` + `cache_control`
    iff `opts.preserveCacheControl && block.cache_control` (**lazy
    opts read — `null` opts throws only when a text block is
    reached**).
  - `image` → `block.source?.type === "base64"` →
    `{type:"image_url", image_url:{url: encodeDataUri(source.
    media_type, source.data)}}` (both args ToString'd into the data URI).
  - `tool_use` → tool_call `{id, type:"function",
    function:{name, arguments: JSON.stringify(block.input || {})}}` —
    faithful stringify (`1e999`→`1e999`, `undefined`→`undefined`
    marker dropped like JSON.stringify's omission rules via
    js_json_stringify).
  - `tool_result` → `{role:"tool", tool_call_id:block.tool_use_id,
    content}` where content = string→itself; array→image parts
    (`c?.type==="image" && c.source?.type==="base64"` → image_url
    parts) + `textOnly` = `c?.type==="text"` → `c.text` →
    `join("\n")`; `joined || (images.length ? "" :
    JSON.stringify(block.content))`; other truthy non-string →
    `JSON.stringify`; falsy → `""`. If images: also pushes a
    `{type:"text", text:"[Image from tool result " +
    ToString(tool_use_id) + "]"}` part THEN the image parts (order:
    text marker first, then images — appended to `parts` AFTER the
    tool_result entry, not inside it).
  - Unrecognized `type` → skipped.
- Result assembly order: `tool_results.length` → if `parts` non-empty
  → `[...tool_results, {role:"user", content:
  collapseTextParts(parts, opts)}]` (multi-message return) else
  `tool_results`; else `tool_calls` → `{role:"assistant",
  content?: collapseTextParts(parts) (only if parts non-empty),
  tool_calls}`; else `parts` → `{role, content: collapseTextParts}`;
  else `content.length === 0` → `{role, content:""}`; else `null`.
- `collapseTextParts(parts, opts)`: `parts.length===1 &&
  parts[0].type==="text" && !(opts.preserveCacheControl &&
  parts[0].cache_control)` → `parts[0].text` else `parts`.

### fixMissingToolResponsesOpenAI(result.messages)

In-place scan: `role==="assistant" && Array.isArray(tool_calls) &&
tool_calls.length>0` → collect `tc.id` (`tc=null` throws reading
`'id'`; primitives → `undefined`); contiguous following `role==="tool"
&& tool_call_id` truthy replies recorded (SameValueZero set); missing
ids → splice `{role:"tool", tool_call_id:id, content:"[No response
received]"}` at `insertPosition` (after last contiguous tool reply);
`i` continues after inserted block. `tool_call_id` falsy (incl. `""`)
breaks contiguity.

### tools / tool_choice / reasoning

- `body.tools && Array.isArray` → `result.tools = tools.map(t =>
  ({type:"function", function:{name:t.name, description:
  String(t.description || ""), parameters: t.input_schema ||
  {type:"object",properties:{}}}}))` — `t=null` throws reading
  `'name'`; empty array → `tools: []` IS set; non-array truthy → key
  absent.
- `tool_choice` truthy → `convertToolChoice`: falsy→`"auto"`;
  string→passthrough; `{type:"auto"}→"auto"`, `"any"→"required"`,
  `"tool"→{type:"function",function:{name}}`, else `"auto"`.
- `reasoning_effort !== undefined` → `output_config?.effort !==
  undefined` → `reasoning?.effort !== undefined` (first present wins;
  `null` counts).
- `body.reasoning !== undefined` → copied raw.

## Port notes / divergences

- `ct_rel` implements full Abstract Relational Comparison incl.
  ToPrimitive(hint Number): objects → toString (`$date` → valueOf ms),
  then both-strings → code-unit lexicographic, BigInt mixing
  (StringToBigInt SyntaxError path), else numeric. Fuzz caught
  `[-1,1,""] <= "x"` → `"-1,1," <= "x"` lexicographic → true.
- `opts` read lazily exactly where the original reads
  `opts.preserveCacheControl` (system-truthy gate, each text block,
  collapseTextParts) — `null` opts throws only on those paths.
- Wire: opts read as required Dyn (see Contract); all other args Dyn.
- `wireSafe` gates functions/symbols/bigint/custom-prototype objects to
  `.orig`; `revive()` restores `$undefined`/`$num`/`$utf16`/`$map`/`$set`
  markers on wire-path results.

## Verification

- `rust-anything record` → 316 cases (27 threw); `diff` 316/316.
- `parity-manual.mjs` 143/143 vs staged `oracle.mjs`.
- `fuzz-parity.mjs` 20000/20000 (xorshift; caught ToPrimitive gap +
  null-opts wire collapse).
- `gate`: all pass except `size` 7.9x (shared JS-semantics toolkit —
  accepted class).
- Consumer tests: `claude-cache-budget-single-object`,
  `bugs-claudeCode-context`, `bugs-openai-bridge`,
  `claude-refusal-stream`, `claude-thinking-stream-boundaries` 34/34
  (3 expected-fail baseline); `golden-request` + `format-roundtrip`
  12/12.
