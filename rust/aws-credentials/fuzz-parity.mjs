// Fuzz parity: random credentials/env shapes through index.cjs vs the
// JS original. env is always explicit (undefined only in a dedicated
// section where both sides read the same live process.env).
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const rust = require('./index.cjs');
const oracle = await import('../../js/9router/open-sse/shared/.awsCredentials.orig.js');

let seed = 0x9e3779b9;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function outcome(mod, fn, args) {
  try { return { ok: true, value: mod[fn](...args) }; }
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
function unrepresentable(v, depth = 0) {
  if (depth > 5) return false;
  if (v === null || v === undefined) return false;
  const t = typeof v;
  if (t === 'function' || t === 'symbol') return true;
  if (t !== 'object') return false;
  if (v instanceof ArrayBuffer || v instanceof DataView || v instanceof RegExp ||
      v instanceof WeakMap || v instanceof WeakSet || v instanceof Promise || v instanceof Error) return true;
  if (Array.isArray(v)) return v.some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Map) return [...v.keys()].concat([...v.values()]).some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Set) return [...v].some((x) => unrepresentable(x, depth + 1));
  if (v instanceof Date || v instanceof Uint8Array || Buffer.isBuffer(v)) return false;
  const proto = Object.getPrototypeOf(v);
  if (proto !== Object.prototype && proto !== null) return true;
  return Object.values(v).some((x) => unrepresentable(x, depth + 1));
}

const scalars = [undefined, null, 0, -0, NaN, Infinity, -Infinity, '', ' ', 'x', 'a-b-1',
  'UPPER', 'a'.repeat(40), '☃', true, false, 5, -7, 1.5, 10n, 0n, -5n, [], [1], [null],
  {}, { a: 1 }, 'lone\uD800surrogate', '\uD800', new Map([['k', 'v']]), new Set([1]),
  new Uint8Array([65, 66]), new Uint8Array(0), Buffer.from('hi'), Buffer.alloc(0),
  new Date('2020-01-02T03:04:05Z'), new Date(NaN)];
const regionWords = ['us-east-1', 'eu-west-1', 'a', '0', '-', 'a-b', 'bad region',
  'UPPER', 'x'.repeat(31), 'x'.repeat(32), 'under_score', 'dot.com', '  pad  ', '',
  '☃', 123, true, {}, [], null, undefined, NaN, Infinity, 10n, 'valid-1'];

function randValue(depth = 0) {
  if (depth > 2) return pick(scalars);
  const k = ri(12);
  if (k < 5) return pick(scalars);
  if (k < 7) return pick(regionWords);
  if (k === 7) return { AWS_REGION: randValue(2), AWS_DEFAULT_REGION: randValue(2) };
  if (k === 8) return { profile: randValue(2) };
  if (k === 9) return { region: randValue(2) };
  if (k === 10) return { providerSpecificData: randValue(2) };
  return Array.from({ length: ri(3) }, () => randValue(depth + 1));
}
function randCreds() {
  const k = ri(10);
  if (k < 4) return randValue();
  if (k < 7) return { providerSpecificData: randValue(1) };
  if (k === 7) return { providerSpecificData: { profile: randValue(1), region: randValue(1) } };
  if (k === 8) return { apiKey: 'k', providerSpecificData: randValue(1) };
  return pick(scalars);
}
function randEnv() {
  const k = ri(12);
  if (k < 7) return { AWS_REGION: randValue(1), AWS_DEFAULT_REGION: randValue(1) };
  if (k < 9) return randValue(1);
  if (k === 9) return { AWS_REGION: pick(regionWords) };
  return pick(scalars);
}

let pass = 0, fail = 0;
const fails = [];
const N = 30000;
for (let i = 0; i < N; i++) {
  const fn = pick(['detectCredentialMode', 'resolveRegion']);
  let args;
  if (fn === 'detectCredentialMode') args = [randCreds()];
  else args = [randCreds(), randEnv()];
  if (args.some(unrepresentable)) continue;
  const got = outcome(rust, fn, args);
  const want = outcome(oracle, fn, args);
  const strip = (o) => (o.ok ? { ok: true, value: o.value } : { ok: false, error: o.error });
  if (eq(strip(got), strip(want))) { pass++; continue; }
  fail++;
  if (fails.length < 30)
    fails.push({ fn, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? v + 'n' : v).slice(0, 300), got, want });
}
console.log(`fuzz: ${pass} pass / ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
