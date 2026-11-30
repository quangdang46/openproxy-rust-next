// Fuzz parity: random JS values through both impls, all 6 ported exports.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/shared/.zedAuth.orig.js');
const adapter = await import('../../js/9router/open-sse/shared/zedAuth.js');

let seed = 0x51ed270b;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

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

const scalarPool = [undefined, null, true, false, 0, -0, 1, -1, 0.5, -2.5, NaN,
  Infinity, -Infinity, '', ' ', 'x', 'zed-rsa-pkcs1:', 'zed-rsa-pkcs1:YWI',
  'zed-rsa-pkcs1:____', 'a', '1', '{}', 'null', '[]', '5', '?', '&', '%',
  'user_id=u&access_token=t', 'https://x/?user_id=u&access_token=t',
  'lone\uD800', '\uD800x', 'a\uDFFFb', [], [1, 'a'], {}, { a: 1 },
  { user_id: 'u', access_token: 't' }, { userId: 'u', accessToken: 't' },
  10n, 0n, -3n, new Date(0), new Date('x'), new Date('2020-06-01T12:00:00Z'),
  new Map([['k', 1]]), new Set([1, 2]), new Uint8Array([72, 105]),
  new Uint8Array(0), Buffer.from('hi'), Buffer.alloc(0),
  { length: 2, 0: 65, 1: 66 }, { length: 'x' }, { valueOf: 5 },
  { constructor: 1 }, { type: 'Buffer', data: [72] }];
const credKeys = ['userId', 'accessToken', 'apiKey', 'providerSpecificData',
  'organizationId', 'defaultOrganizationId', 'systemId'];
const orgKeys = ['id', 'is_personal', 'default_organization_id',
  'defaultOrganizationId', 'organizations'];
const modelKeys = ['id', 'display_name', 'displayName', 'provider', 'is_latest',
  'max_token_count', 'maxTokenCount', 'max_token_count_in_max_mode',
  'maxTokenCountInMaxMode', 'max_output_tokens', 'maxOutputTokens',
  'supports_tools', 'supports_images', 'supports_thinking',
  'supports_disabling_thinking', 'supports_fast_mode',
  'supports_server_side_compaction', 'supported_effort_levels',
  'supportedEffortLevels', 'supports_streaming_tools',
  'supports_parallel_tool_calls', 'is_disabled', 'disabled_reason'];

function randValue(depth) {
  const r = rand();
  if (depth > 2 || r < 0.55) return pick(scalarPool);
  if (r < 0.75) {
    const n = ri(4);
    return Array.from({ length: n }, () => randValue(depth + 1));
  }
  const n = ri(4);
  const o = {};
  const keyPool = pick([credKeys, orgKeys, modelKeys, ['user_id', 'access_token', 'token', 'accessToken', 'userId', 'a', 'b']]);
  for (let i = 0; i < n; i++) o[pick(keyPool)] = randValue(depth + 1);
  return o;
}

const fns = ['encodeZedPrivateKeyVerifier', 'decodeZedPrivateKeyVerifier',
  'parseZedCallbackPayload', 'buildZedUserAuthHeader', 'mapZedModel',
  'resolveZedOrganizationId'];

const dumpArgs = (args) => JSON.stringify(args, (k, v) =>
  typeof v === 'bigint' ? v.toString() + 'n' : v)?.slice(0, 300);
// Wire-unrepresentable values anywhere in the arg tree: ArrayBuffer/DataView
// encode as `{}`; a revived Date's Date#toString is locale-bound.
const badArg = (a) => {
  if (a instanceof ArrayBuffer || a instanceof DataView) return true;
  if (a instanceof Date) return !Number.isNaN(a.getTime());
  if (Array.isArray(a)) return a.some(badArg);
  if (a instanceof Map) return [...a.keys()].some(badArg) || [...a.values()].some(badArg);
  if (a instanceof Set) return [...a].some(badArg);
  if (a && typeof a === 'object' && !(a instanceof Uint8Array) && !Buffer.isBuffer(a))
    return Object.values(a).some(badArg);
  return false;
};

let pass = 0, fail = 0;
const fails = [];
const N = 20000;
for (let i = 0; i < N; i++) {
  const fn = pick(fns);
  const argc = fn === 'resolveZedOrganizationId' ? (rand() < 0.7 ? 2 : 1)
    : 1;
  const args = argc === 2 ? [randValue(0), randValue(0)] : [randValue(0)];
  // ArrayBuffer/DataView/valid-Date can't cross the wire — skip those args.
  if (args.some(badArg)) continue;
  const got = outcome(fn, args);
  const w = want(fn, args);
  if (eq(got, w)) { pass++; continue; }
  fail++;
  if (fails.length < 20) fails.push({ fn, args: dumpArgs(args), got, want: w });
}

console.log(`fuzz-parity: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f, null, 1)?.slice(0, 1500));
process.exit(fail ? 1 : 0);
