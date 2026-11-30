// Manual parity harness: deterministic oracle.mjs vs the Rust index.cjs.
// The four entropy-consuming exports take a trailing `{nonce, now}` arg so
// both sides see identical randomness (the JS adapter resolves the real
// nonce via getToolNonce; see the spec).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const rust = require('./index.cjs');
const oracle = await import('./oracle.mjs');

let pass = 0, fail = 0;
const fails = [];

function outcome(mod, fn, args) {
  try { return { ok: true, value: mod[fn](...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
const norm = (v) => {
  if (v instanceof Date) return { $d: Number.isNaN(v.getTime()) ? 'Invalid' : v.getTime() };
  if (Array.isArray(v)) return v.map(norm);
  if (v instanceof Map) return new Map([...v].map(([k, x]) => [norm(k), norm(x)]));
  if (v instanceof Set) return new Set([...v].map(norm));
  if (v instanceof Uint8Array) return { $u8: Array.from(v) };
  if (Buffer.isBuffer(v)) return { $buf: Array.from(v) };
  if (v && typeof v === 'object' && Object.getPrototypeOf(v) === Object.prototype)
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]));
  return v;
};
function eq(a, b) {
  try { assert.deepStrictEqual(norm(a), norm(b)); return true; } catch { return false; }
}
// Deep scan: values the JSON wire cannot express faithfully (callables,
// ArrayBuffer/DataView, RegExp, symbols, class instances with behavior).
function unrepresentable(v, depth = 0) {
  if (depth > 6) return false;
  if (v === null || v === undefined) return false;
  const t = typeof v;
  if (t === 'function' || t === 'symbol') return true;
  if (t !== 'object') return false;
  if (v instanceof ArrayBuffer || v instanceof DataView || v instanceof RegExp ||
      v instanceof WeakMap || v instanceof WeakSet || v instanceof Promise ||
      v instanceof Error) return true;
  if (Array.isArray(v)) return v.some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Map) return [...v.values()].some((x) => unrepresentable(x, depth + 1)) ||
    [...v.keys()].some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Set) return [...v].some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Date || v instanceof Uint8Array || Buffer.isBuffer(v)) return false;
  const proto = Object.getPrototypeOf(v);
  if (proto !== Object.prototype && proto !== null) return true;
  return Object.values(v).some((x) => unrepresentable(x, depth + 1));
}
const ENT = { nonce: 'zznonce01', now: 1700000000000 };
const ENT2 = { nonce: 'n0nce_-.~', now: -42.5 };

function check(tag, fn, args) {
  if (args.some((a) => unrepresentable(a))) return;
  const got = outcome(rust, fn, args);
  const want = outcome(oracle, fn, args);
  const strip = (o) => (o.ok ? { ok: true, value: o.value } : { ok: false, error: o.error });
  if (eq(strip(got), strip(want))) { pass++; return; }
  fail++;
  if (fails.length < 30)
    fails.push({ tag, fn, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? v + 'n' : v).slice(0, 300), got, want });
}

// marker revival (same codec as gen-inputs.mjs / index.cjs)
const revive = (v) => Array.isArray(v) ? v.map(revive)
  : v && typeof v === 'object'
    ? (v.$undefined !== undefined ? undefined
      : v.$utf16 ? String.fromCharCode(...v.$utf16)
      : v.$num !== undefined ? Number(v.$num)
      : v.$bigint !== undefined ? BigInt(v.$bigint)
      : v.$date !== undefined ? new Date(v.$date === 'Invalid' ? NaN : v.$date)
      : v.$map ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : v.$set ? new Set(v.$set.map(revive))
      : v.$bytes ? new Uint8Array(v.$bytes)
      : v.$buffer ? Buffer.from(v.$buffer)
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v;

// The adapter contract: the JS side resolves the nonce with getToolNonce on
// the tools array ("" for empty/non-array), exactly like serializeToolsToPrompt
// does internally — so the Rust entropy arg must carry that same value.
const nonceFor = (fn, args) => {
  const tools = fn === 'serializeToolsToPrompt' ? args[0]
    : fn === 'prepareToolMessages' ? args[0]?.tools
    : fn === 'parseToolCallsFromText' ? args[2]
    : fn === 'buildToolAwareResult' ? args[1]
    : null;
  return { nonce: oracle.getToolNonce(tools), now: ENT.now };
};
const ENT_FNS = new Set(['serializeToolsToPrompt', 'parseToolCallsFromText', 'prepareToolMessages', 'buildToolAwareResult']);
const call = (fn, args) => ENT_FNS.has(fn) ? check('x', fn, [...args, nonceFor(fn, args)]) : check('x', fn, args);

// 1) replay recorded curated inputs verbatim (they already carry entropy args)
const inputs = readFileSync(new URL('./inputs.jsonl', import.meta.url), 'utf8')
  .trim().split('\n').map((l) => JSON.parse(l));
for (const c of inputs) {
  if (args_unrepresentable(c.args.map(revive))) continue;
  check('inputs', c.fn, c.args.map(revive));
}
function args_unrepresentable(args) { return args.some(unrepresentable); }

// 2) exotic scalar pool per function
const weird = [
  undefined, null, 0, -0, NaN, Infinity, -Infinity, '', ' ', 'x',
  true, false, 5, 1.5, -7, 10n, 0n, -5n, [], [1, 2], [null], {}, { a: 1 },
  'lone\uD800surrogate', '\uD800', 'a\uDFFFb', 'ÿ', 'café ☃',
  new Map([['a', 1]]), new Set([1, 2]),
  new Uint8Array([72, 105]), new Uint8Array(0),
  Buffer.from('hi'), Buffer.alloc(0),
  new Date('2020-01-02T03:04:05.000Z'), new Date(NaN),
];
for (const w of weird) {
  call('getRequestedToolNames', [w]);
  call('resolveRequestedToolName', [w, [{ original: 'a', normalized: 'a' }]]);
  call('resolveRequestedToolName', ['a', w]);
  call('parseLooseJsonObject', [w]);
  call('stripRanges', [w, [{ start: 0, end: 1 }]]);
  call('stripRanges', ['abc', w]);
  call('toArgumentsString', [w]);
  call('serializeToolsToPrompt', [w]);
  call('parseToolCallsFromText', [w, 'call', []]);
  call('prepareToolMessages', [{ tools: w }, [{ role: 'user', content: 'x' }]]);
  call('buildToolAwareResult', [w, [], 'call']);
}

// 3) tool-shape matrix for the entropy exports
const toolShapes = [
  [], [{}], [null], ['x'], [5],
  [{ function: { name: 'a' } }],
  [{ type: 'function', function: { name: 'a', description: 'd', parameters: { type: 'object' } } }],
  [{ function: { name: 'a', description: '', parameters: null } }],
  [{ function: { name: 'a', parameters: { big: 10n } } }],
  [{ function: { name: 'a', parameters: { nested: { arr: [1, 'x', null] } } } }],
  [{ function: { name: 'a', description: { toString: 1 } } }],
  [{ function: { name: ' spaced ', description: 'd\nmultiline' } }],
  [{ function: { name: 'uni☃', description: 'café' } }],
  [{ function: { name: 'a`b${c}' } }],
  [{ function: { name: 'a', extra: 1 }, other: 2 }],
  [{ function: null }, { function: { name: '' } }, { function: { name: '   ' } }],
  [{ function: { name: 'dup' } }, { function: { name: 'dup' } }, { function: { name: 'Dup' } }],
];
for (const t of toolShapes) {
  call('getRequestedToolNames', [t]);
  call('serializeToolsToPrompt', [t]);
  call('parseToolCallsFromText', ['pre <tool>{"name":"a","arguments":{}}</tool> post', 'call', t]);
  call('prepareToolMessages', [{ tools: t }, [{ role: 'user', content: 'hi' }]]);
  call('buildToolAwareResult', ['pre <tool>{"name":"a","arguments":{}}</tool> post', t, 'call']);
}

// 4) text corpus for parseToolCallsFromText / buildToolAwareResult
const texts = [
  '', ' ', 'plain', '<tool></tool>', '<tool> </tool>',
  '<tool>{"name":"a"}</tool>', '<tool>{"name":"a","arguments":{}}</tool>',
  '<tool>{"name":"a","arguments":{"x":[1,2,{"y":null}]}}</tool>',
  '<tool>{"command":"a","arguments":"str"}</tool>',
  '<tool>{"name":"a","arguments":null}</tool>',
  '<tool>{"name":"a","arguments":42}</tool>',
  '<tool>{"name":"a","arguments":[1,2]}</tool>',
  '<tool>{"name":"a","arguments":{"_nonce":"zznonce01"}}</tool>',
  '<tool>{"name":"a","arguments":{},"_nonce":"zznonce01"}</tool>',
  '<tool>{"name":"a","arguments":{},"_nonce":"bad"}</tool>',
  '<tool>{"name":"a","arguments":{},"_nonce":null}</tool>',
  '<tool>{"name":"a","arguments":{},"_nonce":0}</tool>',
  '<tool>{"name":"a","arguments":{},"_nonce":""}</tool>',
  '<tool>{"name":"a","arguments":{},"_nonce":true}</tool>',
  '<tool>{"name":"","arguments":{}}</tool>',
  '<tool>{"name":"  ","arguments":{}}</tool>',
  '<tool>{"name":123,"arguments":{}}</tool>',
  '<tool>{"name":null,"command":"c"}</tool>',
  '<tool>{"command":5,"name":"n"}</tool>',
  '<tool>{"NAME":"upper","arguments":{}}</tool>',
  '<tool>\n {"name":"a"} \n</tool>',
  '<tool>```json\n{"name":"a"}\n```</tool>',
  '<tool>{\'name\':\'a\',\'arguments\':{}}</tool>',
  '<tool>{name:"a",arguments:{}}</tool>',
  '<tool>{"name":"a","arguments":{,}}</tool>',
  '<tool>{"name":"a"}</tool', '<tool>{"name":"a"', '<tool',
  '</tool>', 'a</tool>b', '<tool>a</tool><tool>b</tool>',
  '<tool><tool>{"name":"a"}</tool></tool>',
  '<tool>{"name":"a"}</tool>mid<tool>{"name":"b"}</tool>',
  '<tool_call>{"name":"a","arguments":{}}</tool_call>',
  '<tool_call name="x" other="y">{"name":"a"}</tool_call>',
  '<tool_call name="x">{"name":"a"}</tool_call>tail',
  '<tool_call name="unterminated">{"name":"a"}',
  '<tool_call\tname="t">{"name":"a"}</tool_call>',
  '<tool_call name="a<b">{"name":"x"}</tool_call>',
  '<tool_call name="a>b">{"name":"x"}</tool_call>',
  '<tool_callx>{"name":"a"}</tool_call>',
  '<tool_call >{"name":"a"}</tool_call>',
  'text<tool_call data-x="1 2">{"name":"a"}</tool_call>',
  // DSML dialect
  '<｜DSML｜invoke name="a">body</｜DSML｜invoke>',
  '<|DSML|invoke name="a"><|DSML|parameter name="x">1</|DSML|parameter></|DSML|invoke>',
  '<｜DSML｜parameter name="p">{"j":1}</｜DSML｜parameter>',
  '<｜DSML｜calls></｜DSML｜calls>',
  'pre<｜DSML｜invoke name="a">x</｜DSML｜invoke>post',
  '<｜DSML｜invoke name="a">unterminated',
  '<｜DSML｜invoke>a</｜DSML｜invoke>',
  '<dsml>not a marker</dsml>',
  // bare JSON must not promote
  '{"name":"a","arguments":{}}',
  '```json\n{"name":"a","arguments":{}}\n```',
  'prose {"name":"a","arguments":{}} prose',
  // unicode / lone surrogates
  '<tool>{"name":"café","arguments":{"s":"☃"}}</tool>',
  '<tool>{"name":"a\uD800b","arguments":{}}</tool>',
  'text \uD800 <tool>{"name":"a"}</tool>',
  '<tool>{"name":"a","arguments":{"u":"\uDFFF"}}</tool>',
];
const REQ_TOOLS = [
  [],
  [{ original: 'get_weather', normalized: 'getweather' }],
  [{ original: 'a', normalized: 'a' }, { original: 'ab', normalized: 'ab' }],
  [{ original: 'search_web', normalized: 'searchweb' }, { original: 'get_weather', normalized: 'getweather' }],
];
for (const t of texts) {
  for (const req of REQ_TOOLS) {
    call('parseToolCallsFromText', [t, 'call', req]);
    call('buildToolAwareResult', [t, req, 'call']);
  }
}
// idSeed variants
for (const seed of ['call', '', 'x_y_z', 0, null, undefined, {}, [], '☃']) {
  call('parseToolCallsFromText', ['<tool>{"name":"a","arguments":{}}</tool>', seed, []]);
  call('buildToolAwareResult', ['<tool>{"name":"a","arguments":{}}</tool>', [], seed]);
}

// 5) stripRanges matrices
const stripTexts = [
  '', 'a', 'abc', 'a\nb\nc', 'a\n\nb', '\n\n\n', 'x'.repeat(100),
  'one\ntwo\nthree\nfour\nfive\nsix',
  'lone\uD800\nhere', '☃\n☃',
];
const rangeSets = [
  [], [{ start: 0, end: 0 }], [{ start: 0, end: 1 }], [{ start: 1, end: 2 }],
  [{ start: 2, end: 5 }], [{ start: 0, end: 100 }], [{ start: 100, end: 200 }],
  [{ start: -5, end: 2 }], [{ start: 5, end: 2 }], [{ start: 2.7, end: 5.2 }],
  [{ start: 'a', end: 1 }], [{ start: 0 }], [{}], [null],
  [{ start: 4, end: 7 }, { start: 0, end: 3 }],
  [{ start: 0, end: 3 }, { start: 4, end: 7 }, { start: 8, end: 11 }],
  [{ start: 4, end: 9 }, { start: 6, end: 12 }],
  [{ start: NaN, end: 1 }], [{ start: 0, end: NaN }], [{ start: Infinity, end: 2 }],
];
for (const t of stripTexts) for (const r of rangeSets) call('stripRanges', [t, r]);

// 6) toArgumentsString / parseLooseJsonObject extras
for (const v of [
  '{"a":1,"b":{"c":[true,null,"x"]}}', '```JSON\n{"k":1}\n```',
  '````json\n{"k":1}\n````', '``` js {"k":1} ```', 'x```{"k":1}```',
  '{"a":Undefined,"b":NULL}', '{"a":True,"b":FALSE,"c":None}',
  '{a_b-c:1, "d e":2}', '{"a" : 1 , "b" : 2 }', '{"a":1,}',
  '"str"', "'str'", '`tpl`', '{"a":"line\nbreak"}', '{"a":"tab\there"}',
  '{"a":"\\u0041"}', '{"a":"\\x41"}', "{'a':\"it's\"}",
  [1, 2, { a: 'x' }], { a: undefined, b: 1 }, { a: () => 1 },
  new Map([['k', 'v']]), new Set(['x']),
]) {
  call('toArgumentsString', [v]);
  call('parseLooseJsonObject', [v]);
}

// 7) prepareToolMessages message-shape matrix
const TOOLS_OK = [{ type: 'function', function: { name: 'get_weather', description: 'd', parameters: { type: 'object' } } }];
const msgPools = [
  [], [{}], [null], ['x'], [5],
  [{ role: 'user', content: 'hi' }],
  [{ role: 'user', content: [{ type: 'text', text: 'p1' }, { type: 'image', url: 'u' }] }],
  [{ role: 'User', content: 'case' }], [{ role: 'user' }],
  [{ role: 'user', content: null }], [{ role: 'user', content: 42 }],
  [{ role: 'user', content: { nested: 1 } }],
  [{ role: 'assistant', content: 'a' }, { role: 'user', content: 'last' }],
  [{ role: 'user', content: 'u1' }, { role: 'user', content: 'u2' }],
  [{ content: 'no role' }, { role: 'user', content: 'real' }],
  'notarray', null, undefined, {}, 5,
];
for (const m of msgPools) {
  for (const tools of [[], TOOLS_OK, [{ function: { name: 'a' } }]]) {
    call('prepareToolMessages', [{ tools }, m]);
    call('prepareToolMessages', [{ tools: tools, extra: 1 }, m]);
  }
}
for (const body of [null, undefined, 'x', 5, [], {}, { tools: 'x' }, { tools: null }, { tools: {} }]) {
  call('prepareToolMessages', [body, [{ role: 'user', content: 'hi' }]]);
}

// 8) entropy variants (deterministic nonces only; non-empty tools so the
// oracle's getToolNonce actually adopts ent.nonce instead of returning "")
const ENT_REQ = [{ function: { name: 'a' } }];
for (const e of [ENT, ENT2, { nonce: 'n', now: 0 }, { nonce: 'n', now: -1 }, { nonce: 'n', now: 1e15 }, { nonce: 'ünï', now: 1 }]) {
  const args = ['<tool>{"name":"a","arguments":{}}</tool>', 'call', ENT_REQ, e];
  const got = outcome(rust, 'parseToolCallsFromText', args);
  const want = outcome(oracle, 'parseToolCallsFromText', args);
  if (eq({ ok: got.ok, value: got.ok ? got.value : got.error }, { ok: want.ok, value: want.ok ? want.value : want.error })) pass++;
  else { fail++; if (fails.length < 30) fails.push({ tag: 'entropy', fn: 'parseToolCallsFromText', args: JSON.stringify(args), got, want }); }
  // serialize embeds the nonce raw — special chars exercise template interpolation
  const s1 = outcome(rust, 'serializeToolsToPrompt', [[{ function: { name: 'a' } }], e]);
  const s2 = outcome(oracle, 'serializeToolsToPrompt', [[{ function: { name: 'a' } }], e]);
  if (eq({ ok: s1.ok, value: s1.ok ? s1.value : s1.error }, { ok: s2.ok, value: s2.ok ? s2.value : s2.error })) pass++;
  else { fail++; if (fails.length < 30) fails.push({ tag: 'entropy', fn: 'serializeToolsToPrompt', args: JSON.stringify(e), got: s1, want: s2 }); }
}

console.log(`parity: ${pass} pass / ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
