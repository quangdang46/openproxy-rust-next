// Fuzz parity: original tokenRefresh.js vs rust/token-refresh.
// Run from repo root.
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.tokenRefresh.orig.js');
const rust = require('./index.cjs');

let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32;
const pick = a => a[Math.floor(rnd() * a.length)];
const ri = n => Math.floor(rnd() * n);

function norm(v) {
  if (typeof v === 'function') return { $fn: v.name || 'anon' };
  if (v === Object.prototype) return { $objproto: true };
  if (typeof v === 'bigint') return { $bigint: String(v) };
  if (typeof v === 'number' && Number.isNaN(v)) return { $nan: true };
  if (typeof v === 'number' && Object.is(v, -0)) return { $negzero: true };
  if (typeof v === 'string' && !v.isWellFormed()) return { $utf16: Array.from(v, c => c.charCodeAt(0)) };
  if (v instanceof Date) return { $date: v.toISOString() };
  if (v instanceof Map) return { $map: [...v].map(([k, x]) => [norm(k), norm(x)]) };
  if (v instanceof Set) return { $set: [...v].map(norm) };
  if (v instanceof Uint8Array) return { $bytes: [...v] };
  if (Array.isArray(v)) return v.map(norm);
  if (v !== null && typeof v === 'object') {
    const o = {};
    for (const k of Object.keys(v)) o[k] = v[k] === undefined ? { $undef: true } : norm(v[k]);
    return o;
  }
  return v;
}
const outcome = (fn, ...a) => { try { return { ok: norm(fn(...a)) }; } catch (e) { return { err: e.constructor.name + ':' + e.message }; } };

// --- random JS values (wire-representable) ---
const scalarPool = [undefined, null, 0, 1, -1, 0.5, NaN, Infinity, -Infinity, -0, '', 'x', ' ',
  'invalid_grant', 'service_account', true, false, 5n, 'constructor', '__proto__', 'toString',
  'gemini', 'claude', '\ud800', '\ud800x', 'a\udc00b'];
function randValue(depth = 0) {
  const r = rnd();
  if (depth > 3 || r < 0.45) return pick(scalarPool);
  if (r < 0.7) return Array.from({ length: ri(4) }, () => randValue(depth + 1));
  const o = {};
  const n = ri(4);
  for (let i = 0; i < n; i++) o[pick(['a', 'b', 'error', 'type', 'client_email', 'private_key', 'project_id', 'apiKey', 'accessToken', 'refreshToken', '0', '1', 'extra', 'x' + ri(5)])] = randValue(depth + 1);
  return o;
}

// --- random JSON texts for parseVertexSaJson ---
function randJsonValue(d = 0) {
  const r = rnd();
  if (d > 3 || r < 0.4) return pick([null, true, false, ri(100) - 50, rnd() * 100 - 50, 's', '', 'service_account', 'x\\u0041', '\\ud800', '\\ud83d\\ude00', 'e\\n\\t"q"']);
  if (r < 0.6) return Array.from({ length: ri(3) }, () => randJsonValue(d + 1));
  const o = {};
  for (let i = 0; i < ri(4); i++) o[pick(['type', 'client_email', 'private_key', 'project_id', 'a', 'dup', 'x'])] = randJsonValue(d + 1);
  return o;
}
function randJsonText() {
  const r = rnd();
  if (r < 0.15) return pick(['', ' ', 'x', '{', 'not json', 'null', '5', '"s"', 'tru', '[1,]', '{"a":}', '01', '+1', '.5', '1.', '1e', '--1']);
  let s = JSON.stringify(randJsonValue());
  // occasionally corrupt / extend
  if (rnd() < 0.2) s = s.slice(0, ri(s.length + 1));
  if (rnd() < 0.15) s += pick([' ', 'x', '}', ']', ',1', '\n']);
  if (rnd() < 0.1) s = s.replace('"', '\\"', );
  return s;
}

const N = 20000;
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  const which = ri(4);
  let name, args;
  if (which === 0) { name = 'isUnrecoverableRefreshError'; args = [randValue()]; }
  else if (which === 1) { name = 'getRefreshLeadMs'; args = [pick(scalarPool)]; }
  else if (which === 2) { name = 'formatProviderCredentials'; args = [pick(scalarPool), randValue()]; }
  else { name = 'parseVertexSaJson'; args = [rnd() < 0.7 ? randJsonText() : pick(scalarPool)]; }
  const a = outcome(orig[name], ...args);
  const b = outcome(rust[name], ...args);
  if (JSON.stringify(a) === JSON.stringify(b)) pass++;
  else {
    fail++;
    if (fails.length < 10) fails.push({ name, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? 'BI' + v : v === undefined ? 'UN' : v), a: JSON.stringify(a), b: JSON.stringify(b) });
  }
}
console.log(`pass=${pass} fail=${fail}`);
for (const f of fails) console.log('FAIL', f.name, f.args, '\n  orig:', f.a, '\n  rust:', f.b);
process.exit(fail ? 1 : 0);
