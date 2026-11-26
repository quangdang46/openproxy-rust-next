// Deterministic seeded fuzz: original deltaV1.js vs rust/chatgpt-web-delta.
import * as adapter from '../../js/9router/open-sse/executors/chatgpt-web/deltaV1.js';
import * as orig from '../../js/9router/open-sse/executors/chatgpt-web/.deltaV1.orig.js';

// xorshift32 PRNG
let seed = 0x9e3779b9;
const rnd = () => {
  seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; seed >>>= 0;
  return seed / 0xffffffff;
};
const pick = (a) => a[Math.floor(rnd() * a.length)];

const norm = (s) => (typeof s === 'string' ? s.replace(/[\uD800-\uDFFF]/g, '�') : s);
function outcome(fn, ...args) {
  try { return { ok: true, value: fn(...args) }; }
  catch (e) { return { ok: false, error: norm(e?.name + ': ' + (e?.message ?? String(e))) }; }
}
import { isDeepStrictEqual } from 'node:util';
function eq(a, b) {
  if (JSON.stringify(a) === JSON.stringify(b)) return true;
  return isDeepStrictEqual(a, b);
}

const POOL = [
  '', 'a', 'b', '/', '~', '0', '1', '-', '__proto__', 'constructor', 'prototype',
  'add', 'append', 'patch', 'replace', 'bogus', 'v1', 'delta', 'delta_encoding',
  'message', 'data', 'event', '[DONE]', '{"a":1}', 'null', 'true', '5', '-3',
  '1e999', '"str"', '[1,2]', '{"p":"/a","o":"add","v":1}', '{"x":',
];

function randSse() {
  const n = Math.floor(rnd() * 6);
  const parts = [];
  for (let i = 0; i < n; i++) {
    const kind = Math.floor(rnd() * 5);
    if (kind === 0) parts.push('event: ' + pick(POOL));
    else if (kind === 1) parts.push('data: ' + pick(POOL));
    else if (kind === 2) parts.push(':' + pick(POOL));
    else if (kind === 3) parts.push(pick(POOL));
    else parts.push('data:' + pick(POOL));
    parts.push(rnd() < 0.7 ? '\n\n' : '\n');
    if (rnd() < 0.1) parts.push('\r\n');
  }
  return parts.join('');
}

const PATHS = ['', '/', '/a', '/a/b', '/a/b/-', '/a/0', '/a/01', '/x/y/z', '/__proto__', '/~0', '/a~1b', '/-'];
const OPS = ['add', 'append', 'patch', 'replace', 'bogus', 'ADD'];
const VALS = [null, 0, 1, -1, 1.5, 's', 'a/b', true, false, [], [1, 'x'], {}, { k: 1 }, { a: { b: [1, 2] } }, ''];

function randDelta() {
  const d = {};
  if (rnd() < 0.8) d.p = pick(PATHS.concat([null, 5, undefined]).filter((x) => x !== undefined));
  if (rnd() < 0.85) d.o = pick(OPS);
  if (rnd() < 0.9) d.v = pick(VALS);
  return d;
}

function randItem() {
  const n = 1 + Math.floor(rnd() * 4);
  let s = '';
  for (let i = 0; i < n; i++) {
    const r = rnd();
    if (r < 0.15) s += 'event: delta_encoding\ndata: ' + pick(['"v1"', '"v2"', 'v1', 'null', '5', 'not-json']) + '\n\n';
    else if (r < 0.75) s += 'event: delta\ndata: ' + JSON.stringify(randDelta()) + '\n\n';
    else if (r < 0.85) s += 'data: [DONE]\n\n';
    else s += randSse();
  }
  return s;
}

let pass = 0, fail = 0;
const N = 30000;
const d1 = new orig.ChatGptWebDeltaV1Decoder();
const d2 = new adapter.ChatGptWebDeltaV1Decoder();

for (let i = 0; i < N; i++) {
  const item = randItem();
  const r1 = outcome(() => d1.ingest(item));
  const r2 = outcome(() => d2.ingest(item));
  if (!eq(r1, r2)) {
    fail++;
    if (fail <= 10) {
      console.log('INGEST FAIL iter', i, JSON.stringify(item).slice(0, 200));
      console.log('  orig:', JSON.stringify(r1).slice(0, 250));
      console.log('  rust:', JSON.stringify(r2).slice(0, 250));
      console.log('  doc1:', JSON.stringify(d1.snapshot())?.slice(0, 200));
      console.log('  doc2:', JSON.stringify(d2.snapshot())?.slice(0, 200));
    }
    continue;
  }
  const s1 = outcome(() => d1.snapshot());
  const s2 = outcome(() => d2.snapshot());
  if (!eq(s1, s2)) {
    fail++;
    if (fail <= 10) {
      console.log('SNAP FAIL iter', i, JSON.stringify(item).slice(0, 200));
      console.log('  orig:', JSON.stringify(s1).slice(0, 250));
      console.log('  rust:', JSON.stringify(s2).slice(0, 250));
    }
    continue;
  }
  pass++;
}
console.log(`${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
