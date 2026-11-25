// Generates inputs.jsonl for `rust-anything record`.
// Run: node gen-inputs.mjs > inputs.jsonl
const out = []
const add = (fn, ...args) => out.push(JSON.stringify({ fn, args }))

// ---- detectFormat bodies -----------------------------------------------------
const dfBodies = [
  {}, null, undefined, 5, 'str', true, [],
  { input: [{ role: 'user' }] },
  { input: 'text' },
  { input: 'x', messages: [{ role: 'u' }] },
  { input: [], messages: null },
  { request: { contents: [1] }, userAgent: 'antigravity' },
  { request: { contents: [] }, userAgent: 'antigravity' },
  { request: { contents: [1] }, userAgent: 'other' },
  { request: null, userAgent: 'antigravity' },
  { contents: [{ parts: [] }] },
  { contents: 'str' },
  { contents: [] },
  { stream_options: {} }, { response_format: { type: 'json' } },
  { logprobs: 0 }, { logprobs: null }, { top_logprobs: 1 }, { n: 2 },
  { presence_penalty: 0 }, { frequency_penalty: -1 }, { logit_bias: {} },
  { user: 'u' }, { user: '' },
  { messages: [] }, { messages: 'str' }, { messages: 5 },
  { messages: [{ role: 'user', content: 'hi' }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }] },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], system: 'sys' },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], anthropic_version: 'v' },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], model: 'claude-3' },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], model: 'anthropic/claude' },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], model: 5 },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], model: {} },
  { messages: [{ role: 'user', content: [{ type: 'text', text: 'hi' }] }], model: ['/', 'x'] },
  { messages: [{ role: 'user', content: [{ type: 'image', source: { type: 'base64' } }], model: 'm' }] },
  { messages: [{ role: 'user', content: [{ type: 'image', source: { type: 'url' } }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'image_url', image_url: { url: 'x' } }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'image_url', image_url: {} }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'tool_use' }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'tool_result' }] }], model: 'm' },
  { messages: [{ role: 'user', content: [{ type: 'image', source: { type: 'base64' } }, { type: 'image_url', image_url: { url: 'u' } }, null] }], model: 'm' },
  { messages: [{ role: 'user', content: [null] }], model: 'm' },
  { messages: [null] },
  { messages: [{ content: [{ type: 'text' }] }], system: null },
  { messages: [{ content: 'str' }], anthropic_version: 1 },
  { system: 's' }, { anthropic_version: 'v' },
  { model: 'x', stream_options: { include_usage: true } },
]
for (const b of dfBodies) add('detectFormat', b)

// ---- isLastMessageFromUser / hasThinkingConfig / normalizeThinkingConfig -----
const lmBodies = [
  {}, null, undefined, 5, 'str', true, [],
  { messages: [] }, { messages: [{ role: 'user' }] },
  { messages: [{ role: 'assistant' }] }, { messages: [{ role: 'tool' }] },
  { messages: [{ role: 'user' }, { role: 'assistant' }] },
  { messages: [{ role: 'user' }, {}] }, { messages: [{}, { role: 'user' }] },
  { messages: [null, { role: 'user' }] }, { messages: 'abc' }, { messages: 5 },
  { messages: { length: 2, 0: { role: 'x' }, 1: { role: 'user' } } },
  { messages: { length: 1, 0: { role: 'user' } } },
  { messages: { length: '2', 0: {}, 1: { role: 'user' } } },
  { messages: { length: 1.5, 0: { role: 'user' } } },
  { messages: { length: 0 } },
  { contents: [{ role: 'user' }] },
  { messages: [], contents: [{ role: 'model' }] },
  { messages: null, contents: [{ role: 'user' }] },
  { messages: 0, contents: 'x' },
  { reasoning_effort: 'low' }, { reasoning_effort: 0 },
  { thinking: { type: 'enabled' } }, { thinking: { type: 'disabled' } },
  { thinking: null }, { thinking: 5 }, { thinking: { type: 'enabled' }, reasoning_effort: '' },
  { thinking: { type: 'enabled' }, messages: [{ role: 'assistant' }] },
  { thinking: { type: 'enabled' }, messages: [{ role: 'tool' }] },
  { thinking: { type: 'enabled' }, messages: [{ role: 'user' }] },
  { thinking: { type: 'enabled' }, messages: [{ role: 'assistant' }], extra: 1 },
  { thinking: { type: 'enabled' }, messages: [{ role: 'assistant' }, { role: 'tool' }] },
  { thinking: { type: 'enabled' }, messages: 'str' },
  { thinking: { type: 'enabled' }, messages: { length: 1, 0: { role: 'assistant' } } },
]
for (const b of lmBodies) {
  add('isLastMessageFromUser', b)
  add('hasThinkingConfig', b)
  add('normalizeThinkingConfig', b)
}

// ---- two-arg fns -------------------------------------------------------------
const providers = [
  'openai', 'anthropic', 'gemini', 'kiro', 'deepseek', 'glm', 'kimi', 'minimax',
  'opencode-go', 'muse', 'openai-compatible-foo', 'openai-compatible-foo-responses',
  'anthropic-compatible-bar', 'nonexistent', '__proto__', 'constructor', 'toString',
  'valueOf', 5, null, undefined, {}, ['a'], 'OPENAI', 'OpenAI-Compatible-x',
]
const creds = [
  undefined, null, {},
  { providerSpecificData: { apiType: 'chat' } },
  { providerSpecificData: { apiType: 'responses' } },
  { providerSpecificData: { apiType: 'other' } },
  { providerSpecificData: null }, { providerSpecificData: 5 },
  'str', 5, { providerSpecificData: { apiType: null } },
]
for (const p of providers) {
  for (const c of creds) {
    add('resolveOpenAICompatibleApiType', p, c)
    add('getTargetFormat', p, c)
  }
  for (const sf of ['openai', 'claude', 'gemini', 'kiro', 'openai-responses', undefined, null, 5, {}]) {
    add('resolveTransport', p, sf)
  }
}

console.log(out.join('\n'))
