// Generates inputs.jsonl for `rust-anything record rust/deepseekwebtools-rs --inputs`.
// parseDeepSeekToolCalls takes a trailing forkDsml arg: the JS adapter computes
// parseFullWidthDsmlCalls (Ajv-bound) and passes the result; the Rust port
// consumes it. gen-inputs computes it via oracle.mjs's __forkDsml export on the
// same disclaimer-stripped text the parser sees.
import { writeFileSync } from 'node:fs';
import * as oracle from './oracle.mjs';

const enc = v => {
  if (v === undefined) return { $undefined: true };
  if (typeof v === 'string') {
    if (!v.isWellFormed()) return { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) };
    return v;
  }
  if (typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)))
    return { $num: Object.is(v, -0) ? '-0' : String(v) };
  if (typeof v === 'bigint') return { $bigint: String(v) };
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() };
  if (v instanceof Uint8Array && !(v instanceof Buffer)) return { $bytes: Array.from(v) };
  if (Buffer.isBuffer(v)) return { $buffer: Array.from(v) };
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [enc(k), enc(x)]) };
  if (v instanceof Set) return { $set: [...v].map(enc) };
  if (Array.isArray(v)) return v.map(enc);
  if (v && typeof v === 'object')
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]));
  return v;
};

const out = [];
const push = (fn, args) => out.push(JSON.stringify({ fn, args: args.map(enc) }));

const ENT = { nonce: 'zznonce01' };
const ENT_EMPTY = { nonce: '' };

const DISCLAIMER_RE = /\s*This response is AI-generated, for reference only\.\s*$/i;
const stripped = (t) => (typeof t === 'string' ? t.replace(DISCLAIMER_RE, '') : t);
async function forkFor(text, idSeed, requestedTools, entropy) {
  if (typeof text !== 'string' || text.length === 0) return undefined;
  const id = idSeed === undefined ? 'call' : idSeed;
  return oracle.__forkDsml(stripped(text), id, requestedTools, entropy);
}

// --- fixtures ------------------------------------------------------------------
const tool = (name, extra = {}) => ({
  type: 'function',
  function: { name, description: `desc for ${name}`, parameters: { type: 'object', properties: {} }, ...extra },
});
const TOOLS = [tool('get_weather', { parameters: { type: 'object', properties: { city: { type: 'string' } }, required: ['city'] } }), tool('search_web')];
const TOOLS_NONCE = 'zznonce01';

const toolJson = (name, args, nonce) =>
  `<tool>{"name":"${name}","arguments":${JSON.stringify(args)}${nonce ? `,"_nonce":"${nonce}"` : ''}}</tool>`;

// --- serializeDeepSeekToolPrompt ------------------------------------------------
for (const [tools, ent] of [
  [TOOLS, ENT], [TOOLS, ENT_EMPTY], [TOOLS, undefined],
  [[], ENT], [null, ENT], ['x', ENT], [{}, ENT],
  [[{ function: { name: 'solo' } }], ENT],
  [[{ function: { name: 'n', description: 5, parameters: 'str' } }], ENT],
  [[{ function: { name: 'n', parameters: { type: 'object', properties: { a: {} }, required: ['a', 'a', '_nonce', 5] } } }], ENT],
  [[{ function: { name: 'n', parameters: null } }], ENT],
  [[{ function: { name: 'n', parameters: [1, 2] } }], ENT],
  [[{ function: { name: 'n', parameters: true } }], ENT],
  [[{ function: { name: 'n', parameters: { type: 'object', properties: { _nonce: { type: 'number' } } } } }], ENT],
  [[{ function: { name: '' } }, { function: { name: 'ok' } }, null, 'x'], ENT],
  [[{ function: { name: 'big', parameters: { type: 'object', properties: { b: 10n } } } }], ENT],
]) push('serializeDeepSeekToolPrompt', [tools, ent]);

// --- buildToolConversationPrompt -------------------------------------------------
const msgs = [
  { role: 'system', content: 'sys prompt' },
  { role: 'user', content: 'hello' },
  { role: 'assistant', content: 'hi', tool_calls: [{ id: 'c1', type: 'function', function: { name: 'get_weather', arguments: '{"city":"Hanoi"}' } }] },
  { role: 'tool', tool_call_id: 'c1', content: 'sunny' },
  { role: 'tool', name: 'fallback_name', content: [{ type: 'text', text: 'part1' }, { type: 'image', text: 'skip' }, { type: 'text' }] },
  { role: 'user', content: [{ type: 'text', text: 'arr user' }] },
  { role: 'assistant', content: null, tool_calls: [{ function: { name: 'x' } }] },
  { role: 'assistant', tool_calls: [{ id: 'c2', function: { name: 'n2', arguments: { a: 1 } } }] },
  { role: 'other', content: 'ignored role' },
];
for (const [m, tsp] of [
  [msgs, 'TOOLPROMPT'], [msgs, ''], [msgs, null], [[], 'x'], [null, 'x'], ['str', 'x'],
  [[{ role: 'user', content: '![alt](http://img) real text' }], ''],
  [[{ role: 'assistant', content: 'a', tool_calls: 'notarray' }], ''],
  [[{ role: 'tool', tool_call_id: 'missing', content: '' }], ''],
  [[{ role: 'user', content: { nested: 'obj' } }], ''],
  [[{ role: 'user', content: 42 }], ''],
]) push('buildToolConversationPrompt', [m, tsp]);

// --- parseDeepSeekToolCalls: text corpus -----------------------------------------
const TEXTS = [
  '', 'plain text no tools', null, undefined, 0, 123, {}, [],
  toolJson('get_weather', { city: 'Hanoi' }),
  toolJson('get_weather', { city: 'Hanoi' }, TOOLS_NONCE),
  toolJson('get_weather', { city: 'Hanoi' }, 'wrongnonce'),
  toolJson('unknown_tool', {}),
  toolJson('GET_WEATHER', { city: 'X' }),
  '<tool:get_weather>{"city":"suffix"}</tool>',
  '<tool name="search_web">{"q":"x"}</tool>',
  '<tool id="get_weather">{"city":"byid"}</tool>',
  '<tool_call>{"name":"get_weather","arguments":{"city":"tc"}}</tool_call>',
  '<tool_call name="get_weather">{"city":"tc2"}</tool_call>',
  '<tool><tool>{"name":"get_weather","arguments":{"city":"nested"}}</tool></tool>',
  '<tool_call>{"id":"i1","type":"get_weather","params":{"city":"altkeys"}}</tool_call>',
  '<tool><name>get_weather</name><arguments>{"city":"xml"}</arguments></tool>',
  '<tool><name>search_web</name><parameters>{"q":"xp"}</parameters></tool>',
  '<tool><parameter name="city">Hanoi</parameter><parameter name="units">c</parameter></tool>',
  '<tool:write><parameter name="content" content="attr-val">body-val</parameter></tool:write>',
  '<tool>{"name":"get_weather","arguments":{"city":"x"}}</tool> trailing prose',
  'pre <tool>{"name":"get_weather","arguments":{}}</tool> post',
  '{"name":"get_weather","arguments":{"city":"barejson"}}',
  '<parameter name="city">bareparam</parameter>',
  '<tool>not json at all</tool>',
  '<tool>{"name":"get_weather","arguments":',
  '<tool', '<tool>', '</tool>', '<tool_call',
  'text with <tool:> weird </tool:>',
  toolJson('get_weather', { city: 'Hanoi' }, TOOLS_NONCE) + ' This response is AI-generated, for reference only.',
  toolJson('get_weather', { city: 'Hanoi' }, TOOLS_NONCE) + '   This response is AI-generated, for reference only.  ',
  // double-pipe DSML (｜｜ = two full-width pipes)
  '<｜｜DSML｜｜ calls>\n<｜｜DSML｜｜ invoke name="get_weather">\n<｜｜DSML｜｜ parameter name="city">Hanoi</｜｜DSML｜｜ parameter>\n<｜｜DSML｜｜ invoke>\n</｜｜DSML｜｜ calls>',
  '<｜｜DSML｜｜ invoke name="search_web"><｜｜DSML｜｜ parameter name="q">dsmlq</｜｜DSML｜｜ parameter></｜｜DSML｜｜ invoke>',
  '<｜｜DSML｜｜ invoke name="unknown"><｜｜DSML｜｜ parameter name="a">1</｜｜DSML｜｜ parameter></｜｜DSML｜｜ invoke>',
  '<｜｜DSML｜｜ calls><｜｜DSML｜｜ invoke name="get_weather"><｜｜DSML｜｜ parameter name="city">multi\nline</｜｜DSML｜｜ parameter><｜｜DSML｜｜ parameter name="u">x</｜｜DSML｜｜ parameter></｜｜DSML｜｜ calls>',
  '<｜｜DSML｜｜ calls>only envelope no invokes</｜｜DSML｜｜ calls>',
  '<tool>{"name":"get_weather","arguments":{}}</tool> <｜｜DSML｜｜ invoke name="x">noise</｜｜DSML｜｜ invoke>',
  // single-pipe / full-width fork dialect (forkDsml path)
  '<|DSML|invoke name="get_weather"><|DSML|parameter name="city">pipe</|DSML|parameter></|DSML|invoke>',
  '<｜DSML｜invoke name="search_web"><｜DSML｜parameter name="q">fw</｜DSML｜parameter></｜DSML｜invoke>',
  '<|DSML|invoke name="get_weather"><|DSML|parameter name="city" string="true">sv</|DSML|parameter></|DSML|invoke>',
  '<|DSML|calls><|DSML|invoke name="get_weather"><|DSML|parameter name="city">env</|DSML|parameter></|DSML|invoke></|DSML|calls>',
  '<|DSML|invoke name="unknown"><|DSML|parameter name="a">1</|DSML|parameter></|DSML|invoke>',
  // native WMAdapter tokens
  '<|tool_call_begin|>get_weather<|tool_call_argument_begin|>{"city":"native"}<|tool_call_argument_end|><|tool_call_end|>',
  '<｜tool▁call▁begin｜>search_web<｜tool▁call▁argument▁begin｜>{"q":"fw-native"}<｜tool▁call▁argument▁end｜><｜tool▁call▁end｜>',
  '<|tool_call_begin|>unknown_tool<|tool_call_argument_begin|>{}<|tool_call_argument_end|><|tool_call_end|>',
  '<|tool_call_begin|>get_weather<|tool_call_argument_begin|>notjson<|tool_call_argument_end|><|tool_call_end|>',
  // malformed DSML markup
  '</｜｜DSML｜｜ invoke>', '<｜｜DSML｜｜ parameter name="x">v</｜｜DSML｜｜ parameter>',
  '<tool>{"name":"get_weather","arguments":{}}</｜｜DSML｜｜ parameter>',
  // hybrid / edge
  '<tool>{"name":"get_weather","arguments":{"city":"hybrid"}}</｜｜DSML｜｜ parameter>',
  '<tool_call>\\{\\"name\\":\\"get_weather\\"\\}</tool_call>',
  'line1\n<tool>{"name":"get_weather","arguments":{"city":"multi"}}</tool>\nline3',
  toolJson('get_weather', { city: 'Hanoi' }, TOOLS_NONCE) + toolJson('search_web', { q: 'x' }, TOOLS_NONCE),
  'a'.repeat(5000) + toolJson('get_weather', {}, TOOLS_NONCE),
];

const RT = TOOLS;
const RT_EMPTY = [];
const RT_NULL = null;

for (const text of TEXTS) {
  for (const [rt, ent, seed] of [
    [RT, ENT, 'call'], [RT, ENT, undefined], [RT, ENT, 'seedX'], [RT, ENT, 7],
    [RT_EMPTY, ENT, 'call'], [RT_NULL, ENT, 'call'], [undefined, ENT, 'call'],
    [RT, ENT_EMPTY, 'call'],
  ]) {
    const idSeed = seed === undefined ? undefined : seed;
    const entropy = ent;
    const fork = await forkFor(text, idSeed, rt, entropy);
    push('parseDeepSeekToolCalls', [text, idSeed, rt, entropy, fork]);
  }
}

// a few extra nonce/args shapes
for (const text of [
  toolJson('get_weather', { city: 'Hanoi' }, TOOLS_NONCE),
  '<tool>{"name":"get_weather","arguments":{"_nonce":"zznonce01","city":"inargs"}}</tool>',
  '<|DSML|invoke name="get_weather"><|DSML|parameter name="city">p</|DSML|parameter><|DSML|parameter name="_nonce">zznonce01</|DSML|parameter></|DSML|invoke>',
]) {
  const fork = await forkFor(text, 'call', RT, ENT);
  push('parseDeepSeekToolCalls', [text, 'call', RT, ENT, fork]);
  push('parseDeepSeekToolCalls', [text, 'call', RT, ENT_EMPTY, await forkFor(text, 'call', RT, ENT_EMPTY)]);
}

writeFileSync('inputs.jsonl', out.join('\n') + '\n');
console.log('wrote', out.length, 'cases');
