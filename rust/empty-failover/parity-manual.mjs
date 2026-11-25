// Manual parity: original open-sse/services/emptyFailover.js vs rust/empty-failover.
// Run: node parity-manual.mjs   (from rust/empty-failover)
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const orig = await import('../../js/9router/open-sse/services/emptyFailover.js')
const rust = require('./index.cjs')

const canon = v => JSON.stringify(v, (k, x) => x === undefined ? { $u: 1 } : typeof x === 'number' && !Number.isFinite(x) ? String(x) : x)
const strip = s => s?.replace(/^[A-Za-z]+:/, '').replace(/^TypeError: /, '')

let pass = 0, fail = 0
const fails = []
function check(name, args) {
  let o, r, oErr, rErr
  try { o = orig[name](...args.map(a => structuredClone(a))) } catch (e) { oErr = `${e?.constructor?.name}:${e?.message}` }
  try { r = rust[name](...args.map(a => structuredClone(a))) } catch (e) { rErr = `${e?.constructor?.name}:${e?.message}` }
  const ok = (oErr !== undefined) === (rErr !== undefined) &&
    (oErr !== undefined ? strip(oErr) === strip(rErr) : canon(o) === canon(r))
  if (ok) pass++
  else { fail++; if (fails.length < 30) fails.push({ name, args: JSON.stringify(args).slice(0, 300), o: String(oErr ?? o).slice(0, 250), r: String(rErr ?? r).slice(0, 250) }) }
}

// ---- deltaHasClientContent ----
const deltas = [
  null, undefined, 0, '', 'str', true, [], {},
  { content: 'hi' }, { content: '' }, { content: [] }, { content: [{}] },
  { content: 5 }, { tool_calls: [{}] }, { tool_calls: [] }, { tool_calls: 'x' },
  { output_text: 'ot' }, { output_text: '' }, { output_text: 3 },
  { role: 'assistant' }, { reasoning_content: 'think' }, { content: 'x', tool_calls: [{}] },
  { content: ['part'] }, { content: null },
]
for (const d of deltas) check('deltaHasClientContent', [d])

// ---- inspectSSELine ----
const lines = [
  '', ' ', 'data:', 'data: ', 'data: [DONE]', 'data:[DONE]', '  data: {"a":1}',
  'event: x', 'data: not-json', 'data: {"choices":[]}',
  'data: {"choices":[{"delta":{"content":"hi"}}]}',
  'data: {"choices":[{"delta":{"role":"assistant"}}]}',
  'data: {"choices":[{"delta":{"tool_calls":[{}]}}]}',
  'data: {"choices":[{"delta":{"content":""},"finish_reason":"stop"}]}',
  'data: {"choices":[{"message":{"content":"m"},"finish_reason":"length"}]}',
  'data: {"choices":[null]}',
  'data: {"choices":[5]}',
  'data: {"choices":["ab"]}',
  'data: {"choices":{}}',
  'data: {"choices":"xy"}',
  'data: {"choices":5}',
  'data: {"type":"response.output_text.delta","delta":"hello"}',
  'data: {"type":"response.output_text.delta","delta":""}',
  'data: {"type":"response.output_text.done","text":"done"}',
  'data: {"type":"response.function_call_arguments.delta","delta":"{}"}',
  'data: {"type":"response.output_item.added","item":{"type":"function_call"}}',
  'data: {"type":"response.output_item.done","item":{"type":"message"}}',
  'data: {"type":"response.output_item.done","item":null}',
  'data: {"type":"response.completed","response":{}}',
  'data: {"type":"response.incomplete","response":{"incomplete_details":{"reason":"max_output_tokens"}}}',
  'data: {"type":"response.incomplete","response":{"incomplete_details":{"reason":"content_filter"}}}',
  'data: {"type":"response.incomplete","response":{}}',
  'data: {"type":"response.incomplete","response":{"incomplete_details":null}}',
  'data: {"type":"response.failed","response":{}}',
  'data: {"type":"response.unknown"}',
  'data: {"type":"content_block_delta","delta":{"type":"text_delta","text":"hi"}}',
  'data: {"type":"content_block_delta","delta":{"type":"text_delta","text":""}}',
  'data: {"type":"content_block_delta","delta":{"type":"input_json_delta","partial_json":"{}"}}',
  'data: {"type":"content_block_delta","delta":{"type":"thinking_delta","thinking":"t"}}',
  'data: {"type":"content_block_delta"}',
  'data: {"type":"content_block_delta","delta":null}',
  'data: {"type":"content_block_delta","delta":5}',
  'data: {"type":"content_block_start","content_block":{"type":"tool_use"}}',
  'data: {"type":"content_block_start","content_block":{"type":"text","text":"hi"}}',
  'data: {"type":"content_block_start","content_block":{"type":"text","text":""}}',
  'data: {"type":"content_block_start","content_block":{"type":"image"}}',
  'data: {"type":"message_delta","delta":{"stop_reason":"end_turn"}}',
  'data: {"type":"message_delta","delta":{"stop_reason":"max_tokens"}}',
  'data: {"type":"message_delta","delta":{"stop_reason":"tool_use"}}',
  'data: {"type":"message_delta","delta":{"stop_reason":"refusal"}}',
  'data: {"type":"message_delta","delta":{"stop_reason":"weird"}}',
  'data: {"type":"message_delta","delta":{"stop_reason":""}}',
  'data: {"type":"message_delta","delta":null}',
  'data: {"type":"message_delta"}',
  'data: {"type":"other.claude"}',
  'data: 5', 'data: "str"', 'data: true', 'data: null', 'data: [1,2]',
  'data: {"done":true,"type":"response.completed"}',
  'data: {"done":false,"choices":[{"delta":{"content":"x"}}]}',
  'data: {"type":"x","choices":[{"delta":{"content":"c"}}]}',
  'data: {"type":"response.completed","choices":[{"delta":{"content":"c"}}]}',
]
for (const l of lines) check('inspectSSELine', [l])
for (const l of [null, undefined, 5, {}, []]) check('inspectSSELine', [l])

// ---- scanSSEBuffer ----
const sseTexts = [
  '', 'data: [DONE]\n', 'data: {"choices":[{"delta":{"content":"hi"}}]}\npartial',
  'data: {"choices":[{"delta":{"role":"a"}}]}\ndata: {"choices":[{"finish_reason":"stop"}]}\nfrag',
  'line1\nline2\nline3', 'data: {"type":"response.completed"}\nrest',
  'data: {"choices":[{"delta":{"content":"x"}}]}\ndata: {"choices":[{"finish_reason":"content_filter"}]}\n',
  '\r\ndata: {"choices":[{"delta":{"content":"x"}}]}\r\n',
]
const states = [
  undefined, null, {}, { sawContent: false, finishReason: null },
  { sawContent: true, finishReason: 'stop' }, { sawContent: false, finishReason: 'length', extra: 1 },
  5, 'str', true, [],
]
for (const t of sseTexts) {
  for (const s of states) check('scanSSEBuffer', [t, s])
}
for (const t of sseTexts) check('scanSSEBuffer', [t])
for (const t of [null, undefined, 5, {}]) check('scanSSEBuffer', [t, {}])

// ---- isNoRetryFinish ----
for (const f of ['content_filter', 'CONTENT_FILTER', 'Content_Filter', 'stop', 'length', '', null, undefined, 0, false, 5, {}, [], 'content_filterx', ' content_filter ']) {
  check('isNoRetryFinish', [f])
}

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails) console.log(JSON.stringify(f))
process.exit(fail ? 1 : 0)
