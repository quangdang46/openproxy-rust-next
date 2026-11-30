// Generates inputs.jsonl for `rust-anything record rust/web-tools --inputs`.
// The four entropy-consuming exports take a trailing `{nonce, now}` arg so the
// oracle (oracle.mjs) and the Rust port see identical randomness. The five pure
// exports omit it.
import { writeFileSync } from 'node:fs';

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

const ENT = { nonce: 'zznonce01', now: 1700000000000 };
const ENT2 = { nonce: 'abcdefgh', now: 42 };

// --- tool fixtures -------------------------------------------------------------
const tool = (name, extra = {}) => ({
  type: 'function',
  function: { name, description: `desc for ${name}`, parameters: { type: 'object', properties: {} }, ...extra },
});
const TOOLS_A = [tool('get_weather'), tool('search_web')];
const TOOLS_B = [tool('get_weather'), tool('get_weather'), tool('')];
const TOOLS_NONAME = [{ type: 'function', function: { parameters: {} } }, { function: null }, null, 'x', 5];
const TOOLS_WEIRD = [
  { function: { name: 'has space', description: 'd: with colon\nand newline' } },
  { function: { name: 'a`b${c}', description: '' } },
  { function: { name: 42 } },
  { function: { name: 'ok', parameters: { big: 10n } } },
  { function: { name: 'ok2', parameters: undefined } },
];

// --- getRequestedToolNames -----------------------------------------------------
for (const t of [TOOLS_A, TOOLS_B, TOOLS_NONAME, TOOLS_WEIRD, [], null, 'x', {}, 5, [{ function: { name: '  padded  ' } }], [{ function: { name: 'MiXeD_Case-9' } }]])
  push('getRequestedToolNames', [t]);

// --- resolveRequestedToolName --------------------------------------------------
const REQ = [
  { original: 'get_weather', normalized: 'getweather' },
  { original: 'search_web', normalized: 'searchweb' },
];
for (const [emitted, req] of [
  ['get_weather', REQ],
  ['GET_WEATHER', REQ],
  ['getweather', REQ],
  ['Get-Weather', REQ],
  ['get_weatherr', REQ],
  ['get', REQ],
  ['weather_get', REQ],
  ['searchweb', REQ],
  ['unknown_tool', REQ],
  ['get_weather', []],
  ['anything', null],
  [123, REQ],
  [null, REQ],
  ['', REQ],
  ['a', [{ original: 'a', normalized: 'a' }, { original: 'b', normalized: 'ab' }]],
  ['ab', [{ original: 'a', normalized: 'a' }, { original: 'b', normalized: 'ab' }]],
]) push('resolveRequestedToolName', [emitted, req]);

// --- parseLooseJsonObject ------------------------------------------------------
for (const raw of [
  '{"a":1}',
  '{"name":"x","arguments":{"k":"v"}}',
  '  {"a": 1}  ',
  '```json\n{"a":1}\n```',
  '```\n{"a":1}\n```',
  '```javascript\n{"a":1}\n```',
  "{'a':1}",
  '{a:1}',
  '{"a":True,"b":False,"c":None}',
  '{"a":1,}',
  '[1,2,3]',
  '"just a string"',
  '42',
  'null',
  '{}',
  '',
  '   ',
  '{"a":',
  '{"a":1} trailing',
  'prefix {"a":1}',
  '{"nested":{"x":[1,{"y":2}]}}',
  '{"unicode":"\\u0041\\ud83d\\ude00"}',
  'not json at all',
  '{"a":"it\'s"}',
  '{"a":1}\n```',
  '```json {"a":1} ```',
  5,
  null,
  undefined,
]) push('parseLooseJsonObject', [raw]);

// --- stripRanges ----------------------------------------------------------------
const T1 = 'line0\nline1 TOOL line2\nline3\nline4';
push('stripRanges', [T1, [{ start: 12, end: 17 }]]);
push('stripRanges', [T1, [{ start: 6, end: 11 }]]); // whole "line1 " partial
push('stripRanges', ['aaa\nbbb\nccc\nddd', [{ start: 4, end: 7 }]]); // whole middle line
push('stripRanges', ['aaa\nbbb\nccc\nddd', [{ start: 0, end: 3 }]]); // first line
push('stripRanges', ['aaa\nbbb\nccc\nddd', [{ start: 8, end: 11 }]]); // last line
push('stripRanges', ['aaa\nbbb\nccc\nddd', [{ start: 4, end: 7 }, { start: 0, end: 3 }]]); // unsorted
push('stripRanges', ['aaa\nbbb\nccc\nddd', [{ start: 4, end: 7 }, { start: 6, end: 9 }]]); // overlapping
push('stripRanges', ['x'.repeat(50), [{ start: 10, end: 20 }]]); // no newlines at all
push('stripRanges', ['a\n\n\n\nb', [{ start: 2, end: 3 }]]); // collapse \n{3,}
push('stripRanges', ['hello world', [{ start: 6, end: 11 }]]);
push('stripRanges', ['hello world', [{ start: 0, end: 11 }]]);
push('stripRanges', ['hello', []]);
push('stripRanges', ['hello', [{ start: 100, end: 200 }]]); // out of bounds
push('stripRanges', ['hello', [{ start: -5, end: 2 }]]); // negative start
push('stripRanges', ['a\rb\rc', [{ start: 2, end: 4 }]]); // \r not \n
push('stripRanges', ['pre <tool>{}</tool> post', [{ start: 4, end: 20 }]]);
push('stripRanges', ['one\ntwo\nthree\nfour\nfive', [
  { start: 4, end: 7 }, { start: 8, end: 13 }, { start: 14, end: 18 },
]]);
push('stripRanges', [null, []]);
push('stripRanges', ['text', null]);
push('stripRanges', ['text', [{ start: 'a', end: 1 }]]);

// --- toArgumentsString -----------------------------------------------------------
for (const v of [
  undefined,
  '{}',
  '{"b":2,"a":1}',
  'not json',
  '{"a":1} extra',
  '',
  { a: 1, b: [1, 2] },
  [1, 'x'],
  42,
  null,
  true,
  10n,
  { big: 10n },
  new Date('2020-01-02T03:04:05.000Z'),
  { nested: { k: 'v' } },
  '```json\n{"x":1}\n```',
]) push('toArgumentsString', [v]);

// --- serializeToolsToPrompt -------------------------------------------------------
for (const tools of [
  [],
  null,
  'x',
  TOOLS_A,
  TOOLS_B,
  TOOLS_NONAME,
  TOOLS_WEIRD,
  [{ function: { name: 'solo' } }],
  [{ function: { name: 'p', parameters: { type: 'object', properties: { a: { type: 'string' } } } } }],
  [{ function: { name: 'big', parameters: { big: 10n } } }],
  [{ function: { name: 'multi\nline', description: 'd1\nd2' } }],
]) push('serializeToolsToPrompt', [tools, ENT]);
// nonce variants: special chars, non-string nonce (falls back to random in the
// oracle — unrecordable, so only deterministic nonces are used)
push('serializeToolsToPrompt', [TOOLS_A, { nonce: 'n0nce_-.~', now: 1 }]);

// --- parseToolCallsFromText --------------------------------------------------------
const MSG_TOOLS = [
  { type: 'function', function: { name: 'get_weather', parameters: { type: 'object' } } },
  { type: 'function', function: { name: 'search_web', parameters: { type: 'object' } } },
];
const tc = (inner) => `<tool>${inner}</tool>`;
for (const [text, idSeed, req] of [
  ['plain answer no tools', 'call', MSG_TOOLS],
  ['prefix ' + tc('{"name":"get_weather","arguments":{"city":"Hanoi"}}') + ' suffix', 'call', MSG_TOOLS],
  [tc('{"name":"get_weather"}'), 'call', MSG_TOOLS],                       // no arguments
  [tc('{"name":"get_weather","arguments":"{\\"a\\":1}"}'), 'call', MSG_TOOLS], // string args
  [tc('{"name":"get_weather","arguments":"not json"}'), 'call', MSG_TOOLS],
  [tc('{"command":"search_web","arguments":{"q":"x"}}'), 'call', MSG_TOOLS],  // command key
  [tc('{"name":"unknown_fn","arguments":{}}'), 'call', MSG_TOOLS],        // fuzzy miss → emitted
  [tc('{"name":"get_weatherr","arguments":{}}'), 'call', MSG_TOOLS],      // fuzzy hit
  [tc('{"name":"GET_WEATHER","arguments":{}}'), 'call', MSG_TOOLS],
  [tc('{bad json}'), 'call', MSG_TOOLS],                                  // malformed → kept as text
  [tc('{"name":123,"arguments":{}}'), 'call', MSG_TOOLS],                // non-string name
  [tc('{}'), 'call', MSG_TOOLS],                                          // no name/command
  [tc('{"name":"a"}') + ' mid ' + tc('{"name":"b","arguments":{"x":1}}'), 'call', MSG_TOOLS],
  ['<tool_call name="ignored">{"name":"search_web","arguments":{"q":"rust"}}</tool_call>', 'call', MSG_TOOLS],
  ['<tool_call>{"name":"search_web"}</tool_call>', 'call', MSG_TOOLS],
  ['<tool_call name="x">{bad}</tool_call>', 'call', MSG_TOOLS],
  ['<tool>{"name":"get_weather","arguments":{},"_nonce":"zznonce01"}</tool>', 'call', MSG_TOOLS], // nonce ok
  ['<tool>{"name":"get_weather","arguments":{},"_nonce":"WRONG"}</tool>', 'call', MSG_TOOLS],    // nonce bad → text
  ['<tool>{"name":"get_weather","arguments":{},"_nonce":123}</tool>', 'call', MSG_TOOLS],        // nonce num → mismatch?
  ['<tool>{"name":"get_weather","arguments":{}}</tool>', 'call', MSG_TOOLS],                     // no _nonce → ok
  // bare JSON — must NOT be promoted
  ['{"name":"get_weather","arguments":{}}', 'call', MSG_TOOLS],
  ['```json\n{"name":"get_weather","arguments":{}}\n```', 'call', MSG_TOOLS],
  // DSML dialect
  ['<｜DSML｜invoke name="get_weather">\n<｜DSML｜parameter name="city">Hanoi</｜DSML｜parameter>\n</｜DSML｜invoke>', 'call', MSG_TOOLS],
  ['<|DSML|invoke name="search_web"><|DSML|parameter name="q">rust</|DSML|parameter></|DSML|invoke>', 'call', MSG_TOOLS],
  ['<｜DSML｜calls><｜DSML｜invoke name="get_weather">{"city":"X"}</｜DSML｜invoke></｜DSML｜calls>', 'call', MSG_TOOLS],
  // non-string / edge text
  [null, 'call', MSG_TOOLS],
  [42, 'call', MSG_TOOLS],
  [{}, 'call', MSG_TOOLS],
  ['<tool>', 'call', MSG_TOOLS],                                        // unterminated
  ['</tool>', 'call', MSG_TOOLS],
  ['<tool_call', 'call', MSG_TOOLS],                                    // truncated open
  ['text <TOOL>{"name":"x"}</TOOL> more', 'call', MSG_TOOLS],           // case-sensitive
  ['<tool>{"name":"a"}</tool><tool>{"name":"b"}</tool>', 'call2', MSG_TOOLS],
  ['<tool>{"name":"a"}</tool>', undefined, MSG_TOOLS],                  // default idSeed
  ['<tool>{"name":"a"}</tool>', null, MSG_TOOLS],                       // null idSeed
  ['<tool>{"name":"a"}</tool>', 7, MSG_TOOLS],
  ['<tool>{"name":"a"}</tool>', 'call', null],                          // no requested tools
  ['<tool>{"name":"a"}</tool>', 'call', 'x'],
  ['<tool>{"name":"a"}</tool>', 'call', TOOLS_NONAME],
  ['<tool>{"name":"  spaced  ","arguments":{}}</tool>', 'call', MSG_TOOLS],
  ['<tool>{"name":"a\\u0041","arguments":{}}</tool>', 'call', MSG_TOOLS], // escape in name
  ['<tool>  {"name":"spaced","arguments":{}}  </tool>', 'call', MSG_TOOLS], // inner whitespace
  ['<tool>{"name":"x","arguments":{"nested":{"deep":[1,2,{"z":null}]}}}</tool>', 'seed', MSG_TOOLS],
  ['<tool>{"name":"x","arguments":{"_nonce":"zznonce01"}}</tool>', 'call', MSG_TOOLS], // _nonce inside arguments ok
]) push('parseToolCallsFromText', [text, idSeed, req, ENT]);
// entropy variants on a nonce-sensitive case (deterministic nonces only —
// a missing/non-string nonce makes the oracle fall back to Math.random)
push('parseToolCallsFromText', ['<tool>{"name":"get_weather","arguments":{},"_nonce":"zznonce01"}</tool>', 'call', MSG_TOOLS, ENT2]);
push('parseToolCallsFromText', ['<tool>{"name":"get_weather","arguments":{},"_nonce":"zznonce01"}</tool>', 'call', MSG_TOOLS, { nonce: 'othernonce', now: 1 }]);
push('parseToolCallsFromText', ['<tool>{"name":"get_weather","arguments":{}}</tool>', 'call', MSG_TOOLS, ENT]);

// --- prepareToolMessages ------------------------------------------------------------
const MSGS = [
  { role: 'system', content: 'sys' },
  { role: 'user', content: 'hello' },
  { role: 'assistant', content: 'hi' },
];
const MSGS_ARR = [
  { role: 'user', content: [{ type: 'text', text: 'part1' }] },
  { role: 'user', content: 'last user' },
];
const MSGS_NOUSER = [{ role: 'system', content: 's' }, { role: 'assistant', content: 'a' }];
const MSGS_NUMCONTENT = [{ role: 'user', content: 42 }, { role: 'user', content: 'second' }];
for (const [body, msgs] of [
  [{}, MSGS],
  [{ tools: [] }, MSGS],
  [{ tools: 'x' }, MSGS],
  [{ tools: TOOLS_A }, MSGS],
  [{ tools: TOOLS_A }, MSGS_ARR],
  [{ tools: TOOLS_A }, MSGS_NOUSER],
  [{ tools: TOOLS_A }, MSGS_NUMCONTENT],
  [{ tools: TOOLS_NONAME }, MSGS],
  [{ tools: TOOLS_A }, []],
  [{ tools: TOOLS_A }, 'notarray'],
  [{ tools: TOOLS_A }, null],
  [null, MSGS],
  [undefined, MSGS],
  ['x', MSGS],
  [{ tools: TOOLS_WEIRD }, MSGS],
  [{ tools: TOOLS_A }, [{ role: 'user' }, { role: 'user', content: null }]],
]) push('prepareToolMessages', [body, msgs, ENT]);
push('prepareToolMessages', [{ tools: TOOLS_A }, MSGS, ENT2]);

// --- buildToolAwareResult -------------------------------------------------------------
for (const [raw, req, idSeed] of [
  ['plain text', MSG_TOOLS, 'call'],
  ['pre <tool>{"name":"get_weather","arguments":{"a":1}}</tool> post', MSG_TOOLS, 'call'],
  ['pre <tool>{"name":"get_weather"}</tool> post', MSG_TOOLS, 'seed-x'],
  ['<tool>{bad}</tool> stays', MSG_TOOLS, 'call'],
  ['no tags here', null, 'call'],
  ['<tool>{"name":"a"}</tool>', null, undefined],
  ['<tool>{"name":"a"}</tool>', MSG_TOOLS, null],
  [42, MSG_TOOLS, 'call'],
  [null, MSG_TOOLS, 'call'],
]) push('buildToolAwareResult', [raw, req, idSeed, ENT]);
push('buildToolAwareResult', ['<tool>{"name":"a"}</tool>', null, 'call', ENT2]);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), out.join('\n') + '\n');
console.log('wrote', out.length, 'cases');
