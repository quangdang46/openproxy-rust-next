// Generates inputs.jsonl for `rust-anything record rust/zed-auth --inputs`.
// The generated corpus only hit type-error paths; these cover the real
// branches: Buffer.from/Buffer#toString codec edges, WHATWG-URL callback
// parsing, credential/org-id traversal, and mapZedModel ?? / !! semantics.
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
  if (v && typeof v === 'object')
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, enc(x)]));
  return v;
};

const out = [];
const push = (fn, args) => out.push(JSON.stringify({ fn, args: args.map(enc) }));

const PREFIX = 'zed-rsa-pkcs1:';
const b64u = s => Buffer.from(s, 'utf8').toString('base64url');
const verifier = payload => PREFIX + b64u(payload);

// ---------- encodeZedPrivateKeyVerifier: Buffer.from(value) → base64url ----------
for (const s of [
  'hello', '', 'line1\nline2', 'é🔑 café', '-----BEGIN RSA PRIVATE KEY-----\nMIIEow...',
  ' spaced ', 'a'.repeat(100),
]) push('encodeZedPrivateKeyVerifier', [s]);
push('encodeZedPrivateKeyVerifier', ['lone\uD800surrogate']);
push('encodeZedPrivateKeyVerifier', [Buffer.from('buffer-pem')]);
push('encodeZedPrivateKeyVerifier', [Buffer.from([0, 159, 146, 150])]); // invalid utf8 bytes
push('encodeZedPrivateKeyVerifier', [new Uint8Array([80, 69, 77])]);
push('encodeZedPrivateKeyVerifier', [[1, 2, 3]]);
push('encodeZedPrivateKeyVerifier', [[]]);
push('encodeZedPrivateKeyVerifier', [[256, -1, 1.9, '7', 'x', null, true, {}, [4]]]);
push('encodeZedPrivateKeyVerifier', [['a', 1]]);
push('encodeZedPrivateKeyVerifier', [[10n]]);
push('encodeZedPrivateKeyVerifier', [{ length: 3, 0: 65, 1: 66, 2: 67 }]);
push('encodeZedPrivateKeyVerifier', [{ length: 0 }]);
push('encodeZedPrivateKeyVerifier', [{ length: '2', 0: '65', 1: 66 }]);
push('encodeZedPrivateKeyVerifier', [{ length: -1 }]);
push('encodeZedPrivateKeyVerifier', [0]);
push('encodeZedPrivateKeyVerifier', [1.5]);
push('encodeZedPrivateKeyVerifier', [true]);
push('encodeZedPrivateKeyVerifier', [false]);
push('encodeZedPrivateKeyVerifier', [null]);
push('encodeZedPrivateKeyVerifier', [undefined]);
push('encodeZedPrivateKeyVerifier', [{}]);
push('encodeZedPrivateKeyVerifier', [{ a: 1 }]);
push('encodeZedPrivateKeyVerifier', [10n]);
push('encodeZedPrivateKeyVerifier', [NaN]);
push('encodeZedPrivateKeyVerifier', [Infinity]);
// NOTE: `new Date(...)` as a Buffer.from arg yields locale-dependent
// Date#toString bytes — not reproducible across machines, so it stays out of
// the corpus (wire limitation, documented in the behavioral spec).
push('encodeZedPrivateKeyVerifier', [new Map([['a', 1]])]);
push('encodeZedPrivateKeyVerifier', [new Set([1, 2])]);
push('encodeZedPrivateKeyVerifier', [new ArrayBuffer(4)]);

// ---------- decodeZedPrivateKeyVerifier ----------
for (const payload of [
  'pem-key', 'héllo wörld ✓', '', 'line\nbreak', '🚀',
  '-----BEGIN RSA PRIVATE KEY-----\nMIIEpAIBAAKCAQEA7\n-----END RSA PRIVATE KEY-----',
]) push('decodeZedPrivateKeyVerifier', [verifier(payload)]);
push('decodeZedPrivateKeyVerifier', [PREFIX]);
push('decodeZedPrivateKeyVerifier', [PREFIX + '!!!!']);
push('decodeZedPrivateKeyVerifier', [PREFIX + '____']);       // 0xFF bytes → U+FFFD
push('decodeZedPrivateKeyVerifier', [PREFIX + 'YQ']);          // "a" (len%4==2)
push('decodeZedPrivateKeyVerifier', [PREFIX + 'YQ==']);        // padded
push('decodeZedPrivateKeyVerifier', [PREFIX + 'YQ=']);         // odd padding
push('decodeZedPrivateKeyVerifier', [PREFIX + 'YWI']);         // "ab"
push('decodeZedPrivateKeyVerifier', [PREFIX + 'YWJj']);        // "abc"
push('decodeZedPrivateKeyVerifier', [PREFIX + 'a']);           // len%4==1
push('decodeZedPrivateKeyVerifier', [PREFIX + 'SGVsbG8']);     // "Hello"
push('decodeZedPrivateKeyVerifier', [PREFIX + 'SGVs bG8']);    // embedded space
push('decodeZedPrivateKeyVerifier', [PREFIX + 'SGVsbG8=']);    // standard padding
push('decodeZedPrivateKeyVerifier', [PREFIX + 'a+b/c']);       // std alphabet chars
push('decodeZedPrivateKeyVerifier', [PREFIX + 'a-b_c']);       // url alphabet
push('decodeZedPrivateKeyVerifier', [PREFIX + Buffer.from([0xff, 0xfe, 0x41]).toString('base64url')]);
push('decodeZedPrivateKeyVerifier', [PREFIX + 'line1\nline2']);
push('decodeZedPrivateKeyVerifier', ['zed-rsa-pkcs1']);        // no colon
push('decodeZedPrivateKeyVerifier', ['ZED-RSA-PKCS1:' + b64u('x')]);
push('decodeZedPrivateKeyVerifier', ['x' + PREFIX + b64u('x')]);
push('decodeZedPrivateKeyVerifier', [' ' + PREFIX + b64u('x')]);
// String() coercion of non-strings
for (const v of [0, false, null, undefined, '', {}, [], ['a', 'b'], 123, true, 10n, NaN, Infinity, -0])
  push('decodeZedPrivateKeyVerifier', [v]);
push('decodeZedPrivateKeyVerifier', [[verifier('array-wrapped')]]); // String([s]) = s
push('decodeZedPrivateKeyVerifier', [[['nested', verifier('deep')]]]);
push('decodeZedPrivateKeyVerifier', [Buffer.from(verifier('buffer-arg'))]);
push('decodeZedPrivateKeyVerifier', [new Uint8Array([122, 101, 100])]); // String(uint8) → "122,101,100" → no prefix
push('decodeZedPrivateKeyVerifier', [new Map([['k', 'v']])]);
push('decodeZedPrivateKeyVerifier', [new Set([1])]);
push('decodeZedPrivateKeyVerifier', [{ length: 1, 0: verifier('array-like') }]);

// ---------- parseZedCallbackPayload ----------
for (const s of ['', '   ', '\t\n ', '﻿', 0, false, null, undefined, NaN, -0])
  push('parseZedCallbackPayload', [s]);
// JSON branch
const jsons = [
  '{"user_id":"u1","access_token":"tok1"}',
  '{"userId":"u2","accessToken":"tok2"}',
  '{"user_id":"u","token":"t"}',
  '{"user_id":"u","access_token":"t","extra":{"nested":[1,2]}}',
  '{"user_id":123,"access_token":true}',
  '{"user_id":["a","b"],"access_token":{"x":1}}',
  '{"user_id":"u","access_token":null}',
  '{"user_id":null,"access_token":"t"}',
  '{"user_id":"u"}',
  '{"access_token":"t"}',
  '{"USER_ID":"u","access_token":"t"}',
  '{"user_id":"a","user_id":"b","access_token":"t"}',
  '{"user_id":"u","access_token":"t","userId":"U2"}',
  '{"__proto__":{"polluted":1},"user_id":"u","access_token":"t"}',
  '{"user_id":{"toString":1},"access_token":"t"}',
  '{"user_id":"u","access_token":"t"}   ',
  '  {"user_id":"u","access_token":"t"}',
  'null', 'true', 'false', '123', '1e3', '"str"', '[]', '[1,2]', '{}',
  '{"user_id":"u","access_token":"t",}',
  "{'user_id':'u','access_token':'t'}",
  '{"user_id":"u","access_token":"t"}extra',
  '5', '-0.5', 'Infinity', 'NaN',
];
for (const s of jsons) push('parseZedCallbackPayload', [s]);
// non-string inputs → String(input||"")
for (const v of [5, -0.5, true, {}, { a: 1 }, ['a', 'b'], [3, 1, 2], 10n, Infinity, NaN])
  push('parseZedCallbackPayload', [v]);
push('parseZedCallbackPayload', [Buffer.from('?user_id=buf&access_token=tok')]);
push('parseZedCallbackPayload', [new Uint8Array([63, 117, 115, 101, 114, 95, 105, 100, 61, 117])]);
push('parseZedCallbackPayload', [new Map([['user_id', 'u'], ['access_token', 't']])]);
push('parseZedCallbackPayload', [new Set([1, 2])]);
// URL / query-string branch
const urls = [
  'https://zed.dev/callback?user_id=u1&access_token=tok1',
  'http://127.0.0.1:58443/?user_id=u&access_token=t',
  'http://localhost:1234/cb?user_id=u&accessToken=t',
  '/?user_id=u&access_token=t',
  '/callback?user_id=u&access_token=t&foo=bar',
  'user_id=u&access_token=t',
  '?user_id=u&access_token=t',
  'callback?user_id=u&access_token=t',
  'zed://auth?user_id=u&access_token=t',
  'HTTPS://EXAMPLE.COM/?user_id=u&access_token=t',
  'http://user:pass@host:8080/p?q=1&user_id=u&access_token=t#frag',
  'http://[::1]:8080/?user_id=u&access_token=t',
  'http://exa_mple.com/?user_id=u&access_token=t',
  'notaurl?user_id=u&access_token=t',
  'http://?user_id=u&access_token=t',
  'foo:bar',
  'foo:?user_id=u&access_token=t',
  'mailto:x@y.z?user_id=u&access_token=t',
  '?user_id=u%20x&access_token=a%2Bb%3D',
  '?user_id=u+x&access_token=a+b',
  '?user_id=%zz&access_token=%',
  '?user_id=first&user_id=second&access_token=t',
  '?user_id=&access_token=t',
  '?user_id=u&access_token=',
  '?access_token=t&user_id=u',
  '?userId=u&accessToken=t',
  '?user_id=u&token=t',
  '?user_id=u&access_token=t&user_id=v',
  '?__proto__=x&user_id=u&access_token=t',
  '?constructor=x&user_id=u&access_token=t',
  '?user_id=u&access_token=t#section',
  '?user_id=u&access_token=t#user_id=evil',
  '?user_id=u&&access_token=t',
  '?user_id=u;access_token=t',
  'user_id=&access_token=',
  'http://x/?user_id=%E4%B8%AD&access_token=%FF',
  'http://x/?user_id=u%26x&access_token=t',
  'http://x:badport/?user_id=u&access_token=t',
  '://nope?user_id=u&access_token=t',
  'ht!tp://bad?user_id=u&access_token=t',
  'user_id=u&access_token=t#frag',
  'user_id=u&access_token=t?',
  'a?b?user_id=u&access_token=t',
  'http://x/path;params?user_id=u&access_token=t',
  'http://x/?user_id=u&access_token=t&',
  'http://x/?=noval&user_id=u&access_token=t',
  'http://x/?user_id&access_token=t',
  '  ?user_id=u&access_token=t  ',
  '?user_id=u&access_token=t\n',
];
for (const s of urls) push('parseZedCallbackPayload', [s]);

// ---------- buildZedUserAuthHeader ----------
const creds = [
  {}, null, undefined, 0, 'x', [], [1], true, { a: 1 },
  { userId: 'u', accessToken: 't' },
  { providerSpecificData: { userId: 'pu' }, userId: 'cu', accessToken: 'at' },
  { providerSpecificData: { userId: '' }, userId: 'cu', accessToken: 't' },
  { providerSpecificData: {}, userId: 'cu', apiKey: 'k' },
  { userId: 'u', accessToken: '', apiKey: 'k' },
  { userId: 'u', accessToken: 't', apiKey: 'k' },
  { userId: 123, accessToken: 456 },
  { userId: true, accessToken: 't' },
  { userId: { a: 1 }, accessToken: 't' },
  { userId: ['a', 'b'], accessToken: [1, 2] },
  { userId: 'u', accessToken: {} },
  { providerSpecificData: { userId: 0 }, userId: 'cu', accessToken: 't' },
  { providerSpecificData: 'str', userId: 'u', accessToken: 't' },
  { providerSpecificData: 5, userId: 'u', accessToken: 't' },
  { providerSpecificData: null, userId: 'u', accessToken: 't' },
  { providerSpecificData: { userId: 'u' }, accessToken: 0, apiKey: 'k' },
  { providerSpecificData: { userId: 'u' }, accessToken: false, apiKey: 'k' },
  { providerSpecificData: { userId: 'u' }, accessToken: 't', apiKey: 'k' },
  { providerSpecificData: { userId: 'pu' }, userId: 'cu' },
  { providerSpecificData: { userId: 'u' }, accessToken: null, apiKey: 'k' },
  { userId: 10n, accessToken: 't' },
  { userId: 'u', accessToken: 10n },
  { userId: 'u', accessToken: NaN, apiKey: 'k' },
  { userId: 'u', accessToken: Infinity },
  { userId: 'u', accessToken: -0, apiKey: 'k' },
  { userId: '', accessToken: 't' },
  { userId: 0, accessToken: 't', apiKey: 'x' }, // userId 0 falsy, no fallback → throw
];
for (const c of creds) push('buildZedUserAuthHeader', [c]);
push('buildZedUserAuthHeader', [Buffer.from('not-an-object')]);
push('buildZedUserAuthHeader', [new Uint8Array([1, 2])]);
push('buildZedUserAuthHeader', [new Map()]);
push('buildZedUserAuthHeader', [new Set()]);
push('buildZedUserAuthHeader', [{ userId: Buffer.from('buf-user'), accessToken: 't' }]);
push('buildZedUserAuthHeader', [{ userId: 'u', accessToken: new Uint8Array([116, 111, 107]) }]);

// ---------- resolveZedOrganizationId ----------
const orgCases = [
  [{}, null],
  [null, null],
  [undefined, undefined],
  [{ providerSpecificData: { organizationId: 'org1' } }, null],
  [{ providerSpecificData: { defaultOrganizationId: 'd1' } }, null],
  [{ providerSpecificData: { organizationId: 'org1', defaultOrganizationId: 'd1' } }, null],
  [{ providerSpecificData: { organizationId: '' } }, null],
  [{ providerSpecificData: { organizationId: '' , defaultOrganizationId: 'd1' } }, null],
  [{ providerSpecificData: { organizationId: 0, defaultOrganizationId: 'd1' } }, null],
  [{ providerSpecificData: { organizationId: false, defaultOrganizationId: 'd1' } }, null],
  [{ providerSpecificData: { organizationId: ['a', 'b'] } }, null],
  [{ providerSpecificData: { organizationId: { id: 'inner' } } }, null],
  [{ providerSpecificData: { organizationId: { 0: 'zero', id: 'inner' } } }, null],
  [{ providerSpecificData: { organizationId: {} } }, null],
  [{ providerSpecificData: { organizationId: [] } }, null],
  [{ providerSpecificData: { organizationId: 5 } }, null],
  [{ providerSpecificData: { organizationId: true } }, null],
  [{ providerSpecificData: { organizationId: 10n } }, null],
  [{ providerSpecificData: { organizationId: NaN } }, null],
  [{ providerSpecificData: 'str' }, null],
  [{ providerSpecificData: 5 }, null],
  [{ providerSpecificData: null }, { default_organization_id: 'du' }],
  [null, { default_organization_id: 'du' }],
  [null, { defaultOrganizationId: 'dc' }],
  [null, { default_organization_id: '', defaultOrganizationId: 'dc' }],
  [null, { default_organization_id: 0, defaultOrganizationId: 'dc' }],
  [null, { organizations: [{ id: 'o1', is_personal: true }, { id: 'o2' }] }],
  [null, { organizations: [{ id: 'o1' }, { id: 'o2', is_personal: 1 }] }],
  [null, { organizations: [{ id: 'o1' }, { id: 'o2' }] }],
  [null, { organizations: [] }],
  [null, { organizations: 'str' }],
  [null, { organizations: 5 }],
  [null, { organizations: {} }],
  [null, { organizations: [null, { id: 'x' }] }],
  [null, { organizations: [{ is_personal: true }] }],
  [null, { organizations: [{ id: { nested: 1 } }] }],
  [null, { organizations: [{ id: ['a'] }] }],
  [null, { organizations: [{ id: 7 }] }],
  [null, { organizations: [{ id: 'p', is_personal: 'yes' }] }],
  [null, { organizations: [{ id: 'p', is_personal: false }, { id: 'q', is_personal: true }] }],
  [{ providerSpecificData: { organizationId: 'c' } }, { default_organization_id: 'u' }],
  [{}, {}],
  [{}, 'str'],
  [{}, 5],
  [{}, [1, 2]],
  [{}, true],
  [{ providerSpecificData: { organizationId: '  spaced  ' } }, null],
  [{ providerSpecificData: { organizationId: { 0: 'z0' } } }, null],
  [{ providerSpecificData: { organizationId: [null, 'second'] } }, null],
  [{ providerSpecificData: { organizationId: { id: [10, 20] } } }, null],
  [null, { default_organization_id: { id: 'du-obj' } }],
  [null, { default_organization_id: ['arr-id'] }],
  [null, { default_organization_id: 42 }],
  [null, { default_organization_id: true }],
  [null, { organizations: [{ id: 'o', is_personal: true }], default_organization_id: 'du' }],
  [null, { organizations: 'x', default_organization_id: 'du' }],
];
for (const [c, u] of orgCases) push('resolveZedOrganizationId', [c, u]);
push('resolveZedOrganizationId', [null, null]);
push('resolveZedOrganizationId', [undefined]);
push('resolveZedOrganizationId', [{ providerSpecificData: { organizationId: Buffer.from('orgbuf') } }, null]);
push('resolveZedOrganizationId', [{ providerSpecificData: { organizationId: 10n } }, null]);
push('resolveZedOrganizationId', [null, { organizations: new Map([['id', 'm']]) }]);
push('resolveZedOrganizationId', [null, { organizations: new Set([1]) }]);

// ---------- mapZedModel ----------
const models = [
  null, undefined, 0, 'x', [], {}, true, 5,
  { id: 'm1' },
  {
    id: 'claude-sonnet-4', display_name: 'Claude Sonnet 4', provider: 'anthropic',
    is_latest: true, max_token_count: 200000, max_token_count_in_max_mode: 400000,
    max_output_tokens: 64000, supports_tools: true, supports_images: true,
    supports_thinking: true, supports_disabling_thinking: false,
    supports_fast_mode: true, supports_server_side_compaction: false,
    supported_effort_levels: ['low', 'high'], supports_streaming_tools: true,
    supports_parallel_tool_calls: false, is_disabled: false, disabled_reason: null,
  },
  { id: 'm', displayName: 'DC', maxTokenCount: 100, maxTokenCountInMaxMode: 200, maxOutputTokens: 50, supportedEffortLevels: ['x'] },
  { id: 'm', display_name: '', displayName: 'FB' },
  { id: 'm', display_name: 0, displayName: 'FB2' },
  { id: 'm', display_name: 5 },
  { id: 'm', display_name: {} },
  { id: { id: 'nested-id' } },
  { id: { 0: 'zero-id' } },
  { id: ['a', 'b'] },
  { id: [1, 2] },
  { id: {} },
  { id: 5 },
  { id: true },
  { id: 10n },
  { id: '' },
  { id: 0 },
  { id: null },
  { id: false },
  { id: 'm', max_token_count: 0, maxTokenCount: 99 },
  { id: 'm', max_token_count: null, maxTokenCount: 99 },
  { id: 'm', max_output_tokens: '100' },
  { id: 'm', is_latest: 1 },
  { id: 'm', is_latest: 'yes' },
  { id: 'm', is_latest: '' },
  { id: 'm', supports_tools: {} },
  { id: 'm', supports_tools: 0 },
  { id: 'm', supported_effort_levels: 'str-levels' },
  { id: 'm', supported_effort_levels: null, supportedEffortLevels: ['fb'] },
  { id: 'm', supported_effort_levels: undefined, supportedEffortLevels: undefined },
  { id: 'm', disabled_reason: false },
  { id: 'm', disabled_reason: 0 },
  { id: 'm', disabled_reason: 'why-not' },
  { id: 'm', is_disabled: 1 },
  { id: 'm', provider: 5 },
  { id: 'm', provider: { nested: true } },
  { id: 'm', provider: null },
  { id: 'm', extra_key: 'ignored', another: [1] },
  { id: 'm', max_token_count: undefined, maxTokenCount: undefined },
];
for (const m of models) push('mapZedModel', [m]);
push('mapZedModel', [{ id: Buffer.from('buf-id') }]);
push('mapZedModel', [new Uint8Array([1, 2])]);
push('mapZedModel', [new Map([['id', 'map-id']])]);
push('mapZedModel', [new Date('2020-01-01T00:00:00Z')]);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), out.join('\n') + '\n');
console.log(`wrote ${out.length} inputs`);
