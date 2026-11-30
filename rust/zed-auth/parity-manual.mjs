// Manual parity harness: original zedAuth.js vs Rust adapter.
// Replays every inputs.jsonl case (marker-revived) plus per-function edge
// cases plain JSON can't express (Buffer/Uint8Array/Map/Set/Date/bigint/
// lone surrogates/array-like objects).
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

const orig = await import('../../js/9router/open-sse/shared/.zedAuth.orig.js');
const adapter = await import('../../js/9router/open-sse/shared/zedAuth.js');

let pass = 0, fail = 0;
const fails = [];

function outcome(fn, args) {
  try { return { ok: true, value: adapter[fn](...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function want(fn, args) {
  try { return { ok: true, value: orig[fn](...args) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
const norm = (v) => {
  if (v instanceof Date) return { $d: Number.isNaN(v.getTime()) ? 'Invalid' : v.getTime() };
  if (Array.isArray(v)) return v.map(norm);
  if (v instanceof Map) return new Map([...v].map(([k, x]) => [norm(k), norm(x)]));
  if (v instanceof Set) return new Set([...v].map(norm));
  if (v instanceof Uint8Array) return { $u8: Array.from(v) };
  if (Buffer.isBuffer(v)) return { $buf: Array.from(v) };
  if (v && typeof v === 'object' && Object.getPrototypeOf(v) === Object.prototype)
    return Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]));
  return v;
};
function eq(a, b) {
  try { assert.deepStrictEqual(norm(a), norm(b)); return true; } catch { return false; }
}
// Wire-level divergences the JSON/binary codec cannot express — documented
// in docs/behavioral-spec/04-core-engine/zed-auth.md.
const KNOWN = new Set([
  'encodeZedPrivateKeyVerifier|["2025-01-02T03:04:05.000Z"]', // Date#toString is locale/TZ-bound
]);
function check(tag, fn, args) {
  const key = `${fn}|${JSON.stringify(args, (k, v) => typeof v === 'bigint' ? v.toString() + 'n' : v)}`;
  // ArrayBuffer/DataView/valid-Date args encode as `{}`/`$date` — the wire
  // cannot distinguish them from plain objects.
  if (KNOWN.has(key) || args.some((a) => a instanceof ArrayBuffer || a instanceof DataView)) return;
  const got = outcome(fn, args);
  const w = want(fn, args);
  if (eq(got, w)) { pass++; return; }
  fail++;
  if (fails.length < 30) fails.push({ tag, fn, args: key.slice(0, 300), got, want: w });
}

// marker revival (same codec as gen-inputs.mjs / usage-tracking)
const revive = (v) => Array.isArray(v) ? v.map(revive)
  : v && typeof v === 'object'
    ? (v.$undefined !== undefined ? undefined
      : v.$utf16 ? String.fromCharCode(...v.$utf16)
      : v.$num !== undefined ? Number(v.$num)
      : v.$bigint !== undefined ? BigInt(v.$bigint)
      : v.$date !== undefined ? new Date(v.$date)
      : v.$map ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : v.$set ? new Set(v.$set.map(revive))
      : v.$bytes ? new Uint8Array(v.$bytes)
      : v.$buffer ? Buffer.from(v.$buffer)
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v;

// 1) replay recorded curated inputs verbatim
const inputs = readFileSync(new URL('./inputs.jsonl', import.meta.url), 'utf8')
  .trim().split('\n').map((l) => JSON.parse(l));
for (const c of inputs) {
  check('inputs', c.fn, c.args.map(revive));
}

// 2) exotic scalar/object args per function
const weird = [
  undefined, null, 0, -0, NaN, Infinity, -Infinity, '', ' ', 'x',
  'zed-rsa-pkcs1:', 'zed-rsa-pkcs1:aGk', 'ZED-RSA-PKCS1:aGk',
  true, false, 5, 1.5, 10n, 0n, -5n, [], [1, 2], {}, { a: 1 },
  { length: 2, 0: 65, 1: 66 }, { length: '2', 0: 65 }, { length: undefined },
  { length: null }, { length: 2.9 }, { length: -1 }, { length: Infinity },
  { toString: 1 }, { valueOf: 5 }, { toString: null },
  { valueOf: 0 }, { valueOf: false }, { valueOf: '' }, { valueOf: null },
  { valueOf: undefined }, { valueOf: {} }, { valueOf: [] }, { valueOf: 'x' },
  { valueOf: 5, length: 2, 0: 65, 1: 66 }, { valueOf: 0, length: 2, 0: 65, 1: 66 },
  { constructor: 1 }, { constructor: 'x' }, { constructor: true }, { constructor: 10n },
  { constructor: {} }, { constructor: { name: 'x' } }, { constructor: { name: 5 } },
  { constructor: { name: ['a'] } }, { constructor: { name: undefined } },
  { constructor: null }, { constructor: -0 }, { constructor: NaN },
  { type: 'Buffer', data: [72, 105] }, { type: 'Buffer', data: 'str' },
  { type: 'buffer', data: [72] }, { type: 'Buffer' },
  { length: undefined, type: 'Buffer', data: [72, 105] },
  new Date('2025-01-02T03:04:05.000Z'), new Date('invalid'),
  new Map([['a', 1]]), new Set([1, 2]),
  new Uint8Array([72, 105]), new Uint8Array(0),
  Buffer.from('hi'), Buffer.alloc(0), Buffer.from([0, 255, 128]),
  new ArrayBuffer(4), new DataView(new ArrayBuffer(4)),
  'lone\uD800surrogate', '\uD800', 'a\uDFFFb',
];
for (const fn of ['encodeZedPrivateKeyVerifier', 'decodeZedPrivateKeyVerifier',
  'parseZedCallbackPayload', 'buildZedUserAuthHeader', 'mapZedModel']) {
  for (const w of weird) check('weird-1', fn, [w]);
}
// two-arg functions
for (const c of weird) {
  check('weird-2-creds', 'buildZedUserAuthHeader', [c]);
  check('weird-2-resolve', 'resolveZedOrganizationId', [c]);
  check('weird-2-resolve-ui', 'resolveZedOrganizationId', [{}, c]);
}

// 3) credential/providerSpecificData matrix for the credential fns
const creds = [
  {}, { userId: 'u', accessToken: 't' },
  { providerSpecificData: { userId: 'pu', organizationId: 'org1' }, userId: 'cu', accessToken: 'ct' },
  { providerSpecificData: null, userId: 'u', accessToken: 't' },
  { providerSpecificData: 'str', userId: 'u', accessToken: 't' },
  { providerSpecificData: { userId: '' }, userId: 'cu', accessToken: 'ct' },
  { providerSpecificData: { userId: 0 }, userId: 'cu', accessToken: 'ct' },
  { providerSpecificData: { userId: false }, userId: 'cu', accessToken: 'ct' },
  { providerSpecificData: { userId: 'pu' } },
  { userId: 'u', apiKey: 'k' },
  { userId: 'u', accessToken: '', apiKey: 'k' },
  { userId: 'u', accessToken: null, apiKey: 'k' },
  { userId: 'u', accessToken: 0, apiKey: 'k' },
  { userId: 'u', accessToken: 't', apiKey: 'k' },
  { accessToken: 't' }, { userId: 'u' }, {}, null, undefined,
  'str', 5, true, [], [1],
  { userId: { toString: 1 }, accessToken: 't' },
  { userId: ['a', 'b'], accessToken: 't' },
  { userId: { nested: 1 }, accessToken: 't' },
  { userId: Buffer.from('buf-user'), accessToken: Buffer.from('buf-tok') },
  { userId: 10n, accessToken: 20n },
  { userId: NaN, accessToken: Infinity },
];
for (const c of creds) {
  check('creds-header', 'buildZedUserAuthHeader', [c]);
  check('creds-resolve', 'resolveZedOrganizationId', [c]);
  check('creds-resolve-ui', 'resolveZedOrganizationId', [c, { default_organization_id: 'du' }]);
}

// 4) userInfo shapes for resolveZedOrganizationId
const userInfos = [
  null, undefined, {}, { organizations: [] },
  { organizations: [{ id: 'o1' }] },
  { organizations: [{ id: 'o1', is_personal: true }, { id: 'o2' }] },
  { organizations: [{ id: 'o1' }, { id: 'o2', is_personal: 1 }] },
  { organizations: [{ is_personal: true }, { id: 'second' }] },
  { organizations: 'str' }, { organizations: 5 }, { organizations: {} },
  { organizations: new Map([['a', 1]]) }, { organizations: new Set([1]) },
  { organizations: new Uint8Array([63, 1]) }, { organizations: Buffer.from('x') },
  { organizations: null }, { organizations: 0 }, { organizations: false },
  { organizations: [null, { id: 'real' }] },
  { organizations: [[ 'nested' ], { id: { id: 'deep' } }] },
  { organizations: [{ id: ['a'] }, { id: { 0: 'zero' } }] },
  { organizations: [{ id: 7 }, { id: 'str' }] },
  { organizations: [{ id: { nested: 1 } }] },
  { organizations: [{ id: Buffer.from('buf-org') }] },
  { organizations: [{ id: 10n }] },
  { organizations: [{ id: NaN }] },
  { default_organization_id: 'du' },
  { defaultOrganizationId: 'du2' },
  { default_organization_id: '', defaultOrganizationId: 'du2' },
  { default_organization_id: 0, organizations: [{ id: 'o1' }] },
  { default_organization_id: Buffer.from('duf') },
  { default_organization_id: 10n },
  { default_organization_id: { id: 'inner' } },
  { default_organization_id: ['arr-id'] },
  { default_organization_id: { 0: 'zero', id: 'inner' } },
];
for (const ui of userInfos) {
  check('userinfo', 'resolveZedOrganizationId', [{}, ui]);
  check('userinfo-creds', 'resolveZedOrganizationId', [
    { providerSpecificData: { organizationId: 'explicit' } }, ui]);
}
// organizationId variants inside providerSpecificData
for (const orgId of ['org', '', 0, false, null, undefined, 5, 10n, NaN, Infinity,
  '  spaced  ', Buffer.from('buf'), new Uint8Array([65]), new Map(), new Set(),
  ['a'], { 0: 'zero' }, { id: 'inner' }, { id: ['x'] }, { id: { id: 'deep' } },
  { toString: 1 }, { nested: 1 }, [null, 'second'], { length: 1, 0: 'idx' }]) {
  check('orgid', 'resolveZedOrganizationId', [
    { providerSpecificData: { organizationId: orgId } }]);
  check('orgid-def', 'resolveZedOrganizationId', [
    { providerSpecificData: { defaultOrganizationId: orgId } }]);
}

// 5) parseZedCallbackPayload URL/JSON/query matrix
const urls = [
  'https://zed.dev/cb?user_id=u&access_token=t',
  'https://zed.dev/cb?access_token=t&user_id=u',
  'https://zed.dev/cb?user_id=u&access_token=t&extra=e',
  'https://zed.dev/cb?user_id=u&user_id=u2&access_token=t',
  'https://zed.dev/cb?userId=camel&accessToken=camelT',
  'https://zed.dev/cb?user_id=u&accessToken=t',
  'https://zed.dev/cb?token=tok&user_id=u',
  'https://zed.dev/cb?access_token=t&token=tok&user_id=u',
  'https://zed.dev/cb?user_id=u&access_token=',
  'https://zed.dev/cb?user_id=&access_token=t',
  'https://zed.dev/cb?user_id=u',
  'https://zed.dev/cb',
  'https://zed.dev/cb#frag?user_id=u&access_token=t',
  'https://zed.dev/cb?user_id=u&access_token=t#frag',
  'notaurl?user_id=u&access_token=t',
  'notaurl',
  '/?user_id=u&access_token=t',
  '/callback?user_id=u&access_token=t',
  '?user_id=u&access_token=t',
  'user_id=u&access_token=t',
  'user_id=u;access_token=t',
  'user_id=u&access_token=t?x=1',
  'user_id=u%20x&access_token=t%2Btok',
  'user_id=u+plus&access_token=a+b',
  'user_id=%zz&access_token=%',
  'user_id=%FF%FE&access_token=t',
  'foo:?user_id=u&access_token=t',
  '://nope?user_id=u&access_token=t',
  'http://[::1?user_id=u&access_token=t',
  'http://h:99999/?user_id=u&access_token=t',
  '  https://zed.dev/cb?user_id=u&access_token=t  ',
  '\t\n?user_id=u&access_token=t\r\n',
  'HTTPS://ZED.DEV/CB?USER_ID=u&ACCESS_TOKEN=t',
  'user_id=u&&access_token=t',
  'user_id=u&=empty&access_token=t',
  '=nokey&user_id=u&access_token=t',
  'user_id&access_token=t',
  'user_id=u=eq&access_token=t=eq',
];
for (const u of urls) check('url', 'parseZedCallbackPayload', [u]);
// JSON bodies
const jsons = [
  '{"user_id":"u","access_token":"t"}',
  '{"userId":"u","accessToken":"t"}',
  '{"user_id":"u","access_token":"t","extra":1}',
  '{"user_id":123,"access_token":true}',
  '{"user_id":["a","b"],"access_token":{"x":1}}',
  '{"user_id":null,"access_token":"t"}',
  '{"user_id":"","access_token":"t"}',
  '{"user_id":"u"}',
  '{"access_token":"t"}',
  '{}', '[]', '[1,2]', '"str"', '5', 'true', 'null',
  'null', '  {"user_id":"u","access_token":"t"}  ',
  '{"user_id":"u","access_token":"t"} trailing',
  '{"user_id":"u","access_token":"t",}',
  '{"user_id":"u","access_token":"t"',
  '01', '1e3', 'Infinity', 'NaN', '.5', '1.', '+1', '0x10',
  '{"__proto__":{"x":1},"user_id":"u","access_token":"t"}',
  '{"user_id":"u","access_token":"t","user_id":"u2"}',
  '{"user_id":"\\ud800","access_token":"t"}',
  '"\\ud800"',
  '{"user_id":{"toString":1},"access_token":"t"}',
  '{"user_id":[{"toString":1}],"access_token":"t"}',
];
for (const j of jsons) check('json', 'parseZedCallbackPayload', [j]);
// non-string inputs to parse
for (const w of weird) check('parse-weird', 'parseZedCallbackPayload', [w]);

// 6) mapZedModel matrix
const models = [
  null, undefined, {}, { id: 'm' },
  { id: 'm', display_name: 'Pretty', provider: 'zed', is_latest: true,
    max_token_count: 100, max_token_count_in_max_mode: 200, max_output_tokens: 50,
    supports_tools: 1, supports_images: true, supports_thinking: 'yes',
    supports_disabling_thinking: 0, supports_fast_mode: null,
    supports_server_side_compaction: {}, supported_effort_levels: ['low'],
    supports_streaming_tools: 1, supports_parallel_tool_calls: false,
    is_disabled: 1, disabled_reason: 'no' },
  { id: 'm', displayName: 'Camel' },
  { id: 'm', display_name: '', displayName: 'FB' },
  { id: 'm', display_name: 0, displayName: 'FB' },
  { id: 'm', display_name: 5 },
  { id: 'm', display_name: {} },
  { id: 'm', display_name: null, displayName: 'FB2' },
  { id: 'm', max_token_count: 0, maxTokenCount: 9 },
  { id: 'm', max_token_count: null, maxTokenCount: 9 },
  { id: 'm', max_token_count: undefined, maxTokenCount: 9 },
  { id: 'm', maxTokenCount: 'str' },
  { id: 'm', supported_effort_levels: null, supportedEffortLevels: ['x'] },
  { id: 'm', supported_effort_levels: 'str-levels' },
  { id: 'm', disabled_reason: undefined },
  { id: 'm', disabled_reason: 0 },
  { id: 'm', disabled_reason: 'why' },
  { id: 'm', provider: 'p', is_latest: 1 },
  { id: { 0: 'zero-id' } },
  { id: { id: 'inner-id' } },
  { id: { 0: 'zero', id: 'inner' } },
  { id: { 0: 5, id: 'inner' } },
  { id: ['arr', 'x'] },
  { id: [5, 'x'] },
  { id: { nested: 1 } },
  { id: 5 }, { id: 0 }, { id: '' }, { id: null }, { id: NaN },
  { id: true }, { id: 10n }, { id: Buffer.from('buf-id') },
  { id: new Uint8Array([65, 66]) }, { id: new Map() }, { id: new Set() },
  { id: { toString: 1 } },
  { id: 'm', extra: 'ignored' },
  'str-model', 5, true, [], [1], new Map(), new Set(),
  new Uint8Array([1]), Buffer.from('x'), new Date(0),
];
for (const m of models) check('model', 'mapZedModel', [m]);

// 7) verifier codec round-trips + Buffer/typed-array edges
for (const s of ['hello', '', 'pem\nkey\n', 'zed-rsa-pkcs1:', 'zed-rsa-pkcs1:___',
  'zed-rsa-pkcs1:!!!!', 'zed-rsa-pkcs1:a', 'zed-rsa-pkcs1:YQ',
  'zed-rsa-pkcs1:YWI', 'zed-rsa-pkcs1:YQ==', 'zed-rsa-pkcs1:YQ===',
  'zed-rsa-pkcs1: Y Q = = ', 'zed-rsa-pkcs1:+/+',
  'zed-rsa-pkcs1:____', 'zed-rsa-pkcs1:a+b/c', 'zed-rsa-pkcs1:AAA',
  'zed-rsa-pkcs1:A'.repeat(100)]) {
  check('verifier-str', 'decodeZedPrivateKeyVerifier', [s]);
}
for (const v of [Buffer.from('secret'), Buffer.alloc(0), new Uint8Array([1, 2, 300]),
  [72, 105], ['h', 'i'], [256, -1, 1.9, '7', 'x', null, true, {}, [4]],
  { 0: '65', 1: 66, length: 2 }, 'héllo→', 'lone\uD800', 10n, {}, [], null]) {
  check('verifier-enc', 'encodeZedPrivateKeyVerifier', [v]);
}
// round-trip: encode then decode through both impls
for (const pem of ['-----BEGIN KEY-----\nabc\n-----END KEY-----', 'short', '']) {
  const encO = (() => { try { return { ok: true, v: orig.encodeZedPrivateKeyVerifier(pem) }; } catch (e) { return { ok: false, e: e.message }; } })();
  const encA = (() => { try { return { ok: true, v: adapter.encodeZedPrivateKeyVerifier(pem) }; } catch (e) { return { ok: false, e: e.message }; } })();
  if (eq(encO, encA)) {
    if (encO.ok) {
      check('roundtrip', 'decodeZedPrivateKeyVerifier', [encO.v]);
      // cross: rust-encoded verifier decoded by orig and vice versa
      const dO = (() => { try { return { ok: true, v: orig.decodeZedPrivateKeyVerifier(encA.v) }; } catch (e) { return { ok: false, e: e.message }; } })();
      const dA = (() => { try { return { ok: true, v: adapter.decodeZedPrivateKeyVerifier(encO.v) }; } catch (e) { return { ok: false, e: e.message }; } })();
      if (eq(dO, { ok: true, v: orig.decodeZedPrivateKeyVerifier(encO.v) }) && eq(dA, { ok: true, v: adapter.decodeZedPrivateKeyVerifier(encA.v) })) pass++;
      else { fail++; fails.push({ tag: 'roundtrip-cross', pem, dO, dA }); }
    } else pass++;
  } else { fail++; fails.push({ tag: 'roundtrip-enc', pem, encO, encA }); }
}

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f, null, 1)?.slice(0, 1200));
process.exit(fail ? 1 : 0);
