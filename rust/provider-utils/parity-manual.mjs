// Manual parity: original open-sse/services/provider.js vs rust/provider-utils.
// Run from js/9router: node ../rust/provider-utils/parity-manual.mjs
import { createRequire } from 'node:module'
import assert from 'node:assert/strict'

const require = createRequire(import.meta.url)
const orig = require('../../js/9router/open-sse/services/provider.js')
const rust = require('../../rust/provider-utils/index.cjs')

const FNS = [
  'detectFormat',
  'isLastMessageFromUser',
  'hasThinkingConfig',
  'normalizeThinkingConfig',
  'resolveOpenAICompatibleApiType',
  'getTargetFormat',
  'resolveTransport',
]

// Deterministic deep-equal that treats undefined-valued keys like JSON
// (recorded surface is JSON anyway).
const canon = v => JSON.parse(JSON.stringify(v, (k, x) => x === undefined ? { $u: 1 } : x))

let pass = 0, fail = 0
const fails = []
function check(name, args) {
  let o, r, oErr, rErr
  try { o = orig[name](...args.map(a => structuredClone(a))) } catch (e) { oErr = String(e && e.message || e) }
  try { r = rust[name](...args.map(a => structuredClone(a))) } catch (e) { rErr = String(e && e.message || e) }
  const ok = (oErr !== undefined) === (rErr !== undefined) &&
    (oErr !== undefined || JSON.stringify(canon(o)) === JSON.stringify(canon(r)))
  if (ok) pass++
  else { fail++; if (fails.length < 30) fails.push({ name, args, o: oErr ?? o, r: rErr ?? r }) }
}

const bodies = [
  {},
  null, undefined, 5, 'str', true, [],
  { input: [{ role: 'user' }] },
  { input: 'text', messages: [] },
  { input: 'x' },
  { request: { contents: [1] }, userAgent: 'antigravity' },
  { request: { contents: [1] }, userAgent: 'other' },
  { contents: [{ parts: [] }], model: 'gemini-2.5' },
  { contents: 'notarray' },
  { stream_options: {} },
  { response_format: { type: 'json' } },
  { logprobs: 5 }, { top_logprobs: 0 }, { n: 1 },
  { presence_penalty: 0 }, { frequency_penalty: 0 },
  { logit_bias: {} }, { user: 'u' },
  { logprobs: null }, { n: null },
  { messages: [] },
  { messages: [{ role: 'user', content: 'hi' }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], system: 'sys' },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], anthropic_version: 'x' },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], model: 'claude-3' },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], model: 'anthropic/claude-3' },
  { messages: [{ role: 'user', content: [{ type: 'image', source: { type: 'base64' } }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'image', source: { type: 'url' } }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'image_url', image_url: { url: 'x' } }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'image_url', image_url: {} }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'tool_use', name: 't' }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'tool_result' }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'image', source: { type: 'base64' } }, { type: 'image_url', image_url: { url: 'x' } }] }], model: 'm' },
  { messages: [{ role: 'user', content: [null] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'text' }] }], model: 5 },
  { messages: [{ role: 'user', content: [{ type: 'text' }] }], model: {} },
  { messages: [{ role: 'user', content: [{ type: 'text' }] }], model: ['a', '/'] },
  { messages: [{ role: 'user', content: [{ type: 'text' }] }], model: null },
  { messages: [null] },
  { messages: [5] },
  { messages: [{ content: [{ type: 'text' }] }], system: null },
  { messages: [{ content: [{ type: 'text' }] }] },
  { messages: [{ content: 'str' }], anthropic_version: 1 },
  { messages: 'str' },
  { messages: { length: 1, 0: { role: 'user' } } },
  { messages: { length: 0 } },
  { messages: { length: 'x' } },
  { system: 's' },
  { anthropic_version: 'v' },
  { model: 'x', messages: [{ role: 'assistant', content: [{ type: 'text' }] }] },
]

for (const b of bodies) {
  for (const fn of ['detectFormat', 'isLastMessageFromUser', 'hasThinkingConfig', 'normalizeThinkingConfig']) {
    check(fn, [b])
  }
}

// isLastMessageFromUser / normalizeThinkingConfig message-shape cases
const msgCases = [
  { messages: [{ role: 'user' }] },
  { messages: [{ role: 'assistant' }] },
  { messages: [{ role: 'tool' }] },
  { messages: [{ role: 'user' }, { role: 'assistant' }] },
  { messages: [{ role: 'user' }, { role: 'user' }] },
  { messages: [{ role: 'user' }, {}] },
  { messages: [{}, { role: 'user' }] },
  { messages: [null, { role: 'user' }] },
  { messages: 'abc' },
  { messages: 5 },
  { messages: true },
  { messages: { length: 2, 0: { role: 'x' }, 1: { role: 'user' } } },
  { messages: { length: 1, 0: { role: 'user' } } },
  { messages: { length: '2', 0: {}, 1: { role: 'user' } } },
  { messages: { length: 1.5, 0: { role: 'user' } } },
  { messages: [] },
  { contents: [{ role: 'user' }] },
  { messages: [], contents: [{ role: 'model' }] },
  { messages: null, contents: [{ role: 'user' }] },
  { messages: 0, contents: 'x' },
  { thinking: { type: 'enabled' }, messages: [{ role: 'assistant' }] },
  { thinking: { type: 'enabled' }, messages: [{ role: 'tool' }] },
  { thinking: { type: 'enabled' }, messages: [{ role: 'user' }] },
  { thinking: { type: 'enabled' }, messages: [{ role: 'assistant' }], extra: 1 },
  { reasoning_effort: 'low' },
  { thinking: { type: 'disabled' } },
  { thinking: null },
  { thinking: 5 },
]
for (const b of msgCases) {
  for (const fn of ['isLastMessageFromUser', 'hasThinkingConfig', 'normalizeThinkingConfig']) {
    check(fn, [b])
  }
}

// two-arg functions
const providers = [
  'openai', 'anthropic', 'gemini', 'kiro', 'deepseek', 'glm', 'kimi',
  'openai-compatible-foo', 'openai-compatible-foo-responses',
  'anthropic-compatible-bar', 'nonexistent', '__proto__', 'constructor',
  'toString', 5, null, undefined, {}, ['a'], 'OPENAI', 'OpenAI-Compatible-x',
]
const creds = [
  {}, null, undefined,
  { providerSpecificData: { apiType: 'chat' } },
  { providerSpecificData: { apiType: 'responses' } },
  { providerSpecificData: { apiType: 'other' } },
  { providerSpecificData: null },
  { providerSpecificData: 5 },
  'str', 5,
]
for (const p of providers) {
  for (const c of creds) {
    check('resolveOpenAICompatibleApiType', [p, c])
    check('getTargetFormat', [p, c])
  }
  for (const sf of ['openai', 'claude', 'gemini', 'kiro', 'openai-responses', undefined, null, 5]) {
    check('resolveTransport', [p, sf])
  }
}

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails) console.log(JSON.stringify(f))
process.exit(fail ? 1 : 0)
