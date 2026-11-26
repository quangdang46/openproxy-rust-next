// Fuzz parity: random JS-value soups through all four ported exports.
// Run from rust/claude-cloaking/: node fuzz-parity.mjs [iterations]
import { inspect } from 'node:util';

const orig = await import('../../js/9router/open-sse/utils/.claudeCloaking.orig.js');
const rust = await import('../../js/9router/open-sse/utils/claudeCloaking.js');

const N = Number(process.argv[2] || 20000);
let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 0x100000000;
const pick = a => a[Math.floor(rnd() * a.length)];

const LONE = 'x\uD800y';
const strs = ['', 'a', 'abc', '_ide', 'a_ide', 'Task', 'Bash', 'tool_use', 'tool_result',
  'tool_reference', 'content_block_start', 'claude:', 'CLAUDE:x', '{"session_id":"s"}',
  '{bad', 'héllo', LONE, '  pad  ', 'x_ide_ide', 'undefined_ide', 'null_ide'];
const scalars = [undefined, null, true, false, 0, 1, -1, 1.5, NaN, Infinity, -Infinity,
  0n, 5n, '', ...strs];

function randVal(depth) {
  const r = rnd();
  if (depth <= 0 || r < 0.45) return pick(scalars);
  if (r < 0.75) {
    const n = Math.floor(rnd() * 4);
    return Array.from({ length: n }, () => randVal(depth - 1));
  }
  const n = Math.floor(rnd() * 5);
  const o = {};
  const keys = ['type', 'name', 'content', 'tool_name', 'tools', 'messages', 'tool_choice',
    'session_id', 'text', 'length', 'extra', 'role', 'content_block', 'index', 'a', '0'];
  for (let i = 0; i < n; i++) o[pick(keys) + (rnd() < 0.3 ? i : '')] = randVal(depth - 1);
  return o;
}

function randTool() {
  const r = rnd();
  if (r < 0.15) return pick(scalars);
  const t = {};
  if (rnd() < 0.8) t.name = pick([...strs, 1, null, undefined, true, {}, []]);
  if (rnd() < 0.3) t.type = pick([undefined, null, '', 0, false, 'server', 'builtin', 1]);
  if (rnd() < 0.3) t.extra = randVal(1);
  return t;
}

function randBlock() {
  const r = rnd();
  if (r < 0.1) return pick([null, undefined, 5, 'x']);
  const b = {};
  const ty = pick(['tool_use', 'tool_result', 'tool_reference', 'text', undefined, 5, '']);
  if (ty !== undefined) b.type = ty;
  if (rnd() < 0.7) b.name = pick([...strs, 1, null, undefined, {}]);
  if (rnd() < 0.4) b.tool_name = pick([...strs, 1, null, undefined]);
  if (rnd() < 0.5) {
    const n = Math.floor(rnd() * 3);
    b.content = rnd() < 0.6 ? Array.from({ length: n }, randBlock) : pick(scalars);
  }
  if (rnd() < 0.3) b.text = pick(strs);
  return b;
}

function randBody() {
  const r = rnd();
  if (r < 0.1) return pick(scalars);
  const b = {};
  if (rnd() < 0.85) {
    const n = Math.floor(rnd() * 5);
    const tools = rnd();
    if (tools < 0.7) b.tools = Array.from({ length: n }, randTool);
    else if (tools < 0.8) b.tools = pick([strs, scalars.filter(x => typeof x !== 'object' || x === null).slice(0, 8)]);
    else if (tools < 0.9) b.tools = { length: Math.floor(rnd() * 3) };
    else b.tools = randVal(1);
  }
  if (rnd() < 0.7) {
    const n = Math.floor(rnd() * 4);
    const m = rnd();
    if (m < 0.7) b.messages = Array.from({ length: n }, () => {
      const msg = rnd() < 0.8 ? { role: pick(['user', 'assistant', 'tool']), content: Array.from({ length: Math.floor(rnd() * 3) }, randBlock) } : randVal(1);
      return msg;
    });
    else b.messages = pick([strs, scalars.filter(x => typeof x !== 'object' || x === null).slice(0, 10), new Map(), new Set([1]), new Uint8Array([1, 2])]);
  }
  if (rnd() < 0.3) b.tool_choice = rnd() < 0.6 ? { type: pick(['tool', 'auto', 'any']), name: pick([...strs, 1, undefined]) } : pick(scalars);
  if (rnd() < 0.3) b.system = pick([strs, [{ type: 'text', text: 'x' }], 5, null]);
  if (rnd() < 0.3) b.extra = randVal(2);
  return b;
}

function randMapArg() {
  const r = rnd();
  if (r < 0.4) {
    const n = Math.floor(rnd() * 4);
    return new Map(Array.from({ length: n }, () => [pick(strs) + '_ide', pick([...strs, 1, null, undefined, {}, []])]));
  }
  if (r < 0.55) return new Set(Array.from({ length: Math.floor(rnd() * 4) }, () => pick(strs) + '_ide'));
  if (r < 0.7) return pick([undefined, null, {}, [], 'x', 5, true]);
  try { return orig.cloakClaudeTools(randBody()).toolNameMap; } catch { return null; }
}

function deepEq(a, b) {
  if (Object.is(a, b)) return true;
  if (typeof a === 'number' && typeof b === 'number' && Number.isNaN(a) && Number.isNaN(b)) return true;
  if (a instanceof Map || b instanceof Map) {
    if (!(a instanceof Map && b instanceof Map) || a.size !== b.size) return false;
    const ea = [...a.entries()], eb = [...b.entries()];
    return ea.every(([k, v], i) => deepEq(k, eb[i][0]) && deepEq(v, eb[i][1]));
  }
  if (a instanceof Set || b instanceof Set) {
    if (!(a instanceof Set && b instanceof Set) || a.size !== b.size) return false;
    return [...a].every(x => [...b].some(y => deepEq(x, y)));
  }
  if (Array.isArray(a) || Array.isArray(b)) {
    return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((x, i) => deepEq(x, b[i]));
  }
  const aView = ArrayBuffer.isView(a), bView = ArrayBuffer.isView(b);
  if (aView || bView) {
    if (!(aView && bView) || a.constructor !== b.constructor || a.length !== b.length) return false;
    return [...a].every((x, i) => x === b[i]);
  }
  if (a && b && typeof a === 'object' && typeof b === 'object') {
    const ka = Object.keys(a), kb = Object.keys(b);
    return ka.length === kb.length && ka.every(k => Object.prototype.hasOwnProperty.call(b, k) && deepEq(a[k], b[k]));
  }
  return false;
}

let pass = 0, fail = 0;
const fails = [];
const norm = s => s.replace(/[\uD800-\uDFFF]/g, '�');
function outcome(fn, ...args) {
  try { return { v: fn(...args) }; } catch (e) { return { e }; }
}
function check(name, args) {
  const a = outcome((...x) => orig[name](...x), ...args);
  const b = outcome((...x) => rust[name](...x), ...args);
  const same = (a.e || b.e)
    ? (a.e && b.e && a.e.constructor === b.e.constructor && norm(a.e.message) === norm(b.e.message))
    : deepEq(a.v, b.v);
  if (same) { pass++; return; }
  fail++;
  if (fails.length < 40) fails.push({ name, args: inspect(args, { depth: 6 }).slice(0, 300), sa: inspect(a.e ? a.e.message : a.v, { depth: 6 }).slice(0, 400), sb: inspect(b.e ? b.e.message : b.v, { depth: 6 }).slice(0, 400) });
}

for (let i = 0; i < N; i++) {
  check('extractClaudeSessionIdFromUserId', [randVal(3)]);
  const body = randBody();
  check('cloakClaudeTools', [body]);
  check('decloakToolNames', [randVal(3), randMapArg()]);
  check('decloakStreamChunk', [randVal(3), randMapArg()]);
}

console.log(`${pass} pass, ${fail} fail (${N} iterations x4)`);
for (const f of fails) {
  console.log('\nFAIL', f.name, f.args);
  console.log('  orig:', f.sa);
  console.log('  rust:', f.sb);
}
process.exit(fail ? 1 : 0);
