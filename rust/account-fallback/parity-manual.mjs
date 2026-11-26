// Manual parity harness: original accountFallback.js vs rust/account-fallback.
// Run from rust/account-fallback/: node parity-manual.mjs
// Requires .accountFallback.orig.js next to the adapter — regenerate with:
//   git show <rev-before-adapter>:js/9router/open-sse/services/accountFallback.js > js/9router/open-sse/services/.accountFallback.orig.js
//
// Date is stubbed to a fixed instant so Date.now()/new Date() are deterministic
// on BOTH sides (the adapter injects Date.now() into the Rust calls).
import { createRequire } from 'node:module';
import { inspect } from 'node:util';
const require = createRequire(import.meta.url);

const FIXED = Date.UTC(2025, 5, 15, 12, 0, 0); // 2025-06-15T12:00:00Z
const RealDate = Date;
// Proxy keeps `d instanceof Date` working (prototype lookup forwards to
// RealDate.prototype) while `new Date()`/`Date.now()` return the fixed instant.
globalThis.Date = new Proxy(RealDate, {
  get(t, p, r) {
    if (p === 'now') return () => FIXED;
    return Reflect.get(t, p, r);
  },
  construct(t, args) {
    return args.length ? new RealDate(...args) : new RealDate(FIXED);
  },
});

const orig = await import('../../js/9router/open-sse/services/.accountFallback.orig.js');
const rust = await import('../../js/9router/open-sse/services/accountFallback.js');

let pass = 0, fail = 0;
const fails = [];
function outcome(fn, ...args) {
  try { return { v: fn(...args) }; } catch (e) { return { e }; }
}
function show(x) {
  if (x.e) {
    const msg = x.e.message.replace(/[\uD800-\uDFFF]/g, '\uFFFD');
    return `THROW:${x.e.constructor.name}:${msg}`;
  }
  // Normalize nothing — FakeDate makes outputs deterministic.
  return JSON.stringify(x.v, (k, v) => typeof v === 'bigint' ? `bigint:${v}` : v === undefined ? '__undef__' : v);
}
function check(name, method, args) {
  const a = outcome(m => m[method](...args), orig);
  const b = outcome(m => m[method](...args), rust);
  if (show(a) === show(b)) { pass++; return; }
  fail++;
  if (fails.length < 60) fails.push({ name, args: inspect(args, { depth: 3 }).slice(0, 200), sa: show(a).slice(0, 300), sb: show(b).slice(0, 300) });
}

const PAST = '2020-01-01T00:00:00.000Z';
const FUTURE = '2099-01-01T00:00:00.000Z';
const PAST2 = '2021-06-01T00:00:00.000Z';
const FUTURE2 = '2030-03-04T05:06:07.000Z';

// ---------- getQuotaCooldown ----------
for (const bl of [
  undefined, null, 0, 1, 2, 3, 4, 5, 10, 14, 15, 16, 20, -1, -5, 0.5, 1.5, 2.7,
  NaN, Infinity, -Infinity, '3', 'abc', '', ' 5 ', '0x10', 'Infinity', '-2',
  true, false, {}, [], [2], [1, 2], 1e21, -1e21, Number.MAX_SAFE_INTEGER,
  9007199254740993, 2n, -2n, 0n,
]) check('getQuotaCooldown', 'getQuotaCooldown', [bl]);

// ---------- checkFallbackError ----------
const statuses = [
  undefined, null, 0, 200, 400, 401, 402, 403, 404, 405, 418, 429, 430, 499, 500, 503,
  '400', '429', 'abc', '', NaN, true, false, {}, [], [429], 429.0, 429.5,
];
const errTexts = [
  undefined, null, '', 'hello', 'RATE LIMIT exceeded', 'rate limit', 'Too Many Requests',
  'QUOTA exceeded', 'insufficient credit', 'credit balance is too low', 'capacity',
  'overloaded', 'no credentials', 'request not allowed', 'improperly formed request',
  'model is not supported when using codex with a chatgpt account',
  'request illegal', 'conversation id missing', 'degraded',
  'context length exceeded', 'invalid request', 'Unauthorized', 'payment required',
  'model not found', 'internal error', 'service unavailable',
  429, 0, true, {}, [], ['rate limit'], { message: 'rate limit' }, { toString: () => 'x' },
  'Rate Limit', 'RATE\nLIMIT', 'capacity issues', 'degraded performance',
];
const backoffs = [undefined, null, 0, 1, 2, 5, 14, 15, 16, -1, 0.5, '2', 'x', NaN, {}, [], true, 2n];
const providers = [undefined, null, '', 'openai', 'codex', 'codebuddy-intl', 'nvidia', 'CODEX', 5, {}, []];

// Full status × errorText sweep at default backoff/provider.
for (const s of statuses) for (const e of errTexts) {
  check('checkFallbackError', 'checkFallbackError', [s, e]);
}
// Provider × errorText sweep (status 500 so text rules decide).
for (const p of providers) for (const e of errTexts) {
  check('checkFallbackError', 'checkFallbackError', [500, e, 0, p]);
}
// Backoff level sweep on a backoff rule + a status rule.
for (const b of backoffs) {
  check('checkFallbackError', 'checkFallbackError', [429, 'rate limit', b]);
  check('checkFallbackError', 'checkFallbackError', [429, 'unrelated', b]);
  check('checkFallbackError', 'checkFallbackError', [401, 'unrelated', b]);
}
// Explicit provider=null vs undefined.
check('checkFallbackError', 'checkFallbackError', [500, 'degraded', 0, null]);
check('checkFallbackError', 'checkFallbackError', [500, 'degraded', 0, 'nvidia']);
check('checkFallbackError', 'checkFallbackError', [500, 'request illegal', 3, 'codebuddy-intl']);

// ---------- isAccountUnavailable ----------
for (const u of [
  undefined, null, 0, '', false, true, NaN, 'x', PAST, FUTURE, PAST2, FUTURE2,
  '2020-13-45', 'not a date', 0.5, -1, 1e20, 8.64e15, 8.64e15 + 1, -8.64e15,
  {}, [], [PAST], new RealDate(FIXED + 1000),
  new RealDate('invalid'), '2025-06-15T12:00:00.000Z', // exactly now → false
  '2025-06-15T12:00:00.001Z',                          // 1ms future → true
]) check('isAccountUnavailable', 'isAccountUnavailable', [u]);

// ---------- getUnavailableUntil ----------
for (const c of [
  undefined, null, 0, 1, -1, 0.5, 1000, 61000, 3600000, '5000', 'abc', '',
  true, false, {}, [], [100], NaN, Infinity, -Infinity, 2n, -2n, 1e21,
]) check('getUnavailableUntil', 'getUnavailableUntil', [c]);

// ---------- getEarliestRateLimitedUntil ----------
const acct = (rl, extra = {}) => ({ id: 'a', ...(rl !== undefined ? { rateLimitedUntil: rl } : {}), ...extra });
for (const accs of [
  undefined, null, 0, '', 'abc', {}, [], [null], [undefined], [5], ['x'],
  [acct()], [acct(null)], [acct('')], [acct(0)], [acct(false)], [acct(PAST)],
  [acct(FUTURE)], [acct(PAST), acct(FUTURE)], [acct(FUTURE), acct(FUTURE2)],
  [acct('bad'), acct(FUTURE)], [acct(NaN), acct(FUTURE)],
  [acct({}), acct(FUTURE)], [acct([PAST]), acct(FUTURE)],
  [acct(new RealDate(FIXED + 5000))], [acct(new RealDate('invalid'))],
  'ab', new Set([acct(FUTURE)]), new Map([[1, acct(FUTURE)]]),
  new Uint8Array([65, 66]), 5n,
]) check('getEarliestRateLimitedUntil', 'getEarliestRateLimitedUntil', [accs]);

// ---------- formatRetryAfter ----------
for (const r of [
  undefined, null, '', 0, false, 'x', 'bad date', PAST, FUTURE, PAST2, FUTURE2,
  '2025-06-15T12:00:00.000Z',   // exactly now → "reset after 0s"
  '2025-06-15T12:00:00.500Z',   // 500ms → ceil → 1s
  '2025-06-15T12:00:59.000Z',
  '2025-06-15T12:01:00.000Z',
  '2025-06-15T12:59:59.000Z',
  '2025-06-15T13:00:00.000Z',   // 1h
  '2025-06-15T13:00:01.000Z',
  '2025-06-16T14:00:00.000Z',   // 26h
  '2025-06-15T11:59:59.000Z',   // past → 0s
  0.5, -1, 1e20, NaN, new RealDate(FIXED + 61000), new RealDate('invalid'),
  {}, [], [FUTURE],
]) check('formatRetryAfter', 'formatRetryAfter', [r]);

// ---------- getModelLockKey ----------
for (const m of [
  undefined, null, '', 0, false, 'gpt-4', 'model with space', '',
  'line\nbreak', 'tab\there', 5, true, {}, [], [1],
  'modelLock_x', '__proto__', 'constructor', NaN,
]) check('getModelLockKey', 'getModelLockKey', [m]);

// ---------- isModelLockActive ----------
const conn = (entries) => Object.fromEntries(entries);
for (const [c, m] of [
  [undefined, 'x'], [null, 'x'], [5, 'x'], ['str', 'x'], [[], 'x'],
  [{}, 'x'], [{}, null], [{}, undefined], [{}, ''],
  [conn([['modelLock_x', FUTURE]]), 'x'],
  [conn([['modelLock_x', PAST]]), 'x'],
  [conn([['modelLock___all', FUTURE]]), 'x'],
  [conn([['modelLock___all', PAST]]), null],
  [conn([['modelLock_x', FUTURE], ['modelLock___all', PAST]]), 'x'],
  [conn([['modelLock_x', PAST], ['modelLock___all', FUTURE]]), 'x'],
  [conn([['modelLock_x', 'bad'], ['modelLock___all', FUTURE]]), 'x'],
  [conn([['modelLock_x', 0], ['modelLock___all', FUTURE]]), 'x'],
  [conn([['modelLock_x', FUTURE]]), ''],
  [conn([['modelLock_x', FUTURE]]), 5],
  [conn([['modelLock_x', new RealDate(FIXED + 9999)]]), 'x'],
  [conn([['other', FUTURE]]), 'x'],
]) check('isModelLockActive', 'isModelLockActive', [c, m]);

// ---------- getEarliestModelLockUntil ----------
for (const c of [
  undefined, null, 0, '', false, {}, [], 'str', 5,
  conn([]),
  conn([['modelLock_a', FUTURE]]),
  conn([['modelLock_a', PAST]]),
  conn([['modelLock_a', FUTURE], ['modelLock_b', FUTURE2]]),
  conn([['modelLock_a', FUTURE2], ['modelLock_b', FUTURE]]),
  conn([['modelLock_a', 'bad'], ['modelLock_b', FUTURE]]),
  conn([['modelLock_a', 0], ['other', FUTURE], ['modelLock_', FUTURE]]),
  conn([['modelLock_x', new RealDate(FIXED + 7777)]]),
  conn([['ModelLock_x', FUTURE]]), // case-sensitive prefix
]) check('getEarliestModelLockUntil', 'getEarliestModelLockUntil', [c]);

// ---------- buildModelLockUpdate ----------
for (const [m, cd] of [
  ['x', 1000], ['x', 0], [null, 5000], [undefined, 5000], ['', 5000],
  ['gpt-4', -1000], ['gpt-4', 'abc'], ['gpt-4', {}], ['gpt-4', []],
  ['gpt-4', 2n], ['gpt-4', NaN], ['gpt-4', Infinity],
  ['', 100], [5, 100], [true, 100], [{}, 100],
]) check('buildModelLockUpdate', 'buildModelLockUpdate', [m, cd]);

// ---------- buildClearModelLocksUpdate ----------
for (const c of [
  undefined, null, {}, [], 'str', 5, true,
  conn([['modelLock_a', 1], ['modelLock_b', 2], ['other', 3]]),
  conn([['modelLock_', 1], ['modelLockx', 2]]),
  conn([['x', 1]]),
]) check('buildClearModelLocksUpdate', 'buildClearModelLocksUpdate', [c]);

// ---------- filterAvailableAccounts ----------
const fa = (id, rl) => ({ id, ...(rl !== undefined ? { rateLimitedUntil: rl } : {}) });
for (const [accs, ex] of [
  [undefined, null], [null, null], [5, null], ['str', null], [{}, null],
  [[], null], [[fa('a')], null],
  [[fa('a'), fa('b', FUTURE), fa('c', PAST)], null],
  [[fa('a'), fa('b', FUTURE), fa('c', PAST)], 'b'],
  [[fa('a'), fa('b', FUTURE)], 'a'],
  [[fa('a'), fa('a', FUTURE)], 'a'],
  [[{ rateLimitedUntil: FUTURE }, { rateLimitedUntil: PAST }], null],
  [[fa('a', 'bad'), fa('b', FUTURE)], null],
  [[fa('a', NaN), fa('b', FUTURE)], null],
  [[fa('a', new RealDate(FIXED + 99999))], null],
  [[5, 'x', null, fa('a', FUTURE)], null],
  [[fa('a'), fa('b')], 5],
  [[fa('a'), fa('b')], 'a'],
  [[fa(5), fa('b')], 5],
  [[fa(5), fa('b')], '5'],
]) check('filterAvailableAccounts', 'filterAvailableAccounts', [accs, ex]);

// ---------- resetAccountState ----------
for (const a of [
  undefined, null, 0, '', false, 'str', 5, [], {},
  { id: 'a' }, { rateLimitedUntil: FUTURE, backoffLevel: 3, lastError: { x: 1 }, status: 'error', extra: 1 },
  { backoffLevel: 0 }, { rateLimitedUntil: null },
]) check('resetAccountState', 'resetAccountState', [a]);

// ---------- applyErrorState ----------
for (const [a, s, e] of [
  [undefined, 500, 'x'], [null, 500, 'x'], [0, 500, 'x'], [{}, 500, 'x'],
  [{ id: 'a' }, 500, 'x'],
  [{ id: 'a', backoffLevel: 3 }, 429, 'rate limit'],
  [{ id: 'a', backoffLevel: 14 }, 429, 'unrelated'],
  [{ id: 'a', backoffLevel: 20 }, 429, 'unrelated'],
  [{ id: 'a', backoffLevel: 'x' }, 401, 'err'],
  [{ id: 'a', backoffLevel: 2n }, 401, 'err'],
  [{ id: 'a' }, 400, 'context length exceeded'],
  [{ id: 'a' }, 400, 'weird error'],
  [{ id: 'a' }, 404, 'not found'],
  [{ id: 'a' }, 'abc', 'rate limit'],
  [{ id: 'a' }, 429, {}],
  [{ id: 'a', extra: [1, 2] }, 503, 'overloaded now'],
]) check('applyErrorState', 'applyErrorState', [a, s, e]);

console.log(`\n${pass} pass, ${fail} fail`);
for (const f of fails) {
  console.log(`--- ${f.name} ${f.args}\n  orig: ${f.sa}\n  rust: ${f.sb}`);
}
process.exit(fail ? 1 : 0);
