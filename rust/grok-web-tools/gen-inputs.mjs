// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Deterministic: no crypto.randomUUID paths (cardId/id always supplied),
// no Date objects (tz-bound Date.prototype.toString divergence).
import { writeFileSync } from 'node:fs';
import * as orig from '../../js/9router/open-sse/executors/grok-web-tools.orig.js';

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
  if (v && typeof v === 'object') {
    const o = {};
    for (const [k, x] of Object.entries(v)) {
      if (!k.isWellFormed()) continue;
      o[k] = enc(x);
    }
    return o;
  }
  return v;
};

const lines = [];
const push = (fn, args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

// ---- bodies for buildToolRegistry ----------------------------------------------
const mkTool = (name, desc, props, required) => ({
  type: 'function',
  function: {
    name,
    ...(desc !== undefined ? { description: desc } : {}),
    parameters: { type: 'object', properties: props || {}, ...(required ? { required } : {}) },
  },
});
const bodies = [
  undefined, null, {}, { tools: null }, { tools: 'x' }, { tools: [] },
  { tools: [{ type: 'function' }], messages: [] },
  { tools: [{ type: 'function', function: { name: '  ' } }], messages: [] },
  { tools: [mkTool('bash', 'run shell commands', { command: { type: 'string' } }, ['command'])],
    messages: [{ role: 'user', content: 'run ls' }] },
  { tools: [
    mkTool('web_search', 'search the web', { query: {} }, ['query']),
    mkTool('read_file', 'read files from disk', { filePath: {} }),
    mkTool('fetch_url', 'fetch a URL', { url: {} }),
    mkTool('memory_search', 'search memories', { query: {} }),
    mkTool('mcp_tool', 'mcp upstream registry tool', {}),
    mkTool('edit_file', 'edit write patch', { path: {} }),
    mkTool('glob', 'glob grep file search', { pattern: {} }),
    mkTool('task_agent', 'task agent delegate', { prompt: {} }),
  ], messages: [
    { role: 'system', content: 'sys' },
    { role: 'user', content: 'please search the web for rust news at https://example.com' },
    { role: 'assistant', content: '', tool_calls: [
      { id: 'c1', function: { name: 'web_search', arguments: '{"query":"rust"}' } },
      { id: 'c2', function: { name: 'bash', arguments: 'not json' } },
      { id: 'c3', function: { name: 5, arguments: '[1,2]' } },
      { id: 'c4', function: { name: 'x', arguments: '{"a":{"b":[1,2,{"c":"d e"}]}}' } },
    ] },
    { role: 'tool', name: 'web_search', tool_call_id: 'c1', content: [{ type: 'text', text: 'result here' }] },
    { role: 'assistant', tool_calls: [{ function: { name: 'read_file', arguments: '{"filePath":"/a"}' } }] },
    { role: 'developer', content: 'dev note' },
  ] },
  { tools: [mkTool('bash', 'd', {})], tool_choice: 'none', messages: [{ role: 'user', content: 'x' }] },
  { tools: [mkTool('bash', 'd', {}), mkTool('other', 'd2', {})],
    tool_choice: { type: 'function', function: { name: 'other' } }, messages: [] },
  { tools: [mkTool('a', 'd', { z: {}, a: {}, '10': {}, '2': {} }, ['z', 5, 'a'])],
    messages: [{ role: 'user', content: [{ type: 'text', text: 'part1' }, 'raw', { text: 'part2' }, { other: 1 }, null, 5] }] },
  { tools: 'notarray', messages: 'notarray', tool_choice: { function: { name: 42 } } },
  { tools: [mkTool('Bash', 'SHell Terminal Command', { COMMAND: {}, Cmd: {} })], messages: [{ role: 'user', content: 'x' }] },
  { tools: [{ type: 'function', function: { name: 'n', parameters: null } }], messages: [] },
  { tools: [{ type: 'function', function: { name: 'n', parameters: 'str' } }], messages: [] },
  { tools: [{ type: 'function', function: { name: 'n', description: 5, parameters: [1, 2] } }], messages: [] },
  { tools: [{ type: 'function', function: { name: 'dup' } }, { type: 'function', function: { name: 'dup', description: 'second' } }], messages: [] },
];
for (const b of bodies) push('buildToolRegistry', [b]);

// ---- registries for downstream exports -------------------------------------------
const regs = [];
for (const b of bodies) {
  try { regs.push(orig.buildToolRegistry(b)); } catch { regs.push(null); }
}
regs.push({ enabled: false, toolsByName: new Map(), lastUserText: '', executedToolKeys: new Set(), completedToolCalls: [] });
regs.push({ enabled: true, toolsByName: new Map([['bash', { name: 'bash', description: 'run', parameters: { properties: { command: {} }, required: ['command'] } }]]), lastUserText: 'fetch https://x.com now', executedToolKeys: new Set(['bash({"command":"ls"})'.replace('\\"', '"')]), completedToolCalls: ['bash(ls)'] });
regs.push({ enabled: true, toolsByName: new Map([['a', { name: 'a' }], ['b', { name: 'b', parameters: { properties: { url: {}, uri: {} } } }]]), lastUserText: '', executedToolKeys: new Set(), completedToolCalls: [] });

const toolChoices = [undefined, null, 'auto', 'none', 'required', { type: 'function', function: { name: 'bash' } }, { function: { name: 5 } }, 5, 'x', { function: {} }];
for (const [i, r] of regs.entries()) {
  for (const tc of toolChoices) push('buildClientToolManifest', [r, tc]);
}

// ---- buildGrokMessage ---------------------------------------------------------------
const msgLists = [
  undefined, null, [], 'str', 5, {},
  [{ role: 'user', content: 'hello' }],
  [{ role: 'developer', content: 'dev' }, { role: 'user', content: 'u1' },
    { role: 'assistant', content: 'a1', tool_calls: [{ id: 'x', function: { name: 'f', arguments: '{}' } }] },
    { role: 'tool', name: 'f', tool_call_id: 'x', content: 'res' }, { role: 'user', content: 'u2' }],
  [{ role: 'tool', content: 'orphan tool' }, { role: 'user', content: 'real' }],
  [{ role: 'assistant', content: '', tool_calls: [null] }, { role: 'user', content: 'u' }],
  [{ role: 'assistant', tool_calls: [{ function: null }] }, { role: 'user', content: 'u' }],
  [{ role: 'assistant', content: '  ', tool_calls: [] }, { role: 'user', content: 'u' }],
  [{ role: 5, content: 'numrole' }, { role: 'user', content: 'u' }],
  [{ role: 'assistant', tool_calls: [0, 's', { id: 1 }] }, { role: 'user', content: 'u' }],
  'abc', [{ content: ['a', { text: 'b' }, null] }, { role: 'assistant' }],
];
for (const [i, r] of regs.slice(0, 10).entries()) {
  for (const m of msgLists) for (const tc of ['auto', undefined, 'none']) {
    push('buildGrokMessage', [m, r, tc]);
  }
}

// ---- mapNativeToolCard ------------------------------------------------------------------
const cards = [
  undefined, null, {}, 'x', [],
  { bash: { args: { command: 'ls -la' } } },
  { bash: { args: { cmd: 'pwd', extra: 1 } } },
  { readFile: { args: { path: '/etc/hosts' } } },
  { read_file: { args: { file_path: 'a.txt' } } },
  { webSearch: { args: { query: 'rust' } } },
  { browsePage: { args: { url: 'https://x.com' } } },
  { browse_page: { args: { uri: 'https://y.com' } } },
  { bash: { args: 'notobject' }, readFile: { args: { path: '/f' } } },
  { bash: { args: { command: 'ls' } }, readFile: { args: { path: '/f' } }, webSearch: { args: { query: 'q' } }, browsePage: { args: { url: 'u' } } },
  { bash: { args: { description: 'x', reason: 'y' } } },
  { bash: { args: { input: 'only input' } } },
];
for (const [i, r] of regs.slice(0, 8).entries()) {
  for (const c of cards) for (const cid of ['call_fixed', '', 0, undefined]) {
    // skip uuid path: cardId falsy AND a card that would produce a call
    const wouldCall = c && typeof c === 'object' && !Array.isArray(c) &&
      (c.bash?.args || c.readFile?.args || c.read_file?.args || c.webSearch?.args || c.browsePage?.args || c.browse_page?.args);
    if (!cid && wouldCall) continue;
    push('mapNativeToolCard', [c, cid, r]);
  }
}

// ---- parseClientToolCallMarkup -------------------------------------------------------------
const texts = [
  undefined, null, '', 'no markup', '<tool_call>', '<tool_call>{}</tool_call>',
  '<tool_call>{"name":"bash","arguments":{"command":"ls"},"id":"fixed1"}</tool_call>',
  '<tool_call>{"name":"bash","arguments":"{\\"command\\":\\"ls\\"}"}</tool_call>',
  '<tool_call>{"name":"bash","arguments":"not json"}</tool_call>',
  '<tool_call>{"name":"unknown_tool","arguments":{}}</tool_call>',
  '<tool_call>{"name":"bash","arguments":{},"id":"i2"}</tool_call><tool_call>{"name":"bash","arguments":{"command":"x"},"id":"i3"}</tool_call>',
  '<tool_call>  {"name":"web_search","arguments":{"query":"q"},"id":"s1"}  </tool_call>',
  'pre<tool_call>{"name":"bash","arguments":{},"id":"p1"}</tool_call>mid<tool_call>{bad</tool_call>post',
  '<tool_call>{"name":"bash","id":"  "}</tool_call>',
  '<tool_call>{"name":"bash","arguments":5,"id":"n1"}</tool_call>',
  '<tool_call>{"name":"bash","arguments":[1,2],"id":"a1"}</tool_call>',
  '<tool_call>{"name":"bash","arguments":null,"id":"z1"}</tool_call>',
  5, {}, [], true, 'CLIENT_TOOLS: <tool_call>{"name":"bash","arguments":{},"id":"c9"}</tool_call>',
];
for (const [i, r] of regs.slice(0, 8).entries()) {
  for (const t of texts) push('parseClientToolCallMarkup', [t, r]);
}

// ---- hasOpenToolCallMarkup ---------------------------------------------------------------------
for (const t of [undefined, null, '', 'x', '<tool', '<tool_', '<tool_call', '<tool_call>', '<tool_call x', 'a<tool_call', '</tool_call>', '<tool_call></tool_call>', 'text<tool_call', 5, {}, [], '<TOOL', '<tool_callfoo', 'xx<tool_call\n']) {
  push('hasOpenToolCallMarkup', [t]);
}

// ---- stripClientToolManifest -----------------------------------------------------------------------
for (const t of [undefined, null, '', 'plain', 'CLIENT_TOOLS: x', 'a CLIENT_TOOLS: b\n\nc', 'CLIENT_TOOLS: l1\nl2\n\nrest', 'CLIENT_TOOLS: a\n\nb\n\nc', 'xCLIENT_TOOLS: y', 'CLIENT_TOOLS:', 'CLIENT_TOOLS:  trail', 'pre CLIENT_TOOLS: mid\n\n post tail', 'CLIENT_TOOLS: no newline end', 5, {}, 'a\nCLIENT_TOOLS: b', 'CLIENT_TOOLS: x\n\n', '\nCLIENT_TOOLS: y\n\nz']) {
  push('stripClientToolManifest', [t]);
}

writeFileSync('inputs.jsonl', lines.join(String.fromCharCode(10)) + String.fromCharCode(10));
console.log(lines.length, 'cases');
