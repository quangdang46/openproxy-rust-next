// Fuzz parity: random values through the ported thinkingLevels.js export plus
// the kiroEffortPath predicate (vs kiroConstants.resolveKiroEffortPath).
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/providers/.thinkingLevels.orig.js');
const adapter = await import('../../js/9router/open-sse/providers/thinkingLevels.js');
const kiroConsts = await import('../../js/9router/open-sse/config/kiroConstants.js');
const rustIndex = (await import('node:module')).createRequire(import.meta.url)('../../rust/thinking-levels/index.cjs');

let seed = 0x7c4e9a11;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function norm(v, seen = new Set()) {
  if (typeof v === 'function') return { $function: v.name || '' };
  if (v === null || typeof v !== 'object') return v;
  if (seen.has(v)) return '[Circular]';
  seen.add(v);
  if (v instanceof Date) return { $date: Number.isNaN(v.getTime()) ? 'Invalid' : v.toISOString() };
  if (Buffer.isBuffer(v)) return { $buffer: Array.from(v) };
  if (v instanceof Uint8Array) return { $bytes: Array.from(v) };
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [norm(k, seen), norm(x, seen)]) };
  if (v instanceof Set) return { $set: [...v].map((x) => norm(x, seen)) };
  if (Array.isArray(v)) return v.map((x) => norm(x, seen));
  const out = {};
  for (const [k, x] of Object.entries(v)) out[k] = norm(x, seen);
  return out;
}
function outcome(fn, ...args) {
  try { return { ok: true, value: norm(fn(...args)) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const words = ['gpt-5', 'gpt-5.6', 'gpt-5.6-sol', 'gpt-6-astra', 'o3', 'claude',
  'claude-opus-4-7', 'claude-sonnet-4-6', 'claude-opus-4.6', 'claude-haiku-4-5',
  'claude-3-5-sonnet', 'claude-4', 'anthropic/claude-opus-4-7', 'x/claude/y/2.5',
  'kiro', 'codex', 'opencode', 'codebuddy-cn', 'minimax-code', 'deepseek-v4.1-flash',
  'deepseek-v4.1-flash-free', 'gemini-4-pro', 'mimo-v2.6-pro', 'qwen3-max',
  'model(with-suffix)', 'model (high) ', 'a(b(c))', '(x)', '()', '( )',
  'toString', 'constructor', '__proto__', 'hasOwnProperty', 'valueOf',
  '💥', 'ſ', 'K', 'İ', 'ı', 'ß', '/', 'a/b/c', 'x/', '-', '--', '---',
  'gpt.5.6', 'claude.', '.claude', 'claude..opus', 'claude-3-7',
  'gpt-5-6', 'GPT-5.6', 'Claude-Opus-4-7', 'CLAUDE SONNET 4.5'];
const scalars = [undefined, null, true, false, 0, -0, 1, -1, 1.5, 0.125, 2.675,
  1e21, 1e20, NaN, Infinity, -Infinity, '', ' ', 'x', [], {}, [1, 2], [5],
  { a: 1 }, { toString: undefined }, { valueOf: undefined },
  { toString: null }, { toString: 5 }, { toString: 'x' }, { valueOf: 'x' },
  new Date(0), new Date('invalid'), new Map(), new Set([1]),
  Buffer.from('abc'), new Uint8Array([65]), /re/gi, 5n, -5n, 0n];

function randString() {
  if (rand() < 0.6) return pick(words);
  let s = '';
  const n = ri(14);
  for (let i = 0; i < n; i++) s += String.fromCharCode(32 + ri(95));
  if (rand() < 0.05) s += '\uD800';
  if (rand() < 0.1) s = s.replace(/-/g, '.');
  return s;
}
function randValue(depth) {
  const r = rand();
  if (depth > 2 || r < 0.6) {
    if (rand() < 0.6) return randString();
    return pick(scalars);
  }
  if (r < 0.85) {
    const o = {};
    const keys = ['a', 'id', 'model', 'toString', 'valueOf', 'reasoning',
      'thinkingFormat', 'thinkingCanDisable', ''];
    const n = ri(4);
    for (let i = 0; i < n; i++) o[pick(keys)] = randValue(depth + 1);
    return o;
  }
  return Array.from({ length: ri(4) }, () => randValue(depth + 1));
}

const N = parseInt(process.env.FUZZ_N || '60000', 10);
let pass = 0, fail = 0;
const fails = [];
const t0 = Date.now();
for (let i = 0; i < N; i++) {
  const p = randValue(0);
  const m = randValue(0);
  const checks = [
    ['getThinkingLevels', [p, m]],
    ['kiroEffortPath-direct', [m]],
  ];
  for (const [fn, args] of checks) {
    let got, want;
    if (fn === 'getThinkingLevels') {
      got = outcome(adapter.getThinkingLevels, ...args);
      want = outcome(orig.getThinkingLevels, ...args);
    } else {
      got = outcome(rustIndex.kiroEffortPath, ...args);
      want = outcome(kiroConsts.resolveKiroEffortPath, ...args);
    }
    if (eq(got, want)) pass++;
    else {
      fail++;
      if (fails.length < 40) fails.push({ fn, p: JSON.stringify(p)?.slice(0, 80), m: JSON.stringify(m)?.slice(0, 80), got: JSON.stringify(got)?.slice(0, 200), want: JSON.stringify(want)?.slice(0, 200) });
    }
  }
  if ((i + 1) % 10000 === 0) console.log(`${i + 1} checks, ${fail} fails, ${((Date.now() - t0) / 1000).toFixed(0)}s`);
}
console.log(`${pass}/${pass + fail} fuzz checks passed in ${((Date.now() - t0) / 1000).toFixed(0)}s`);
for (const f of fails) console.log('FAIL', JSON.stringify(f));
process.exit(fail ? 1 : 0);
