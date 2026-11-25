// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Lone-surrogate object KEYS cannot be serialized by the recorder, so all
// generated keys are well-formed; lone-surrogate VALUES use $utf16 markers.
// Custom-toString / getter objects are excluded: functions cannot cross the
// wire, so ToPropertyKey coercion of exotic objects is a documented
// limitation (real callers pass provider-id strings).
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

const lone = String.fromCharCode(0xD800);
const lines = [];
const push = (fn, args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

// ---- isUnrecoverableRefreshError ----
const unrec = [undefined, null, 0, '', 'x', false, true, NaN, -0, Infinity, -Infinity, [], [1], {},
  { error: 'invalid_grant' }, { error: 'unrecoverable_refresh_error' }, { error: 'refresh_token_reused' },
  { error: 'invalid_request' }, { error: 'other' }, { error: 5 }, { error: null }, { error: '' },
  { error: 'invalid_grant', extra: 1 }, { error: [1] }, { error: { toString: undefined } },
  new Map(), new Set([1]), new Date(0), new Date('x'), new Uint8Array(2), Buffer.from('hi'),
  { error: lone + 'invalid_grant' }, { error: 'invalid_grant' + lone }, 'invalid_grant', 5n, lone];
for (const r of unrec) push('isUnrecoverableRefreshError', [r]);

// ---- getRefreshLeadMs ----
const providers = ['gemini', 'claude', 'codex', 'iflow', 'kimi', 'kimi-coding', 'grok-cli',
  'minimax-code', 'minimax-code-global', 'antigravity', 'constructor', '__proto__', 'toString',
  'hasOwnProperty', 'valueOf', 'isPrototypeOf', 'propertyIsEnumerable', 'toLocaleString',
  'toLocaleString', '__defineGetter__', '__defineSetter__', '__lookupGetter__', '__lookupSetter__',
  'prototype', 'nonexistent', 'bedrock', 'vertex', 'xai', 'openai', '', 0, 5, -1, 300000,
  true, false, null, undefined, NaN, Infinity, {}, [], ['kimi'], ['a', 'b'], lone + 'x',
  'KIMI', ' kimi ', 'kimi-coding ', 5n];
for (const p of providers) push('getRefreshLeadMs', [p]);

// ---- formatProviderCredentials ----
const creds = [undefined, null, 0, 5, -0, NaN, '', 'x', true, false, [], [1, 2], {},
  { apiKey: 'k' }, { apiKey: 1, accessToken: 2 },
  { apiKey: 1, accessToken: 2, refreshToken: 3, projectId: 4 },
  { apiKey: null, accessToken: undefined }, { accessToken: 'a', refreshToken: 'r', projectId: 'p' },
  { apiKey: lone }, { apiKey: { nested: [1, 'x'] } }, new Map(), new Set(), new Date(0),
  new Uint8Array([1, 2]), Buffer.from('hi'), { extra: 1 }];
const fpcProviders = ['gemini', 'claude', 'codex', 'iflow', 'openai', 'openrouter', 'xai',
  'grok-cli', 'antigravity', 'gemini-cli', 'vertex', 'vertex-partner', 'kimi',
  'minimax-code', 'bedrock', 'constructor', '__proto__', 'toString', 'nonexistent',
  '', 0, 5, null, undefined, NaN, {}, [], ['gemini'], true, lone + 'x'];
for (const p of fpcProviders) {
  for (const c of creds) push('formatProviderCredentials', [p, c]);
}

// ---- parseVertexSaJson ----
const saInputs = [
  undefined, null, 5, -5, 0, true, false, NaN, Infinity, {}, [], '', ' ', 'null', '5', '-0',
  '1e999', '"str"', '""', 'true', '[]', '[1,2]', '{}', 'not json', '{', '}',
  '{"type":"service_account"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","extra":[1,{"a":null}]}',
  '{"type":"service_account","client_email":"","private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":0,"private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":{},"private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":[],"private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":"e","private_key":"k"}',
  '{"type":"service_account","private_key":"k","project_id":"p"}',
  '{"type":"Service_Account","client_email":"e","private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p",}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p"} trailing',
  '  {"type":"service_account","client_email":"e","private_key":"k","project_id":"p"}  ',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","x":1e999}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","x":"\\ud800"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","x":"\\ud800\\udc00"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","dup":1,"dup":2}',
  '{"type":"service_account","client_email":"\\ud83d\\ude00","private_key":"k","project_id":"p"}',
  '{"__proto__":{"polluted":1},"type":"service_account","client_email":"e","private_key":"k","project_id":"p"}',
  '{"type":"service_account","client_email":"e","private_key":"k","project_id":"p","nested":{"a":[true,null,1e999]}}',
  lone, lone + '{}', '{}' + lone,
];
for (const s of saInputs) push('parseVertexSaJson', [s]);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(lines.length + ' cases');
