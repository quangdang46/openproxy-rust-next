// Manual parity harness: original imageSniff.js vs adapter (rust/image-sniff).
// Requires .imageSniff.orig.js next to the adapter — regenerate with:
//   git show HEAD~1:js/9router/open-sse/executors/chatgpt-web/imageSniff.js > js/9router/open-sse/executors/chatgpt-web/.imageSniff.orig.js
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/chatgpt-web/.imageSniff.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/chatgpt-web/imageSniff.js');

let pass = 0, fail = 0;
const fails = [];

function outcome(fn, arg) {
  try {
    return { ok: true, value: fn(arg) };
  } catch (e) {
    return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) };
  }
}

function eq(a, b) {
  try {
    assert.deepStrictEqual(a, b);
    return true;
  } catch {
    return false;
  }
}

function check(name, got, want) {
  if (eq(got, want)) { pass++; return; }
  fail++;
  if (fails.length < 15) fails.push({ name, got, want });
}

function runBoth(name, arg) {
  for (const fn of ['sniffImageFormat', 'sniffImageDimensions']) {
    check(`${fn} ${name}`, outcome(adapter[fn], arg), outcome(orig[fn], arg));
  }
}

// ---------- real image headers ----------
const png = Buffer.from([
  0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, // signature
  0, 0, 0, 0x0d, 'I', 'H', 'D', 'R',             // IHDR len+type
  0, 0, 0x04, 0, 0, 0x02, 0, 0,                   // width=1024 height=512 (8 bytes)
  8, 6, 0, 0, 0,                                  // bitdepth etc
]);
const pngSmall = Buffer.alloc(23); // < 24
const pngBadSig = Buffer.from(png); pngBadSig[0] = 0x88;
const pngShortIHDR = Buffer.alloc(24); pngShortIHDR.set([0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a], 0);

const gif = Buffer.from('GIF89a' + String.fromCharCode(0x40, 0x00, 0x30, 0x00) + 'x'.repeat(4));
const gif87 = Buffer.from('GIF87a' + String.fromCharCode(0xff, 0x7f, 0x01, 0x00));
const gifShort = Buffer.from('GIF8');
const gifWrong = Buffer.from('NOTGIF89a' + 'x'.repeat(10));

const webpVp8x = Buffer.concat([
  Buffer.from('RIFF'), Buffer.from([0x1a, 0, 0, 0]), Buffer.from('WEBP'),
  Buffer.from('VP8X'), Buffer.from([0x0a, 0, 0, 0]),
  Buffer.from([0, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
  Buffer.from([(0x2a) & 0xff, (0x2a >> 8) & 0xff, 0, 0xff & 0xff, 0, 0, 0]), // w-1=42, h-1=255? see below
]);
// rebuild VP8X precisely: bytes 24..29 = w-1 (3B LE) then h-1 (3B LE)
const vp8x = Buffer.alloc(30);
vp8x.write('RIFF', 0); vp8x.writeUInt32LE(22, 4); vp8x.write('WEBP', 8);
vp8x.write('VP8X', 12); vp8x.writeUInt32LE(10, 16);
vp8x[24] = 99; vp8x[25] = 1; vp8x[26] = 0;      // w-1 = 355 → w=356
vp8x[27] = 199; vp8x[28] = 0; vp8x[29] = 0;    // h-1 = 199 → h=200
const webpVp8 = Buffer.alloc(30);
webpVp8.write('RIFF', 0); webpVp8.write('WEBP', 8); webpVp8.write('VP8 ', 12);
webpVp8.writeUInt16LE(640 | 0, 26); webpVp8[26] = 0x80; webpVp8[27] = 0x02; // 640
webpVp8[28] = 0x58; webpVp8[29] = 0x02;                       // 600 & 0x3fff
const webpVp8l = Buffer.alloc(25);
webpVp8l.write('RIFF', 0); webpVp8l.write('WEBP', 8); webpVp8l.write('VP8L', 12);
webpVp8l.writeUInt32LE(0, 21); webpVp8l[21] = 0xff; webpVp8l[22] = 0x3f; // bits → w=(b&0x3fff)+1
const webpUnknown = Buffer.alloc(30);
webpUnknown.write('RIFF', 0); webpUnknown.write('WEBP', 8); webpUnknown.write('XXXX', 12);
const riffNotWebp = Buffer.alloc(30); riffNotWebp.write('RIFX', 0);

const jpeg = Buffer.concat([
  Buffer.from([0xff, 0xd8]),
  Buffer.from([0xff, 0xe0, 0x00, 0x10]), Buffer.alloc(14),       // APP0 len 16
  Buffer.from([0xff, 0xc0, 0x00, 0x11, 0x08]),                  // SOF0
  Buffer.from([0x01, 0x00, 0x02, 0x00]),                        // h=256 w=512 (BE at +5/+7)
  Buffer.alloc(9),
]);
const jpegNoSof = Buffer.concat([Buffer.from([0xff, 0xd8]), Buffer.from([0xff, 0xd9]), Buffer.alloc(12)]);
const jpegFill = Buffer.concat([Buffer.from([0xff, 0xd8]), Buffer.alloc(20, 0x11), Buffer.from([0xff, 0xc2, 0, 0x11, 8, 0, 0x40, 0, 0x30])]);
const jpegShort = Buffer.from([0xff, 0xd8]);
const jpegBadStart = Buffer.from([0xff, 0xd9, 0, 0, 0, 0, 0, 0, 0, 0]);

const cases = [
  ['empty', Buffer.alloc(0)],
  ['one byte', Buffer.from([0])],
  ['png', png],
  ['pngSmall', pngSmall],
  ['pngBadSig', pngBadSig],
  ['pngShortIHDR', pngShortIHDR],
  ['gif', gif],
  ['gif87', gif87],
  ['gifShort', gifShort],
  ['gifWrong', gifWrong],
  ['webpVp8x', vp8x],
  ['webpVp8xBuf', webpVp8x],
  ['webpVp8', webpVp8],
  ['webpVp8l', webpVp8l],
  ['webpUnknown', webpUnknown],
  ['riffNotWebp', riffNotWebp],
  ['jpeg', jpeg],
  ['jpegNoSof', jpegNoSof],
  ['jpegFill', jpegFill],
  ['jpegShort', jpegShort],
  ['jpegBadStart', jpegBadStart],
  ['Uint8 png', new Uint8Array(png)],
  ['Uint8 gif', new Uint8Array(gif)],
  ['Uint8 webp', new Uint8Array(vp8x)],
  ['Uint8 jpeg', new Uint8Array(jpeg)],
  ['array png-like', Array.from(png)],
  ['array jpeg-like', Array.from(jpeg)],
  ['string GIF', 'GIF89a'],
  ['string png-ish', String.fromCharCode(...png.subarray(0, 12))],
  ['null', null],
  ['undefined', undefined],
  ['number', 5],
  ['bool', true],
  ['empty obj', {}],
  ['lenobj jpeg', { length: 12, 0: 0xff, 1: 0xd8 }],
  ['lenobj str', { length: 3, toString: undefined }],
  ['nested', { length: '12', 0: 'x' }],
];

for (const [name, arg] of cases) runBoth(name, arg);

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
