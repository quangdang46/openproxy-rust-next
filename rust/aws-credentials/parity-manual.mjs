// Parity: rust/aws-credentials/index.cjs vs the JS original
// (open-sse/shared/.awsCredentials.orig.js). Replays inputs.jsonl plus edge
// matrices. env is always explicit except a few undefined-env cases where
// both sides read the same live process.env.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const rust = require('./index.cjs');
const oracle = await import('../../js/9router/open-sse/shared/.awsCredentials.orig.js');

let pass = 0, fail = 0;
const fails = [];
function check(fn, args) {
  let got, want;
  try { got = { ok: true, value: rust[fn](...args) }; }
  catch (e) { got = { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
  try { want = { ok: true, value: oracle[fn](...args) }; }
  catch (e) { want = { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
  try {
    assert.deepStrictEqual(got, want);
    pass++;
  } catch {
    fail++;
    if (fails.length < 30) fails.push({ fn, args: JSON.stringify(args, (k, v) => typeof v === 'bigint' ? v + 'n' : v).slice(0, 300), got, want });
  }
}
const rev = (v) => Array.isArray(v) ? v.map(rev)
  : v && typeof v === 'object'
    ? (Object.keys(v).length === 1 && '$undefined' in v ? undefined
      : Object.keys(v).length === 1 && '$utf16' in v
        ? String.fromCharCode(...v.$utf16)
      : Object.keys(v).length === 1 && '$num' in v ? Number(v.$num)
      : Object.keys(v).length === 1 && '$bigint' in v ? BigInt(v.$bigint)
      : Object.keys(v).length === 1 && '$date' in v ? new Date(v.$date)
      : Object.keys(v).length === 1 && '$bytes' in v ? new Uint8Array(v.$bytes)
      : Object.keys(v).length === 1 && '$buffer' in v ? Buffer.from(v.$buffer)
      : Object.keys(v).length === 1 && '$map' in v ? new Map(v.$map.map(([k, x]) => [rev(k), rev(x)]))
      : Object.keys(v).length === 1 && '$set' in v ? new Set(v.$set.map(rev))
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, rev(x)])))
    : v;

// 1) replay recorded inputs verbatim (env is always explicit there)
const inputs = readFileSync(new URL('./inputs.jsonl', import.meta.url), 'utf8')
  .trim().split('\n').map((l) => JSON.parse(l));
for (const { fn, args } of inputs) check(fn, args.map(rev));

// 2) edge matrices the corpus may miss
const credsCases = [
  null, undefined, 0, '', 'x', true, false, {}, [], [null],
  { providerSpecificData: null }, { providerSpecificData: {} },
  { providerSpecificData: { profile: 'p' } }, { providerSpecificData: { profile: '' } },
  { providerSpecificData: { profile: 0 } }, { providerSpecificData: { profile: {} } },
  { providerSpecificData: { region: 'r' } },
  { providerSpecificData: 'str' }, { providerSpecificData: 0 },
  { providerSpecificData: { profile: 'p', region: 'ignored' } },
  new Date(NaN), new Uint8Array([1]), Buffer.from('x'), new Map(), new Set(),
  'lone\uD800surrogate', 10n, -0, NaN, Infinity,
];
const envCases = [
  {}, { AWS_REGION: 'us-east-1' }, { AWS_REGION: '  pad  ' }, { AWS_REGION: '' },
  { AWS_REGION: null }, { AWS_REGION: undefined }, { AWS_REGION: 0 }, { AWS_REGION: false },
  { AWS_REGION: 'A' }, { AWS_REGION: 'a'.repeat(31) }, { AWS_REGION: 'a'.repeat(32) },
  { AWS_REGION: 'a-b-c-1' }, { AWS_REGION: '-bad' }, { AWS_REGION: 'bad-' },
  { AWS_REGION: 'has space' }, { AWS_REGION: 'under_score' }, { AWS_REGION: 'dot.com' },
  { AWS_REGION: 123 }, { AWS_REGION: true }, { AWS_REGION: {} }, { AWS_REGION: [] },
  { AWS_REGION: 10n }, { AWS_REGION: NaN }, { AWS_REGION: Infinity },
  { AWS_DEFAULT_REGION: 'def-1' }, { AWS_REGION: '', AWS_DEFAULT_REGION: 'def-2' },
  { AWS_REGION: 'bad region', AWS_DEFAULT_REGION: 'ok-1' },
  null, undefined, 5, 'str', true, [], {}, new Date(NaN), 10n,
];
for (const c of credsCases) {
  check('detectCredentialMode', [c]);
  for (const e of envCases) check('resolveRegion', [c, e]);
}
// undefined env → live process.env on both sides
for (const c of [{}, null, { providerSpecificData: { region: 'psd-1' } }]) {
  check('resolveRegion', [c]);
  check('resolveRegion', [c, undefined]);
}

console.log(`parity: ${pass} pass / ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
