// Manual parity harness: original tokenRefresh.js vs rust/token-refresh.
// Run from repo root. The original is preserved as .tokenRefresh.orig.js.
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.tokenRefresh.orig.js');
const rust = require('./index.cjs');

let pass = 0, fail = 0;
const fails = [];

// Compare including thrown-ness + error name/message, and identity-ish
// semantics for function/Object.prototype returns (typeof + name).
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
  if (Array.isArray(v)) return v.map(norm);
  if (v !== null && typeof v === 'object') {
    const o = {};
    for (const k of Object.keys(v)) o[k] = norm(v[k]);
    // own-prop presence for undefined values
    for (const k of Object.keys(v)) if (v[k] === undefined) o[k] = { $undef: true };
    return o;
  }
  return v;
}

function outcome(fn, ...args) {
  try {
    const v = fn(...args);
    return { ok: norm(v) };
  } catch (e) {
    return { err: e.constructor.name + ': ' + e.message };
  }
}

function check(name, args) {
  const a = outcome(orig[name], ...args);
  const b = outcome(rust[name], ...args);
  const sa = JSON.stringify(a), sb = JSON.stringify(b);
  // $fn names may differ trivially? both should be Object/toString etc — compare.
  if (sa === sb) { pass++; return; }
  // undefined own-props: JSON.stringify drops them; compare via markers above.
  fail++;
  if (fails.length < 15) fails.push({ name, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? String(v) : v), a: sa, b: sb });
}

const LONE = '\ud800';
const providers = ['gemini', 'claude', 'codex', 'iflow', 'openai', 'openrouter', 'xai',
  'grok-cli', 'antigravity', 'gemini-cli', 'constructor', '__proto__', 'toString',
  'hasOwnProperty', 'valueOf', 'nonexistent', 'vertex', 'vertex-partner', 'kimi',
  'minimax-code', 'bedrock', '', 0, 5, -1, true, false, null, undefined, NaN,
  {}, [], ['gemini'], LONE + 'x', 'GEMINI', ' gemini ',
  'prototype', '__defineGetter__', 'isPrototypeOf', 'propertyIsEnumerable',
  'toLocaleString', '__lookupGetter__', '__defineSetter__', '__lookupSetter__'];

const creds = [undefined, null, 0, 5, -0, NaN, '', 'x', true, false, [], [1, 2], {},
  { apiKey: 'k' }, { apiKey: 1, accessToken: 2 }, { apiKey: 1, accessToken: 2, refreshToken: 3, projectId: 4 },
  { apiKey: null, accessToken: undefined }, { accessToken: 'a', refreshToken: 'r', projectId: 'p' },
  new Map([['apiKey', 'mk']]), new Set([1]), new Date(0), new Uint8Array([1, 2]),
  Buffer.from('hi'), { apiKey: LONE }, { get apiKey() { return 'g'; } }];

// isUnrecoverableRefreshError
const unrec = [undefined, null, 0, '', 'x', false, true, NaN, -0, Infinity, [], [1], {},
  { error: 'invalid_grant' }, { error: 'unrecoverable_refresh_error' }, { error: 'refresh_token_reused' },
  { error: 'invalid_request' }, { error: 'other' }, { error: 5 }, { error: null },
  { error: 'invalid_grant', extra: 1 }, new Map(), new Date(0), new Uint8Array(2),
  { error: LONE + 'invalid_grant' }, 'invalid_grant'];
for (const r of unrec) check('isUnrecoverableRefreshError', [r]);

// getRefreshLeadMs
for (const p of providers) check('getRefreshLeadMs', [p]);

// formatProviderCredentials
for (const p of providers) {
  for (const c of creds) check('formatProviderCredentials', [p, c]);
}
// sparse provider×cred sampling for the full cross product
for (const p of providers.slice(0, 20)) {
  for (const c of creds.slice(0, 15)) check('formatProviderCredentials', [p, c]);
}

// parseVertexSaJson — JSON strings
const saInputs = [
  undefined, null, 5, true, {}, [], 'null', '5', '"str"', 'true', '[]', '{}',
  '{"type":"service_account"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","extra":[1,{"a":null}]}',
  '{"type":"service_account","client_email":"","private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":0,"private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":{},"private_key":"k","project_id":"p"}',
  '{"type":"Service_Account","client_email":"e","private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":"e","private_key":"k"}',
  'not json', '', '  ', '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p",}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p"} trailing',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","x":1e999}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","x":"\\ud800"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","x":"\\ud800\\udc00"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","dup":1,"dup":2}',
  '{"type":"service_account","client_email":"\\ud83d\\ude00","private_key":"k","project_id":"p"}',
  '123', '-0', '1e999', '{"__proto__":{"polluted":1},"type":"service_account","client_email":"e","private_key":"k","project_id":"p"}',
];
for (const s of saInputs) check('parseVertexSaJson', [s]);

console.log(`pass=${pass} fail=${fail}`);
for (const f of fails) console.log('FAIL', f.name, f.args, '\n  orig:', f.a, '\n  rust:', f.b);
process.exit(fail ? 1 : 0);
