// Manual parity harness: original grok-web-tools.js vs adapter.
// Requires grok-web-tools.orig.js next to the adapter.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/grok-web-tools.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/grok-web-tools.js');

let pass = 0, fail = 0;
const fails = [];

function outcome(fn, ...args) {
  try { return { ok: true, value: fn(...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}
function check(name, got, want) {
  if (eq(got, want)) { pass++; return; }
  fail++;
  if (fails.length < 20) fails.push({ name, got: JSON.stringify(got)?.slice(0, 300), want: JSON.stringify(want)?.slice(0, 300) });
}

// ---- bodies / registries -------------------------------------------------------
const bodies = [
  undefined, null, {}, { tools: null }, { tools: 'x' }, { tools: [] },
  { tools: [{ type: 'function' }], messages: [] },
  { tools: [{ type: 'function', function: { name: '  ' } }], messages: [] },
  { tools: [{ type: 'function', function: { name: 'bash', description: 'run shell commands', parameters: { type: 'object', properties: { command: { type: 'string' } }, required: ['command'] } } }], messages: [{ role: 'user', content: 'run ls' }] },
  { tools: [
    { type: 'function', function: { name: 'web_search', description: 'search the web', parameters: { type: 'object', properties: { query: {} }, required: ['query'] } } },
    { type: 'function', function: { name: 'read_file', description: 'read files from disk', parameters: { type: 'object', properties: { filePath: {} } } } },
    { type: 'function', function: { name: 'fetch_url', description: 'fetch a URL', parameters: { type: 'object', properties: { url: {} } } } },
    { type: 'function', function: { name: 'memory_search', description: 'search memories', parameters: { type: 'object', properties: { query: {} } } } },
    { type: 'function', function: { name: 'mcp_tool', description: 'mcp upstream registry tool', parameters: {} } },
  ], messages: [
    { role: 'system', content: 'sys' },
    { role: 'user', content: 'please search the web for rust news' },
    { role: 'assistant', content: '', tool_calls: [
      { id: 'c1', function: { name: 'web_search', arguments: '{"query":"rust"}' } },
      { id: 'c2', function: { name: 'bash', arguments: 'not json' } },
      { id: 'c3', function: { name: 5, arguments: '[1,2]' } },
    ] },
    { role: 'tool', name: 'web_search', tool_call_id: 'c1', content: [{ type: 'text', text: 'result here' }] },
    { role: 'assistant', tool_calls: [{ function: { name: 'read_file', arguments: '{"filePath":"/a"}' } }] },
  ] },
  { tools: [{ type: 'function', function: { name: 'bash', parameters: {} } }], tool_choice: 'none', messages: [{ role: 'user', content: 'x' }] },
  { tools: [{ type: 'function', function: { name: 'bash', parameters: {} } }, { type: 'function', function: { name: 'other', parameters: {} } }], tool_choice: { type: 'function', function: { name: 'other' } }, messages: [] },
  { tools: [{ type: 'function', function: { name: 'a', description: 'd', parameters: { properties: { z: 1, a: 2, '10': 3, '2': 4 }, required: ['z', 5, 'a'] } } }], messages: [{ role: 'user', content: [{ type: 'text', text: 'part1' }, 'raw', { text: 'part2' }, { other: 1 }, null] }] },
  { tools: 'notarray', messages: 'notarray', tool_choice: { function: { name: 42 } } },
];

const registries = [];
for (const [i, b] of bodies.entries()) {
  const ro = outcome(orig.buildToolRegistry, b);
  const ra = outcome(adapter.buildToolRegistry, b);
  check(`buildToolRegistry[${i}]`, ra, ro);
  if (ro.ok) registries.push({ i, reg: ro.value });
}
// also feed a hand-built registry + edge registries
registries.push({ i: 'empty', reg: { enabled: false, toolsByName: new Map(), lastUserText: '', executedToolKeys: new Set(), completedToolCalls: [] } });
registries.push({ i: 'weird', reg: { enabled: true, toolsByName: { notAMap: 1 }, lastUserText: 5, executedToolKeys: undefined, completedToolCalls: 'str' } });

// ---- buildClientToolManifest -----------------------------------------------------
const toolChoices = [undefined, null, 'auto', 'none', 'required', { type: 'function', function: { name: 'bash' } }, 5, 'x'];
for (const { i, reg } of registries) {
  for (const [j, tc] of toolChoices.entries()) {
    check(`manifest r${i} tc${j}`, outcome(adapter.buildClientToolManifest, reg, tc), outcome(orig.buildClientToolManifest, reg, tc));
  }
}

// ---- buildGrokMessage --------------------------------------------------------------
const msgLists = [
  undefined, null, [], 'str', 5, {},
  [{ role: 'user', content: 'hello' }],
  [{ role: 'developer', content: 'dev' }, { role: 'user', content: 'u1' }, { role: 'assistant', content: 'a1', tool_calls: [{ id: 'x', function: { name: 'f', arguments: '{}' } }] }, { role: 'tool', name: 'f', tool_call_id: 'x', content: 'res' }, { role: 'user', content: 'u2' }],
  [{ role: 'tool', content: 'orphan tool' }, { role: 'user', content: 'real' }],
  [{ role: 'assistant', content: '', tool_calls: [null] }, { role: 'user', content: 'u' }],
  [{ role: 'assistant', tool_calls: [{ function: null }] }, { role: 'user', content: 'u' }],
  [{ role: 'assistant', content: '  ', tool_calls: [] }, { role: 'user', content: 'u' }],
  [{ role: 5, content: 'numrole' }, { role: 'user', content: 'u' }],
  'abc',
];
for (const { i, reg } of registries.slice(0, 8)) {
  for (const [j, m] of msgLists.entries()) {
    for (const tc of ['auto', undefined]) {
      check(`buildGrokMessage r${i} m${j} tc${tc}`, outcome(adapter.buildGrokMessage, m, reg, tc), outcome(orig.buildGrokMessage, m, reg, tc));
    }
  }
}

// ---- mapNativeToolCard --------------------------------------------------------------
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
  { bash: { args: { command: 'ls' } }, readFile: { args: { path: '/f' } }, webSearch: { args: { query: 'q' } } },
];
for (const { i, reg } of registries.slice(0, 6)) {
  for (const [j, c] of cards.entries()) {
    check(`mapCard r${i} c${j}`, outcome(adapter.mapNativeToolCard, c, 'call_fixed', reg), outcome(orig.mapNativeToolCard, c, 'call_fixed', reg));
  }
  // cardId falsy → uuid path: compare shape only
  const co = outcome(orig.mapNativeToolCard, cards[5], undefined, reg);
  const ca = outcome(adapter.mapNativeToolCard, cards[5], undefined, reg);
  const norm = v => v.ok ? { ...v.value, id: v.value?.id?.startsWith?.('call_') ? 'call_*' : v.value?.id } : v;
  check(`mapCard uuid r${i}`, ca.ok ? { ok: true, value: norm(ca) } : ca, co.ok ? { ok: true, value: norm(co) } : co);
}

// ---- parseClientToolCallMarkup -------------------------------------------------------
const texts = [
  undefined, null, '', 'no markup', '<tool_call>', '<tool_call>{}</tool_call>',
  '<tool_call>{"name":"bash","arguments":{"command":"ls"},"id":"fixed1"}</tool_call>',
  '<tool_call>{"name":"bash","arguments":"{\\"command\\":\\"ls\\"}"}</tool_call>',
  '<tool_call>{"name":"bash","arguments":"not json"}</tool_call>',
  '<tool_call>{"name":"unknown_tool","arguments":{}}</tool_call>',
  '<tool_call>{"name":"bash"}</tool_call><tool_call>{"name":"bash","arguments":{},"id":"i2"}</tool_call>',
  '<tool_call>  {"name":"web_search","arguments":{"query":"q"},"id":"s1"}  </tool_call>',
  'pre<tool_call>{"name":"bash","arguments":{},"id":"p1"}</tool_call>mid<tool_call>{bad</tool_call>post',
  5, {}, [], true,
];
for (const { i, reg } of registries.slice(0, 6)) {
  for (const [j, t] of texts.entries()) {
    check(`markup r${i} t${j}`, outcome(adapter.parseClientToolCallMarkup, t, reg), outcome(orig.parseClientToolCallMarkup, t, reg));
  }
}

// ---- hasOpenToolCallMarkup -------------------------------------------------------------
const openTexts = [undefined, null, '', 'x', '<tool', '<tool_', '<tool_call', '<tool_call>', '<tool_call x', 'a<tool_call', '</tool_call>', '<tool_call></tool_call>', 'text<tool_call', 5, {}, [], '<TOOL'];
for (const [j, t] of openTexts.entries()) {
  check(`hasOpen[${j}]`, outcome(adapter.hasOpenToolCallMarkup, t), outcome(orig.hasOpenToolCallMarkup, t));
}

// ---- stripClientToolManifest -------------------------------------------------------------
const stripTexts = [undefined, null, '', 'plain', 'CLIENT_TOOLS: x', 'a CLIENT_TOOLS: b\n\nc', 'CLIENT_TOOLS: l1\nl2\n\nrest', 'CLIENT_TOOLS: a\n\nb\n\nc', 'xCLIENT_TOOLS: y', 'CLIENT_TOOLS:', 5, {}, 'CLIENT_TOOLS:  trail', 'pre CLIENT_TOOLS: mid\n\n post tail'];
for (const [j, t] of stripTexts.entries()) {
  check(`strip[${j}]`, outcome(adapter.stripClientToolManifest, t), outcome(orig.stripClientToolManifest, t));
}

console.log(`parity: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log('FAIL', f.name, '\n  got :', f.got, '\n  want:', f.want);
process.exit(fail ? 1 : 0);
