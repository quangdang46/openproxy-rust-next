// Generates inputs.jsonl for `rust-anything record rust/aws-credentials --inputs`.
// Covers detectCredentialMode truthiness edges and resolveRegion's
// candidate precedence, trim, region-pattern validation, and the
// JSON.stringify(rawRegion) error path (incl. BigInt throw).
// env is ALWAYS passed explicitly — omitting it hits `process.env`,
// which is nondeterministic.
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

// ---------- detectCredentialMode ----------
for (const c of [
  null, undefined, 0, 5, -3, 1.5, NaN, Infinity, '', 'x', true, false, 0n, 10n,
  [], [1], {}, { providerSpecificData: null }, { providerSpecificData: undefined },
  { providerSpecificData: 0 }, { providerSpecificData: '' }, { providerSpecificData: false },
  { providerSpecificData: 5 }, { providerSpecificData: 'x' }, { providerSpecificData: true },
  { providerSpecificData: {} }, { providerSpecificData: [] }, { providerSpecificData: [] },
  { providerSpecificData: { profile: undefined } }, { providerSpecificData: { profile: null } },
  { providerSpecificData: { profile: 0 } }, { providerSpecificData: { profile: '' } },
  { providerSpecificData: { profile: false } }, { providerSpecificData: { profile: 'p' } },
  { providerSpecificData: { profile: 5 } }, { providerSpecificData: { profile: true } },
  { providerSpecificData: { profile: {} } }, { providerSpecificData: { profile: [] } },
  { providerSpecificData: { profile: 'p', accessKeyId: 'AKIA' } },
  { providerSpecificData: { other: 1 } },
  'str', new Date(NaN), new Uint8Array([1]), Buffer.from('x'), new Map([['a', 1]]),
]) push('detectCredentialMode', [c]);

// ---------- resolveRegion: env shapes ----------
const ENVS = [
  {}, { AWS_REGION: undefined }, { AWS_REGION: null }, { AWS_REGION: '' },
  { AWS_REGION: 0 }, { AWS_REGION: false }, { AWS_REGION: 'us-west-2' },
  { AWS_DEFAULT_REGION: 'sa-east-1' },
  { AWS_REGION: 'ap-south-1', AWS_DEFAULT_REGION: 'sa-east-1' },
  { AWS_REGION: '', AWS_DEFAULT_REGION: 'eu-central-1' },
  { AWS_REGION: null, AWS_DEFAULT_REGION: 'af-south-1' },
  { AWS_REGION: '  spaced  ' }, { AWS_REGION: 'UPPER-1' }, { AWS_REGION: 'has_underscore' },
  { AWS_REGION: 'a'.repeat(32) }, { AWS_REGION: 'a'.repeat(31) }, { AWS_REGION: '-' },
  { AWS_REGION: '0-9-x' }, { AWS_REGION: '☃' }, { AWS_REGION: 123 }, { AWS_REGION: true },
  { AWS_REGION: {} }, { AWS_REGION: [] }, { AWS_REGION: [1, 2] }, { AWS_REGION: NaN },
  { AWS_REGION: Infinity }, { AWS_REGION: 10n }, { AWS_REGION: new Date('2020-01-01T00:00:00Z') },
  { AWS_DEFAULT_REGION: 5 }, { AWS_DEFAULT_REGION: {} },
  null, 5, 'env-string', true, [], [1], new Uint8Array([65]),
];

// ---------- resolveRegion: credential shapes ----------
const CREDS = [
  {}, null, undefined, 5, 'x', true,
  { providerSpecificData: null }, { providerSpecificData: {} },
  { providerSpecificData: { region: 'eu-west-1' } },
  { providerSpecificData: { region: '  eu-west-1  ' } },
  { providerSpecificData: { region: '' } },
  { providerSpecificData: { region: 'UPPER' } },
  { providerSpecificData: { region: 7 } },
  { providerSpecificData: { region: true } },
  { providerSpecificData: { region: {} } },
  { providerSpecificData: { region: [] } },
  { providerSpecificData: { region: 10n } },
  { providerSpecificData: { region: 'a'.repeat(40) } },
  { providerSpecificData: { region: 'valid-region-1' } },
  { providerSpecificData: 'notanobject' },
  { providerSpecificData: 5 },
];

for (const env of ENVS) {
  for (const creds of CREDS) push('resolveRegion', [creds, env]);
}
// A few same-source repeats to cover find() short-circuit on first truthy.
for (const env of [{}, { AWS_REGION: 'r1', AWS_DEFAULT_REGION: 'r2' }, { AWS_REGION: 'bad region!', AWS_DEFAULT_REGION: 'ok-1' }]) {
  push('resolveRegion', [{ providerSpecificData: { region: 'psd-1' } }, env]);
}

writeFileSync(new URL('./inputs.jsonl', import.meta.url), out.join('\n') + '\n');
console.log(`${out.length} cases`);
