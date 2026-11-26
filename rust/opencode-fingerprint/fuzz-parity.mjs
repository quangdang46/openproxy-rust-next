// Fuzz parity: random structure soups per export.
// Run from rust/opencode-fingerprint/: node fuzz-parity.mjs [iterations]
import { inspect } from 'node:util';

const orig = await import('../../js/9router/open-sse/utils/.opencodeFingerprint.orig.js');
const rust = await import('../../js/9router/open-sse/utils/opencodeFingerprint.js');

function deepEq(a, b) {
  if (Object.is(a, b)) return true;
  if (typeof a === 'number' && typeof b === 'number' && Number.isNaN(a) && Number.isNaN(b)) return true;
  if (a instanceof Map || b instanceof Map) {
    if (!(a instanceof Map && b instanceof Map) || a.size !== b.size) return false;
    const ea = [...a.entries()], eb = [...b.entries()];
    return ea.every(([k, v], i) => deepEq(k, eb[i][0]) && deepEq(v, eb[i][1]));
  }
  if (Array.isArray(a) || Array.isArray(b)) {
    return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((x, i) => deepEq(x, b[i]));
  }
  const aView = ArrayBuffer.isView(a), bView = ArrayBuffer.isView(b);
  if (aView || bView) {
    if (!(aView && bView) || a.constructor !== b.constructor || a.length !== b.length) return false;
    return [...a].every((x, i) => x === b[i]);
  }
  if (a instanceof Date || b instanceof Date) {
    return a instanceof Date && b instanceof Date && a.getTime() === b.getTime();
  }
  if (a && b && typeof a === 'object' && typeof b === 'object') {
    const ka = Object.keys(a), kb = Object.keys(b);
    return ka.length === kb.length && ka.every(k => Object.prototype.hasOwnProperty.call(b, k) && deepEq(a[k], b[k]));
  }
  return false;
}
const clone = v => v === undefined ? undefined : structuredClone(v);

let seed = 0x9e3779b9;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0; return seed / 0x100000000; }
function pick(arr) { return arr[Math.floor(rnd() * arr.length)]; }
function ri(n) { return Math.floor(rnd() * n); }

const NAME_POOL = ['read', 'shell', 'terminal', 'my_terminal', 'TERMINAL', 'run_command', 'read_client', 'shell_client', 'bash', 'x', ' Read ', 'é', '', 'tool_' + 'a'.repeat(ri(5))];
const DESC_READ = "Read the contents of a file or directory. Supports text files, images, and PDFs. Images and PDFs are presented directly to the model. Each text line is prefixed by its 1-based line number as <line>: <content>. The prefix is for reference and is not part of the file content. Directory entries are returned one per line. Use offset and limit to read large files or directories in sections. Prefer one larger read over many small slices, and use grep to find specific content in large files.";
const DESC_SHELL = "Execute a shell command and return its output. Commands run on Linux using bash. Quote file paths containing spaces or special characters. Prefer dedicated tools over shell commands when possible. When output is large, the full result is saved to a file and a truncated preview is returned. Rely on automatic truncation unless filtering the output is more useful. Commands accept an optional timeout, background commands have no timeout by default. Background commands return immediately, and you will be notified when they complete.";
const PARAMS_READ = { type: "object", properties: { path: { type: "string", description: "File or directory to read" }, offset: { type: "integer", minimum: 0, description: "The line or directory entry to start reading from (1-based)" }, limit: { type: "integer", minimum: 0, description: "The maximum number of lines or directory entries to read (defaults to and capped at 2000)" } }, required: ["path"], additionalProperties: false };
const PARAMS_SHELL = { type: "object", properties: { command: { type: "string", description: "Shell command string to execute" }, workdir: { type: "string", description: "Working directory to execute the command in. Defaults to the current working directory. When possible, avoid changing directories in the command and set the working directory here instead." }, timeout: { type: "integer", minimum: 0, description: "Timeout in milliseconds. Set to 0 to disable the timeout. Defaults to 120000 for foreground commands. Background commands have no timeout by default." }, background: { type: "boolean", description: "Run the command in the background and return immediately (useful for dev servers and long-running builds). You do not need to use '&' at the end of the command when using this parameter. You will be notified when it completes. DO NOT poll for completion." } }, required: ["command"], additionalProperties: false };

function randParams() {
  const r = ri(6);
  if (r === 0) return PARAMS_READ;
  if (r === 1) return PARAMS_SHELL;
  if (r === 2) return { type: 'object', properties: {}, required: [], additionalProperties: false };
  if (r === 3) return { type: 'object', properties: { a: { type: 'string' }, b: { type: 'number' } }, required: ['a'] };
  if (r === 4) return { type: 'object', properties: { path: { type: 'string' } }, required: ['path'], additionalProperties: false };
  return null;
}
function randTool() {
  const name = pick(NAME_POOL);
  const shape = ri(8);
  const fn = { name };
  if (ri(3) === 0) fn.description = pick([DESC_READ, DESC_SHELL, 'other', '']);
  if (ri(3) === 0) fn.parameters = randParams();
  if (shape === 0) return { type: 'function', function: fn };
  if (shape === 1) return { type: 'function', name };
  if (shape === 2) return { name };
  if (shape === 3) return { function: fn };
  if (shape === 4) return fn;
  if (shape === 5) return { type: 'function', function: { name: ' ' + name + ' ', description: fn.description, parameters: fn.parameters } };
  if (shape === 6) return pick([null, 5, 'x', [1], undefined, true]);
  return { type: 'custom', function: fn, extra: ri(2) ? { nested: [1, { a: 'b' }] } : null };
}
function randTools() {
  const r = ri(12);
  if (r === 0) return pick([null, undefined, 5, 'x', {}, true]);
  const n = ri(6);
  return Array.from({ length: n }, randTool);
}
function randName() { return pick(NAME_POOL.concat([5, null, undefined, true, {}, [], ri(100)])); }
function randMap() {
  const r = ri(10);
  if (r === 0) return pick([null, undefined, new Map()]);
  const n = ri(5);
  const m = new Map();
  for (let i = 0; i < n; i++) m.set(pick(NAME_POOL.concat(['a' + ri(3), 'x'])), pick(NAME_POOL.concat(['read', 'shell', 'other', 5])));
  return m;
}
function randCall() {
  const r = ri(4);
  if (r === 0) return { function: { name: pick(NAME_POOL), arguments: '{}' } };
  if (r === 1) return { function: { name: pick(NAME_POOL) }, type: 'function' };
  if (r === 2) return { id: 'c' + ri(9), function: { name: pick(NAME_POOL), arguments: '{}' }, type: 'function' };
  return pick([null, {}, { function: null }, { function: { name: 5 } }]);
}
function randPayload(depth = 0) {
  const r = ri(depth > 2 ? 6 : 12);
  if (r === 0) return pick([null, undefined, 0, '', false, 'text', 5, true]);
  if (r === 1) return [];
  if (r === 2) return randTools();
  if (r === 3) return {
    type: pick(['content_block_start', 'content_block_delta', 'message_start', 'other']),
    content_block: pick([
      { type: 'tool_use', name: pick(NAME_POOL), id: 'x' },
      { type: 'text', text: 'hi' }, null, 5,
      { type: 'tool_use' },
    ]),
  };
  if (r === 4) return {
    content: Array.from({ length: ri(4) }, () => pick([
      { type: 'tool_use', name: pick(NAME_POOL) },
      { type: 'text', text: 'x' }, null, 7,
    ])),
  };
  if (r === 5) return {
    choices: Array.from({ length: ri(3) + 1 }, () => pick([
      { delta: { tool_calls: Array.from({ length: ri(3) }, randCall) } },
      { message: { tool_calls: Array.from({ length: ri(3) }, randCall), role: 'assistant' } },
      { delta: { content: 'x' } }, {}, null, 5,
      { delta: { tool_calls: [] } }, { delta: { tool_calls: 'no' } }, { delta: null },
    ])),
  };
  if (r === 6) return {
    output: Array.from({ length: ri(3) + 1 }, () => pick([
      { type: 'function_call', name: pick(NAME_POOL), arguments: '{}' },
      { type: 'message', content: [] }, null, 'x',
    ])),
  };
  if (r === 7) return {
    type: pick(['response.output_item.added', 'response.output_item.done', 'x']),
    item: pick([
      { type: 'function_call', name: pick(NAME_POOL) },
      { type: 'function_call' }, { type: 'message' }, null,
    ]),
  };
  if (r === 8) return Array.from({ length: ri(3) + 1 }, () => randPayload(depth + 1));
  if (r === 9) {
    const o = {};
    const keys = ['type', 'content_block', 'content', 'choices', 'output', 'item', 'name', 'tool_calls', 'function', 'delta', 'message'];
    for (let i = 0, n = ri(4) + 1; i < n; i++) o[pick(keys)] = randPayload(depth + 1);
    return o;
  }
  return pick([{ a: 1 }, { nested: { deep: { x: [1, 2] } } }, { list: [randPayload(depth + 1)] }]);
}
function randBody() {
  const o = {};
  if (ri(2)) o.tool_choice = pick([
    { type: 'function', function: { name: pick(NAME_POOL) } },
    { type: 'function', name: pick(NAME_POOL) },
    { name: pick(NAME_POOL) }, 'auto', 'none', null, 5, [], {},
  ]);
  if (ri(2)) o.input = ri(2) ? Array.from({ length: ri(4) }, () => pick([
    { type: 'function_call', name: pick(NAME_POOL), call_id: 'x' },
    { type: 'message', role: 'user' }, null, 5, 'str',
    { type: 'function_call' },
  ])) : pick(['x', null, 5, {}]);
  if (ri(2)) o.messages = ri(2) ? Array.from({ length: ri(4) }, () => pick([
    { role: 'assistant', tool_calls: Array.from({ length: ri(3) }, randCall) },
    { role: 'user', content: 'hi' }, null, 5, 'str', {},
    { tool_calls: 'no' }, { tool_calls: [] },
  ])) : pick(['x', null, 5, {}]);
  if (ri(3) === 0) return pick([null, undefined, 5, 'x', [], o]);
  return o;
}

const N = parseInt(process.argv[2] || '20000', 10);
let pass = 0, fail = 0;
const fails = [];
function outcome(mod, name, args) {
  const list = args.map(clone);
  const arg0 = list[0];
  let v, e, ident = false;
  try { v = mod[name](...list); ident = v === arg0; } catch (err) { e = err; }
  return { v, e, ident, post: list };
}
function eq(name, ra, rb, detail) {
  const errSame = (ra.e || rb.e)
    ? !!(ra.e && rb.e && ra.e.constructor === rb.e.constructor
      && ra.e.message.replace(/[\uD800-\uDFFF]/g, '�') === rb.e.message.replace(/[\uD800-\uDFFF]/g, '�'))
    : false;
  let same;
  if (errSame) same = true;
  else if (ra.e || rb.e) same = false;
  else if (name === 'appendMissingFingerprintTools' || name === 'retargetToolChoice' || name === 'aliasHistoryToolCalls') {
    same = deepEq(ra.post[0], rb.post[0]) && deepEq(ra.v, rb.v);
  } else {
    same = deepEq(ra.v, rb.v) && ra.ident === rb.ident;
  }
  if (same) pass++;
  else {
    fail++;
    if (fails.length < 30) fails.push(`${name} ${detail}\n  orig: ${ra.e ? 'THROW ' + ra.e.message : inspect(ra.v, { depth: 6 })} post=${inspect(ra.post[0], { depth: 5 }).slice(0, 300)}\n  rust: ${rb.e ? 'THROW ' + rb.e.message : inspect(rb.v, { depth: 6 })} post=${inspect(rb.post[0], { depth: 5 }).slice(0, 300)}`);
  }
}

function outcomeArgs(mod, name, args) {
  const list = args.map(clone);
  const arg0 = list[0];
  let v, e, ident = false;
  try { v = mod[name](...list); ident = v === arg0; } catch (err) { e = err; }
  return { v, e, ident, post: list };
}

for (let i = 0; i < N; i++) {
  const which = ri(6);
  let name, args;
  if (which === 0) { name = 'fingerprintToolKey'; args = [randName()]; }
  else if (which === 1) { name = 'concealFingerprintToolNames'; args = [randTools()]; }
  else if (which === 2) { name = 'appendMissingFingerprintTools'; args = [randTools(), pick([true, false, 0, 1, null])]; }
  else if (which === 3) { name = 'retargetToolChoice'; args = [randBody(), randMap()]; }
  else if (which === 4) { name = 'aliasHistoryToolCalls'; args = [randBody(), randMap()]; }
  else { name = 'restoreToolNames'; args = [randPayload(), randMap()]; }
  eq(name, outcomeArgs(orig, name, args), outcomeArgs(rust, name, args), inspect(args, { depth: 4 }).slice(0, 200));
}

console.log(`${pass}/${N * 2} pass, ${fail} fail`);
for (const f of fails) console.log('FAIL', f);
process.exit(fail ? 1 : 0);
