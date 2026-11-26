// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Only time-INDEPENDENT cases are emitted: outputs embedding Date.now()
// (ISO timestamps, "reset after Xs" for future inputs) cannot be recorded
// deterministically — those exports are covered by parity-manual.mjs /
// fuzz-parity.mjs under a stubbed Date instead.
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

const PAST = '2020-01-01T00:00:00.000Z';
const FUTURE = '2099-01-01T00:00:00.000Z';
// Legacy (non-ISO) Date.parse forms — local-timezone dependent but stable
// on this host; all resolve far-past or far-future vs any realistic now.
const LEGACY = [
  '01/02/2020', 'Jan 2 2020', '2 Jan 2020', 'Jan 2, 2020', 'January 2 2020',
  'Sept 2 2020', 'jan 2 2020', 'Jan. 2. 2020', '2. Jan 2020', 'Jan2 2020',
  'Jan-2-2020', 'Mon, 02 Jan 2020', 'Monday, Jan 2 2020', '2020 Jan 2',
  '2020/01/02', '01.02.2020', '1-2-2020', '02/03/04', '12/31/99', '1/2/50',
  'Feb 15', 'Jan 2', 'Jan 2020', 'Jan 32', '20 Jan 2', 'XYZ Jan 2 2020',
  'Jan 2 2020 GMT', 'Jan 2 2020 EST', '1/2/2020 15:04 EST', 'Sep 2 2020 GMT',
  'Jan 2 2020 3:04 PM', '1/2/2020 3:04:05 PM GMT', '2020-1-2', '13/02/2020',
  'Jan 2 2020 foo', '3:04 PM', '15:04', '1/2/2020 25:00', '32/1/2020',
  'Jan 0 2020', 'Jan 2 2020 3:04PM', '20/01/02', '0/1/2020',
];
const acct = (rl, extra = {}) => ({ id: 'a', ...(rl !== undefined ? { rateLimitedUntil: rl } : {}), ...extra });

// ---------- getQuotaCooldown (deterministic) ----------
for (const bl of [undefined, null, 0, 1, 2, 3, 10, 15, 16, 20, -1, -5, 0.5, 2.7,
  NaN, Infinity, -Infinity, '3', 'abc', '', ' 5 ', '0x10', 'Infinity', '-2',
  true, false, {}, [], [2], 1e21, -1e21, 2n, -2n, 0n]) {
  push('getQuotaCooldown', [bl]);
}

// ---------- checkFallbackError (deterministic) ----------
const statuses = [undefined, null, 0, 200, 400, 401, 402, 403, 404, 405, 418, 429, 430, 499, 500, 503,
  '400', '429', 'abc', '', NaN, true, false, {}, [], [429], 429.5];
const errTexts = [undefined, null, '', 'hello', 'RATE LIMIT exceeded', 'rate limit', 'Too Many Requests',
  'QUOTA exceeded', 'insufficient credit', 'credit balance is too low', 'capacity', 'overloaded',
  'no credentials', 'request not allowed', 'improperly formed request',
  'model is not supported when using codex with a chatgpt account',
  'request illegal', 'conversation id missing', 'degraded',
  'context length exceeded', 'invalid request', 'Unauthorized', 'payment required',
  'model not found', 'internal error', 'service unavailable',
  429, 0, true, {}, [], ['rate limit'], { message: 'rate limit' }, 'Rate Limit', 'capacity issues'];
for (const s of statuses) for (const e of errTexts) push('checkFallbackError', [s, e]);
for (const p of [undefined, null, '', 'openai', 'codex', 'codebuddy-intl', 'nvidia', 'CODEX', 5, {}]) {
  for (const e of ['degraded', 'request illegal', 'conversation id missing',
    'model is not supported when using codex with a chatgpt account', 'rate limit', '']) {
    push('checkFallbackError', [500, e, 0, p]);
    push('checkFallbackError', [429, e, 3, p]);
  }
}
for (const b of [undefined, null, 0, 1, 5, 14, 15, 16, -1, 0.5, '2', 'x', NaN, {}, [], true, 2n]) {
  push('checkFallbackError', [429, 'rate limit', b]);
  push('checkFallbackError', [429, 'unrelated', b]);
  push('checkFallbackError', [401, 'unrelated', b]);
  push('checkFallbackError', [400, 'context length', b]);
}

// ---------- isAccountUnavailable (boolean — deterministic for non-near-now) ----------
for (const u of [undefined, null, 0, '', false, true, NaN, 'x', PAST, FUTURE, ...LEGACY,
  '2020-13-45', 'not a date', 0.5, -1, 1e20, 8.64e15, 8.64e15 + 1, -8.64e15,
  {}, [], [PAST], new Date(0), new Date('invalid'),
  '2020-01-01', '2099-12-31', '01/02/2020', 'Jan 2 2020']) {
  push('isAccountUnavailable', [u]);
}

// ---------- getUnavailableUntil — ALWAYS embeds now → excluded ----------
// ---------- getEarliestRateLimitedUntil — only null-result cases ----------
for (const accs of [
  undefined, null, 0, '', 'abc', {}, [], [null], [undefined], [5], ['x'],
  [acct()], [acct(null)], [acct('')], [acct(0)], [acct(false)], [acct(PAST)],
  [acct('bad'), acct(PAST)], [acct(NaN), acct(PAST)], [acct({}), acct(PAST)],
  [acct([PAST]), acct(PAST)], [acct(new Date('invalid'))],
  'ab', new Set([acct(PAST)]), new Map([[1, acct(PAST)]]), new Uint8Array([65]),
]) push('getEarliestRateLimitedUntil', [accs]);

// ---------- formatRetryAfter — only "" / "reset after 0s" / "reset after NaNs" ----------
for (const r of [undefined, null, '', 0, false, NaN, 'x', 'bad date', PAST, ...LEGACY.filter(d => d !== 'Jan 32'),
  '2020-13-45', 'not a date', 0.5, -1, {}, [], [PAST], new Date('invalid'),
  '2020-01-01', '01/02/2020', 'Jan 2 2020', 'Infinity', '-Infinity']) {
  push('formatRetryAfter', [r]);
}

// ---------- getModelLockKey ----------
for (const m of [undefined, null, '', 0, false, 'gpt-4', 'model with space',
  'line\nbreak', 'tab\there', 5, true, {}, [], [1], 'modelLock_x', '__proto__',
  'constructor', NaN, 'Infinity', -0]) {
  push('getModelLockKey', [m]);
}

// ---------- isModelLockActive (past/future only) ----------
const conn = entries => Object.fromEntries(entries);
for (const [c, m] of [
  [undefined, 'x'], [null, 'x'], [5, 'x'], ['str', 'x'], [[], 'x'],
  [{}, 'x'], [{}, null], [{}, undefined], [{}, ''],
  [conn([['modelLock_x', FUTURE]]), 'x'], [conn([['modelLock_x', PAST]]), 'x'],
  [conn([['modelLock___all', FUTURE]]), 'x'], [conn([['modelLock___all', PAST]]), null],
  [conn([['modelLock_x', FUTURE], ['modelLock___all', PAST]]), 'x'],
  [conn([['modelLock_x', PAST], ['modelLock___all', FUTURE]]), 'x'],
  [conn([['modelLock_x', 'bad'], ['modelLock___all', FUTURE]]), 'x'],
  [conn([['modelLock_x', 0], ['modelLock___all', FUTURE]]), 'x'],
  [conn([['modelLock_x', FUTURE]]), ''], [conn([['modelLock_x', FUTURE]]), 5],
  [conn([['modelLock_x', new Date(0)]]), 'x'], [conn([['other', FUTURE]]), 'x'],
]) push('isModelLockActive', [c, m]);

// ---------- getEarliestModelLockUntil — null-only ----------
for (const c of [undefined, null, 0, '', false, {}, [], 'str', 5,
  conn([]), conn([['modelLock_a', PAST]]),
  conn([['modelLock_a', 'bad'], ['modelLock_b', PAST]]),
  conn([['modelLock_a', 0], ['other', FUTURE], ['modelLock_', PAST]]),
  conn([['ModelLock_x', FUTURE]])]) {
  push('getEarliestModelLockUntil', [c]);
}

// ---------- buildModelLockUpdate — ALWAYS embeds now → excluded ----------
// ---------- buildClearModelLocksUpdate ----------
for (const c of [undefined, null, {}, [], 'str', 5, true,
  conn([['modelLock_a', 1], ['modelLock_b', 2], ['other', 3]]),
  conn([['modelLock_', 1], ['modelLockx', 2]]), conn([['x', 1]])]) {
  push('buildClearModelLocksUpdate', [c]);
}

// ---------- filterAvailableAccounts ----------
const fa = (id, rl) => ({ id, ...(rl !== undefined ? { rateLimitedUntil: rl } : {}) });
for (const [accs, ex] of [
  [undefined, null], [null, null], [5, null], ['str', null], [{}, null],
  [[], null], [[fa('a')], null],
  [[fa('a'), fa('b', FUTURE), fa('c', PAST)], null],
  [[fa('a'), fa('b', FUTURE), fa('c', PAST)], 'b'],
  [[fa('a'), fa('b', FUTURE)], 'a'], [[fa('a'), fa('a', FUTURE)], 'a'],
  [[{ rateLimitedUntil: FUTURE }, { rateLimitedUntil: PAST }], null],
  [[fa('a', 'bad'), fa('b', FUTURE)], null], [[fa('a', NaN), fa('b', FUTURE)], null],
  [[fa('a', new Date(0))], null], [[5, 'x', null, fa('a', FUTURE)], null],
  [[fa('a'), fa('b')], 5], [[fa('a'), fa('b')], 'a'], [[fa(5), fa('b')], 5],
  [[fa(5), fa('b')], '5'],
]) push('filterAvailableAccounts', [accs, ex]);

// ---------- resetAccountState ----------
for (const a of [undefined, null, 0, '', false, 'str', 5, [], {},
  { id: 'a' }, { rateLimitedUntil: FUTURE, backoffLevel: 3, lastError: { x: 1 }, status: 'error', extra: 1 },
  { backoffLevel: 0 }, { rateLimitedUntil: null }]) {
  push('resetAccountState', [a]);
}

// ---------- applyErrorState — only falsy-account (identity) cases ----------
for (const a of [undefined, null, 0, '', false]) push('applyErrorState', [a, 500, 'x']);

writeFileSync('inputs.jsonl', lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
