// Fuzz parity: random/mutated byte buffers + random arg types through both
// sniffImageFormat and sniffImageDimensions.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/chatgpt-web/.imageSniff.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/chatgpt-web/imageSniff.js');

let seed = 0x9e3779b9;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);

function outcome(fn, arg) {
  try {
    return { ok: true, value: fn(arg) };
  } catch (e) {
    return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) };
  }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

// Seed corpus: real headers + mutations.
const seeds = [
  Buffer.from([0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a,0,0,0,0x0d,0x49,0x48,0x44,0x52,0,0,4,0,0,2,0,0,8,6,0,0,0]),
  Buffer.from('GIF89a' + String.fromCharCode(0x40,0,0x30,0) + 'x'.repeat(8)),
  (() => { const b = Buffer.alloc(30); b.write('RIFF',0); b.writeUInt32LE(22,4); b.write('WEBP',8); b.write('VP8X',12); b[24]=99;b[25]=1;b[26]=0;b[27]=199;b[28]=0;b[29]=0; return b; })(),
  (() => { const b = Buffer.alloc(30); b.write('RIFF',0); b.write('WEBP',8); b.write('VP8 ',12); b[26]=0x80;b[27]=0x02;b[28]=0x58;b[29]=0x02; return b; })(),
  (() => { const b = Buffer.alloc(25); b.write('RIFF',0); b.write('WEBP',8); b.write('VP8L',12); b[21]=0xff;b[22]=0x3f; return b; })(),
  Buffer.concat([Buffer.from([0xff,0xd8]), Buffer.from([0xff,0xe0,0,0x10]), Buffer.alloc(14), Buffer.from([0xff,0xc0,0,0x11,8,1,0,2,0]), Buffer.alloc(9)]),
  Buffer.concat([Buffer.from([0xff,0xd8]), Buffer.alloc(20,0x11), Buffer.from([0xff,0xc2,0,0x11,8,0,0x40,0,0x30])]),
  Buffer.from([0xff,0xd8]),
];

function mutate(buf) {
  let b = Buffer.from(buf);
  const n = 1 + ri(4);
  for (let i = 0; i < n; i++) {
    const op = ri(4);
    if (op === 0 && b.length) b[ri(b.length)] = ri(256);
    else if (op === 1 && b.length > 1) b = Buffer.from(b.subarray(0, ri(b.length))); // truncate
    else if (op === 3 && b.length > 1) b.writeUInt16BE(ri(65536), ri(b.length - 1));
  }
  return b;
}

const exotic = [
  () => null, () => undefined, () => ri(100), () => rand() < 0.5,
  () => 'GIF89a', () => 'x'.repeat(ri(40)),
  () => ({}), () => ({ length: ri(40) }),
  () => ({ length: ri(40), toString: undefined }),
  () => ({ length: '12', 0: 'x' }),
  () => Array.from({ length: ri(30) }, () => ri(256)),
  () => new Uint8Array(seeds[ri(seeds.length)]),
  () => ({ length: 30, 0: 0xff, 1: 0xd8, 2: ri(256), 3: ri(256) }),
];

const N = parseInt(process.env.FUZZ_N || '20000', 10);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  let arg;
  if (rand() < 0.75) {
    arg = rand() < 0.5 ? seeds[ri(seeds.length)] : mutate(seeds[ri(seeds.length)]);
  } else {
    arg = exotic[ri(exotic.length)]();
  }
  for (const fn of ['sniffImageFormat', 'sniffImageDimensions']) {
    const g = outcome(adapter[fn], arg);
    const w = outcome(orig[fn], arg);
    if (eq(g, w)) pass++;
    else {
      fail++;
      if (fails.length < 10) fails.push({ i, fn, arg: arg instanceof Buffer ? 'buf:' + arg.toString('hex').slice(0, 80) : String(arg), got: g, want: w });
    }
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
