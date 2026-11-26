// Fuzz parity: random inputs per export, original vs Rust adapter.
// Run from rust/account-fallback/: node fuzz-parity.mjs [n]
import { inspect } from 'node:util';

const N = Number(process.argv[2] || 4000);
const FIXED = Date.UTC(2025, 5, 15, 12, 0, 0);
const RealDate = Date;
globalThis.Date = new Proxy(RealDate, {
  get(t, p, r) { return p === 'now' ? () => FIXED : Reflect.get(t, p, r); },
  construct(t, args) { return args.length ? new RealDate(...args) : new RealDate(FIXED); },
});

const orig = await import('../../js/9router/open-sse/services/.accountFallback.orig.js');
const rust = await import('../../js/9router/open-sse/services/accountFallback.js');

// Deterministic PRNG.
let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32;
const ri = n => Math.floor(rnd() * n);
const pick = a => a[ri(a.length)];

const STRING_POOL = [
  '', 'a', 'rate limit', 'RATE LIMIT', 'quota exceeded', 'overloaded', 'capacity',
  'no credentials', 'request illegal', 'degraded', 'model is not supported when using codex with a chatgpt account',
  'context length', 'error', 'x'.repeat(50), 'rate\nlimit', '  spaces  ',
  'modelLock_x', 'modelLock___all', '__proto__', 'constructor',
  '2020-01-01T00:00:00.000Z', '2099-01-01T00:00:00.000Z', 'bad date', '2025-06-15T12:00:00.001Z',
  String.fromCharCode(0xd800), 'caf\u00e9', '\u4e2d\u6587',
];
const NUM_POOL = [undefined, null, 0, 1, -1, 2, 15, 16, 100, 429, 400, 401, 500, 0.5, -0.5,
  NaN, Infinity, -Infinity, 1e10, -1e10, 8.64e15, '3', 'x', '', true, false, [], {}, [1], 2n];

function randScalar() {
  const r = rnd();
  if (r < 0.45) return pick(STRING_POOL);
  if (r < 0.85) return pick(NUM_POOL);
  if (r < 0.93) return pick([{}, { a: 1 }, { message: 'rate limit' }, { rateLimitedUntil: pick(STRING_POOL) }, []]);
  return pick([new RealDate(FIXED + ri(200000) - 100000), new RealDate('invalid'), new RealDate(0)]);
}
function randString() {
  if (rnd() < 0.7) return pick(STRING_POOL);
  const n = ri(12);
  let s = '';
  for (let i = 0; i < n; i++) s += pick(STRING_POOL);
  return s || 'x';
}
function randDateStr() {
  const r = rnd();
  if (r < 0.4) return '2020-01-01T00:00:00.000Z';       // past
  if (r < 0.7) return '2099-01-01T00:00:00.000Z';       // far future
  if (r < 0.85) return new Date(FIXED + ri(200000) - 100000).toISOString(); // near now
  return pick(STRING_POOL);
}
function randAccount() {
  const a = {};
  if (rnd() < 0.8) a.id = pick(['a', 'b', 'c', 1, null, '']);
  if (rnd() < 0.6) a.rateLimitedUntil = rnd() < 0.8 ? randDateStr() : pick(NUM_POOL);
  if (rnd() < 0.4) a.backoffLevel = pick([0, 1, 3, 14, 15, 20, 'x', NaN, -1]);
  if (rnd() < 0.3) a.lastError = { status: 500 };
  if (rnd() < 0.3) a.status = pick(['active', 'error', 'disabled']);
  if (rnd() < 0.2) a['modelLock_m' + ri(3)] = randDateStr();
  if (rnd() < 0.1) a.modelLock___all = randDateStr();
  if (rnd() < 0.1) a.extra = randScalar();
  return a;
}
// Model-name args: strings/numbers/plain objects. Dates are excluded —
// `${date}` calls Date.toString() whose tz-name is platform-dependent.
function randModel() {
  const r = rnd();
  if (r < 0.7) return randString();
  if (r < 0.9) return pick(NUM_POOL);
  return pick([{}, { a: 1 }, []]);
}
function randConnection() {
  const c = {};
  const n = ri(4);
  for (let i = 0; i < n; i++) {
    const k = pick(['modelLock_a', 'modelLock_b', 'modelLock_', 'modelLockx', 'other', 'modelLock___all']);
    c[k] = rnd() < 0.8 ? randDateStr() : pick(NUM_POOL);
  }
  return c;
}

const cases = [];
for (let i = 0; i < N; i++) {
  const kind = ri(14);
  switch (kind) {
    case 0: cases.push(['getQuotaCooldown', [randScalar()]]); break;
    case 1: cases.push(['checkFallbackError', [pick(NUM_POOL), randString(), rnd() < 0.5 ? pick(NUM_POOL) : undefined, rnd() < 0.4 ? pick(['codex', 'nvidia', 'codebuddy-intl', 'openai', null, 5]) : undefined]]); break;
    case 2: cases.push(['isAccountUnavailable', [rnd() < 0.7 ? randDateStr() : randScalar()]]); break;
    case 3: cases.push(['getUnavailableUntil', [randScalar()]]); break;
    case 4: cases.push(['getEarliestRateLimitedUntil', [rnd() < 0.8 ? Array.from({ length: ri(4) }, randAccount) : randScalar()]]); break;
    case 5: cases.push(['formatRetryAfter', [rnd() < 0.8 ? randDateStr() : randScalar()]]); break;
    case 6: cases.push(['getModelLockKey', [randModel()]]); break;
    case 7: cases.push(['isModelLockActive', [rnd() < 0.7 ? randConnection() : randScalar(), randModel()]]); break;
    case 8: cases.push(['getEarliestModelLockUntil', [rnd() < 0.8 ? randConnection() : randScalar()]]); break;
    case 9: cases.push(['buildModelLockUpdate', [randModel(), randScalar()]]); break;
    case 10: cases.push(['buildClearModelLocksUpdate', [rnd() < 0.8 ? randConnection() : randScalar()]]); break;
    case 11: cases.push(['filterAvailableAccounts', [rnd() < 0.8 ? Array.from({ length: ri(4) }, randAccount) : randScalar(), rnd() < 0.7 ? pick(['a', 'b', null, 5, '']) : undefined]]); break;
    case 12: cases.push(['resetAccountState', [rnd() < 0.8 ? randAccount() : randScalar()]]); break;
    case 13: cases.push(['applyErrorState', [rnd() < 0.8 ? randAccount() : randScalar(), pick(NUM_POOL), rnd() < 0.7 ? randString() : randScalar()]]); break;
  }
}

let pass = 0, fail = 0;
const fails = [];
function outcome(fn, ...args) {
  try { return { v: fn(...args) }; } catch (e) { return { e }; }
}
function show(x) {
  if (x.e) {
    // Lone surrogates can't cross the Rust String boundary — V8 embeds them
    // raw in error messages; normalize both sides to U+FFFD for comparison.
    const msg = x.e.message.replace(/[\uD800-\uDFFF]/g, '\uFFFD');
    return `THROW:${x.e.constructor.name}:${msg}`;
  }
  return JSON.stringify(x.v, (k, v) => typeof v === 'bigint' ? `bigint:${v}` : v === undefined ? '__undef__' : v);
}
for (const [name, args] of cases) {
  const a = outcome(m => m[name](...args), orig);
  const b = outcome(m => m[name](...args), rust);
  if (show(a) === show(b)) { pass++; continue; }
  fail++;
  if (fails.length < 40) fails.push({ name, args: inspect(args, { depth: 4 }).slice(0, 250), sa: show(a).slice(0, 250), sb: show(b).slice(0, 250) });
}
console.log(`${pass}/${cases.length} fuzz parity`);
for (const f of fails) console.log(`--- ${f.name} ${f.args}\n  orig: ${f.sa}\n  rust: ${f.sb}`);
process.exit(fail ? 1 : 0);
