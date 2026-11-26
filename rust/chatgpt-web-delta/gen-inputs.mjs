// Generates inputs.jsonl for rust-anything record — record-codec markers.
// Only parseChatGptWebEncodedItem is recorded (deterministic); the decoder
// class is js_only (stateful) — see rust-anything.json.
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
const add = (fn, ...args) => lines.push(JSON.stringify({ fn, args: args.map(enc) }));

const ssePool = [
  '', '\n', 'data: hello\n\n', 'data: {"a":1}\n\n',
  'event: delta\ndata: {"p":"/x","o":"add","v":1}\n\n',
  'event: delta_encoding\ndata: "v1"\n\n',
  'event: delta\ndata: line1\ndata: line2\n\n',
  ': comment\ndata: x\n\n',
  'data:x\n\ndata:y\n\n',
  'data:  x\n\n',
  'event:\ndata: x\n\n',
  'data: [DONE]\n\n',
  'data: not-json\n\n',
  'data: {"a":}\n\n',
  'data: {"a":1}\r\n\r\n',
  'data: {"a":1}\r\r',
  'event: a\ndata: 1\nunknown: field\ndata: 2\n\n',
  'data: "\\uD800"\n\n',
  'data: {"k\\uD800y":1}\n\n',
  'data: 123\n\n', 'data: null\n\n', 'data: true\n\n',
  'event: delta_encoding\ndata: v1\n\n',
  'data: {"big":1e999}\n\n',
  'no-colon-line\n\ndata: x\n\n',
  'data:\n\n', 'data: \n\n',
  'data:a\ndata:b\n\n',
  '  data: x\n\n', 'data : x\n\n',
  'event:delta\ndata:{"p":"","o":"patch","v":[{"p":"/a","o":"add","v":1}]}\n\n',
];
for (const s of ssePool) add('parseChatGptWebEncodedItem', s);
for (const bad of [null, undefined, 5, {}, [], true, [1, 2], { length: 3 }])
  add('parseChatGptWebEncodedItem', bad);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(lines.length, 'cases');
