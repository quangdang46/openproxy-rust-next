// Fuzz parity: random structure soups through all 7 exports, orig vs adapter.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/grok-web-tools.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/grok-web-tools.js');

let seed = 0x9e3779b9;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; return seed / 0x100000000; }
function pick(a) { return a[Math.floor(rnd() * a.length)]; }

const NAMES = ['bash', 'shell', 'read', 'read_file', 'web_search', 'websearch', 'fetch_url', 'webfetch', 'browse_page', 'memory_search', 'mcp_tool', 'task_agent', 'edit_file', 'glob', 'grep', 'a', 'Bash', ''];
const DESC = ['', 'run shell commands', 'read files from disk', 'search the web', 'mcp upstream registry oauth', 'context memories notes', 'fetch url browse page', 'edit write patch modify', 'task agent delegate subagent', 'glob grep file search'];
const PROPS = [[], ['command'], ['cmd'], ['filePath'], ['file_path'], ['path'], ['query'], ['search'], ['url'], ['uri'], ['input'], ['command', 'description'], ['query', 'url'], ['0', '1'], ['x', 'y', 'z']];
const REQ = [[], ['command'], ['query'], ['path', 'missing'], ['description'], ['reason'], ['input'], [5], ['url', null]];
const STRS = ['', ' ', 'x', 'run ls', 'https://a.b/c', 'fetch the url please', 'bash shell terminal', 'read file now', '{"a":1}', '<tool_call>{"name":"bash"}</tool_call>', 'CLIENT_TOOLS: z\n\nw', '💥', 'a\u0000b', 'line\nbreak', '  trim  '];
// NOTE: no Date in VALS — String(date)/`${date}` → Date.prototype.toString is
// timezone-bound (documented divergence, same class as modeSelection $date).
const VALS = [undefined, null, true, false, 0, -0, 1, 1.5, NaN, Infinity, '', 'x', 'bash', [], [1, 'a'], {}, { a: 1 }, { toString: undefined }, new Map([['k', 1]]), new Set(['s']), Buffer.from('hi'), new Uint8Array([65, 66])];

function randTool() {
  const r = rnd();
  if (r < 0.05) return pick(VALS);
  const name = pick(NAMES);
  const t = { type: pick(['function', 'function', 'function', 'other', 5, undefined]) };
  const fn = {};
  if (rnd() < 0.9) fn.name = rnd() < 0.1 ? pick(VALS.filter(v => typeof v !== 'string' || v.length < 3)) : name;
  if (rnd() < 0.6) fn.description = pick(DESC);
  if (rnd() < 0.8) {
    const props = {};
    for (const p of pick(PROPS)) props[p] = { type: 'string' };
    fn.parameters = rnd() < 0.1 ? pick(VALS) : { type: 'object', properties: props, required: pick(REQ) };
  } else fn.parameters = pick(VALS);
  if (rnd() < 0.05) fn.arguments = '{"x":1}';
  t.function = rnd() < 0.05 ? pick(VALS) : fn;
  return t;
}

function randMessage() {
  const r = rnd();
  if (r < 0.08) return pick(VALS);
  const m = {};
  m.role = pick(['user', 'assistant', 'system', 'developer', 'tool', '', 5, undefined, null]);
  const cr = rnd();
  if (cr < 0.5) m.content = pick(STRS);
  else if (cr < 0.7) m.content = [pick(STRS), { type: 'text', text: pick(STRS) }, { text: pick(VALS) }, null, 5];
  else if (cr < 0.8) m.content = pick(VALS);
  if (rnd() < 0.4) {
    const n = Math.floor(rnd() * 3);
    m.tool_calls = Array.from({ length: n }, () => {
      const c = {};
      if (rnd() < 0.8) c.id = pick(STRS);
      if (rnd() < 0.9) {
        const f = {};
        if (rnd() < 0.9) f.name = pick([...NAMES, 5, undefined, null]);
        f.arguments = pick(['{}', '{"a":1}', 'bad', '[1,2]', '"str"', '5', null, undefined, { x: 1 }, 42]);
        c.function = rnd() < 0.05 ? pick(VALS) : f;
      } else c.function = pick(VALS);
      return rnd() < 0.05 ? pick(VALS) : c;
    });
    if (rnd() < 0.05) m.tool_calls = pick(VALS);
  }
  if (rnd() < 0.3) { m.name = pick(NAMES); m.tool_call_id = pick(STRS); }
  return m;
}

function randBody() {
  const r = rnd();
  if (r < 0.06) return pick(VALS);
  const b = {};
  if (rnd() < 0.9) b.tools = Array.from({ length: Math.floor(rnd() * 6) }, randTool);
  if (rnd() < 0.1) b.tools = pick(VALS);
  if (rnd() < 0.9) b.messages = Array.from({ length: Math.floor(rnd() * 6) }, randMessage);
  if (rnd() < 0.1) b.messages = pick(VALS);
  if (rnd() < 0.3) b.tool_choice = pick(['auto', 'none', 'required', { type: 'function', function: { name: pick(NAMES) } }, { function: { name: 5 } }, 5, null, 'x']);
  return b;
}

function randRegistry() {
  // build via orig to get real Map/Set, sometimes corrupt fields
  const b = randBody();
  try {
    const reg = orig.buildToolRegistry(b);
    if (rnd() < 0.15) reg.completedToolCalls = pick(VALS);
    if (rnd() < 0.1) reg.toolsByName = pick(VALS);
    if (rnd() < 0.1) reg.executedToolKeys = pick(VALS);
    if (rnd() < 0.1) reg.enabled = pick(VALS);
    if (rnd() < 0.1) reg.lastUserText = pick(VALS);
    return reg;
  } catch { return { enabled: pick([true, false, 1, 'x']), toolsByName: new Map(), lastUserText: '', executedToolKeys: new Set(), completedToolCalls: [] }; }
}

function randCard() {
  const r = rnd();
  if (r < 0.08) return pick(VALS);
  const c = {};
  for (const k of ['bash', 'readFile', 'read_file', 'webSearch', 'browsePage', 'browse_page']) {
    if (rnd() < 0.3) {
      const inner = {};
      if (rnd() < 0.85) inner.args = rnd() < 0.1 ? pick(VALS) : Object.fromEntries(
        Array.from({ length: Math.floor(rnd() * 4) }, () => [pick(['command', 'cmd', 'path', 'filePath', 'file_path', 'query', 'search', 'url', 'uri', 'input', 'x']), pick(STRS.concat([1, {}, null]))]));
      if (rnd() < 0.1) inner.args = pick(STRS);
      c[k] = rnd() < 0.05 ? pick(VALS) : inner;
    }
  }
  return c;
}

function randMarkupText() {
  const r = rnd();
  if (r < 0.15) return pick(STRS);
  if (r < 0.3) return pick(VALS);
  const names = pick(NAMES);
  const inner = `{"name":${JSON.stringify(names)}${rnd() < 0.7 ? `,"arguments":${pick(['{}', '{"command":"ls"}', '"x"', 'bad', '5', 'null', '[1]'])}` : ''}${rnd() < 0.5 ? `,"id":"${pick(STRS).slice(0, 10)}"` : ''}}`;
  const blocks = Array.from({ length: 1 + Math.floor(rnd() * 3) }, () =>
    `<tool_call>${rnd() < 0.2 ? ' ' : ''}${inner}${rnd() < 0.2 ? ' ' : ''}</tool_call>`).join(rnd() < 0.5 ? '' : ' mid ');
  return pick(['pre ', '']) + blocks + pick([' post', '']);
}

function outcome(fn, ...args) {
  try { return { ok: true, value: fn(...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function normUuid(v) {
  // normalize nondeterministic call_<uuid> ids for comparison
  return JSON.parse(JSON.stringify(v, (k, x) => typeof x === 'string' && /^call_[0-9a-f-]{36}$/.test(x) ? 'call_*' : x));
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const ITERS = Number(process.env.FUZZ_ITERS || 40000);
let pass = 0, fail = 0;
const fails = [];
const regs = [];
for (let i = 0; i < 30; i++) regs.push(randRegistry());

for (let it = 0; it < ITERS; it++) {
  const which = it % 7;
  let name, args, ro, ra;
  if (which === 0) {
    name = 'buildToolRegistry';
    args = [randBody()];
  } else if (which === 1) {
    name = 'buildClientToolManifest';
    args = [pick(regs), pick([undefined, null, 'auto', 'none', 'required', { function: { name: pick(NAMES) } }, 5])];
  } else if (which === 2) {
    name = 'buildGrokMessage';
    args = [pick([randBody()?.messages, pick(VALS), Array.from({ length: Math.floor(rnd() * 5) }, randMessage)]), pick(regs), pick([undefined, 'auto', 'none', 5])];
  } else if (which === 3) {
    name = 'mapNativeToolCard';
    args = [randCard(), pick([undefined, '', 'call_x', 5]), pick(regs)];
  } else if (which === 4) {
    name = 'parseClientToolCallMarkup';
    args = [randMarkupText(), pick(regs)];
  } else if (which === 5) {
    name = 'hasOpenToolCallMarkup';
    args = [pick(STRS.concat(VALS))];
  } else {
    name = 'stripClientToolManifest';
    args = [pick(STRS.concat(VALS))];
  }
  ro = outcome(orig[name], ...args);
  ra = outcome(adapter[name], ...args);
  // normalize uuid nondeterminism
  if (ro.ok) ro.value = normUuid(ro.value);
  if (ra.ok) ra.value = normUuid(ra.value);
  if (eq(ra, ro)) { pass++; continue; }
  fail++;
  if (fails.length < 10) {
    fails.push({ it, name, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? String(v) : v)?.slice(0, 400), got: JSON.stringify(ra)?.slice(0, 300), want: JSON.stringify(ro)?.slice(0, 300) });
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail / ${ITERS}`);
for (const f of fails) console.log('FAIL it' + f.it, f.name, '\n args:', f.args, '\n got :', f.got, '\n want:', f.want);
process.exit(fail ? 1 : 0);
