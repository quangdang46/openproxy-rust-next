// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Both exports are fully deterministic (pure byte sniffing, no clock/env).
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

const fns = ['sniffImageFormat', 'sniffImageDimensions'];

// ---------- byte corpus ----------
const png = Buffer.from([
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a,
  0, 0, 0, 0x0d, 0x49, 0x48, 0x44, 0x52,
  0, 0, 4, 0, 0, 2, 0, 0, 8, 6, 0, 0, 0,
]);
const gif = Buffer.from('GIF89a' + String.fromCharCode(0x40, 0, 0x30, 0) + 'x'.repeat(8));
const vp8x = Buffer.alloc(30);
vp8x.write('RIFF', 0); vp8x.writeUInt32LE(22, 4); vp8x.write('WEBP', 8);
vp8x.write('VP8X', 12); vp8x.writeUInt32LE(10, 16);
vp8x[24] = 99; vp8x[25] = 1; vp8x[26] = 0; vp8x[27] = 199; vp8x[28] = 0; vp8x[29] = 0;
const vp8 = Buffer.alloc(30);
vp8.write('RIFF', 0); vp8.write('WEBP', 8); vp8.write('VP8 ', 12);
vp8[26] = 0x80; vp8[27] = 0x02; vp8[28] = 0x58; vp8[29] = 0x02;
const vp8l = Buffer.alloc(25);
vp8l.write('RIFF', 0); vp8l.write('WEBP', 8); vp8l.write('VP8L', 12);
vp8l[21] = 0xff; vp8l[22] = 0x3f;
const jpeg = Buffer.concat([
  Buffer.from([0xff, 0xd8]), Buffer.from([0xff, 0xe0, 0, 0x10]), Buffer.alloc(14),
  Buffer.from([0xff, 0xc0, 0, 0x11, 8, 1, 0, 2, 0]), Buffer.alloc(9),
]);
const jpeg2 = Buffer.concat([
  Buffer.from([0xff, 0xd8]), Buffer.alloc(20, 0x11),
  Buffer.from([0xff, 0xc2, 0, 0x11, 8, 0, 0x40, 0, 0x30]),
]);
const webpX = Buffer.alloc(30);
webpX.write('RIFF', 0); webpX.write('WEBP', 8); webpX.write('XXXX', 12);

const corpus = [
  Buffer.alloc(0), Buffer.from([0]), Buffer.from([0xff]),
  png, png.subarray(0, 23), Buffer.from(png).fill(0, 0, 1),
  gif, Buffer.from('GIF8'), Buffer.from('NOTGIF89a' + 'x'.repeat(10)),
  vp8x, vp8, vp8l, webpX,
  Buffer.alloc(30).fill(0x52), riffNotWebp(),
  jpeg, jpeg2, Buffer.from([0xff, 0xd8]), Buffer.from([0xff, 0xd9, 0, 0, 0, 0, 0, 0, 0, 0]),
  Buffer.from('RIFF'), Buffer.from('WEBP'),
];
function riffNotWebp() { const b = Buffer.alloc(30); b.write('RIFX', 0); return b; }

for (const b of corpus) {
  for (const fn of fns) push(fn, [b]);
  // truncations + Uint8Array view
  for (const n of [1, 3, 4, 8, 10, 12, 16, 20, 24, 25, 29, 30, 31]) {
    if (n <= b.length) for (const fn of fns) push(fn, [b.subarray(0, n)]);
  }
  for (const fn of fns) push(fn, [new Uint8Array(b)]);
}

// ---------- exotic arg pool ----------
const pool = [
  undefined, null, true, false, 0, 1, -1, 1.5, NaN, Infinity,
  '', 'a', 'GIF89a', 'GIF87a', 'RIFF', 'WEBP', 'x'.repeat(40),
  {}, { length: 0 }, { length: 3 }, { length: 10, 0: 0xff, 1: 0xd8 },
  { length: '12', 0: 'x' }, { length: 3, toString: undefined },
  { length: 30, toString: null }, { length: 2.5 },
  [], [0], [0xff, 0xd8], [0x89, 0x50, 0x4e, 0x47, 0, 0, 0, 0],
  [255, 216, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  ['G', 'I', 'F', '8', '9', 'a'],
  { 0: 0xff, 1: 0xd8, length: 12 },
  { length: 24, 0: 0x89, 1: 0x50, 2: 0x4e, 3: 0x47 },
];
for (const a of pool) for (const fn of fns) push(fn, [a]);

// mutated buffers — random byte flips on real headers
let seed = 12345;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
for (let i = 0; i < 300; i++) {
  const b = Buffer.from(corpus[i % corpus.length]);
  for (let j = 0; j < 3 && b.length; j++) b[Math.floor(rand() * b.length)] = Math.floor(rand() * 256);
  for (const fn of fns) push(fn, [b]);
}

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
