// Generates inputs.jsonl for rust-anything record — record-codec markers.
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

const out = [];
const add = (fn, ...args) => out.push(JSON.stringify({ fn, args: args.map(enc) }));
const msg = (role, extra = {}) => ({ role, ...extra });

// --- curated detectRequiredCapabilities coverage ---
const bodies = [
  undefined, null, 0, '', 'x', true, [], {},
  { messages: [] },
  { messages: [msg('user', { content: 'hi' })] },
  { messages: [msg('assistant', { content: [{ type: 'image', source: { type: 'base64', media_type: 'image/png', data: 'x' } }] }), msg('user', { content: 'hi' })] },
  { messages: [msg('user', { content: [{ type: 'image_url', image_url: { url: 'https://x/i.png' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', file: { file_data: 'data:application/pdf;base64,AA' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', source: { media_type: 'audio/mpeg', data: 'x' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', source: { data: 'data:video/mp4;base64,x' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', source: { media_type: 5 } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', file: { file_data: 'not-a-uri' } }] })] },
  { messages: [msg('user', { content: [{ type: 'input_audio', input_audio: { data: 'x' } }] })] },
  { messages: [msg('user', { content: [{ type: 'input_file', file_data: 'data:application/pdf;base64,x' }] })] },
  { messages: [msg('user', { content: 'see data:image/png;base64,AAAA here' })] },
  { messages: [msg('user', { content: 'see data:;base64,AAAA and data:,BBBB' })] },
  { messages: [msg('user', { content: 'lone�surrogate' })] },
  { messages: [msg('user', { content: [{ type: 'text', text: 'hi' }, { type: 'image_url', image_url: { url: 'data:image/webp;base64,x' } }] })] },
  { messages: [msg('user', { content: [{ type: 'tool_use', name: 'f' }] }), msg('assistant', {}), msg('user', { content: [{ type: 'image', source: {} }] })] },
  { messages: [msg('system', { content: [{ type: 'image' }] }), msg('user', { content: 'plain' })] },
  { messages: [msg('user', { content: [{ type: 'image', source: { media_type: 'IMAGE/JPEG' } }] })] },
  { input: [{ role: 'user', content: [{ type: 'file', file_data: 'data:audio/ogg;base64,x' }] }] },
  { contents: [{ role: 'user', parts: [{ inlineData: { mimeType: 'image/gif' } }] }] },
  { contents: [{ role: 'model', parts: [{ fileData: { mimeType: 'application/pdf' } }] }, { role: 'user', parts: [{ text: 'x' }] }] },
  { request: { contents: [{ role: 'user', parts: [{ inlineData: { mime_type: 'video/webm' } }] }] } },
  { messages: 'not-an-array', input: [{ content: [{ type: 'image_url', image_url: { url: 'data:image/png;base64,x' } }] }] },
  { messages: [msg('user', { content: 5 }), msg('user', { content: [{ type: 'file' }] })] },
  { messages: [msg('user', { attachments: [{ contentType: 'image/png' }] })] },
  { messages: [msg('user', { experimental_attachments: [{ content_type: 'audio/mpeg' }] })] },
  { messages: [msg('user', { content: [{ type: 'image_url', image_url: 'data:video/quicktime;base64,x' }] })] },
  { messages: [msg('user', { content: [{ type: 'image_url', image_url: { url: { toString: () => 'data:image/png;base64,x' } } }] })] },
];
for (const b of bodies) add('detectRequiredCapabilities', b);

// --- curated getComboModelsFromData coverage ---
const comboSets = [
  undefined, null, {}, { combos: [] }, { combos: [{ name: 'a', models: ['m1', 'm2'] }] },
  { combos: [{ name: 'a', models: [] }, { name: 'b', models: ['x'] }] },
  [{ name: 'a', models: ['m1'] }],
  'str', 5, true, [], [{ name: 'a' }], [{ name: 'a', models: 'not-array' }],
  { combos: [{ name: 'a', models: [1, null, 'm'] }] },
  { combos: { 0: { name: 'a', models: ['m'] } } },
  { combos: [{ name: 'a', models: ['m'] }, { name: 'a', models: ['m2'] }] },
];
const modelStrs = ['a', 'b', 'a/b', '/', 'x/y/z', '', 'combo', 'a ', ' a', 5, null, undefined, true, { toString: () => 'a' }, ['a'], { name: 'a' }];
for (const ms of modelStrs) for (const cd of comboSets) add('getComboModelsFromData', ms, cd);

// --- curated isZeroContentResponse coverage ---
const responses = [
  undefined, null, 0, '', 'x', true, [], {},
  { choices: [] },
  { choices: [{ message: { content: '' } }] },
  { choices: [{ message: { content: 'hi' } }] },
  { choices: [{ message: { content: null, tool_calls: [{ id: 't' }] } }] },
  { choices: [{ message: { content: '   ' } }] },
  { choices: [{ message: { content: [{ type: 'text', text: '' }] } }] },
  { choices: [{ delta: { content: '' } }] },
  { choices: [{ finish_reason: 'stop' }] },
  { content: [] },
  { content: [{ type: 'text', text: ' ' }] },
  { content: 'x' },
  { content: [{ type: 'tool_use', name: 'f' }] },
  { content: [{ type: 'thinking', thinking: 'deep' }] },
  { content: [{ type: 'redacted_thinking' }] },
  { content: [{ type: 'image' }] },
  { content: [{ type: 'text', text: 'ok', citations: [] }] },
  { choices: [{ message: { content: '' } }], content: [{ type: 'text', text: 'x' }] },
  { choices: 'x', content: 5 },
];
for (const r of responses) add('isZeroContentResponse', r);

// --- fuzz slice: same generator as fuzz-parity.mjs, deterministic seed ---
let seed = 0x243f6a88;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 0x100000000;
const pick = a => a[Math.floor(rnd() * a.length)];
const rint = n => Math.floor(rnd() * n);
const lone = () => (rnd() < 0.05 ? String.fromCharCode(0xD800) : '');
const STRS = ['vision', 'pdf', 'audioInput', 'videoInput', 'image/', 'data:image/x', 'data:;', 'data:,', 'data:audio/a', 'application/pdf', 'audio/', 'video/', '', 'x', lone() + 's', 'system', 'assistant', 'model', 'user', 'file', 'text', 'tool_use', 'image_url', 'input_file', 'in_progress', 'stop', 'length', 'a/b', '/', '  ', '\t\n '];
const PRIMS = [undefined, null, 0, 1, -1, 5, '', 'x', true, false, NaN, Infinity, 5n, lone()];
function rval(depth) {
  const r = rnd();
  if (depth > 3 || r < 0.35) return pick([...PRIMS, ...STRS]);
  if (r < 0.6) return Array.from({ length: rint(4) }, () => rval(depth + 1));
  const o = {};
  const n = rint(5);
  for (let i = 0; i < n; i++) o[pick(['role', 'content', 'type', 'text', 'parts', 'messages', 'input', 'contents', 'request', 'choices', 'message', 'delta', 'tool_calls', 'function_call', 'reasoning_content', 'finish_reason', 'stop_reason', 'images', 'attachments', 'experimental_attachments', 'image_url', 'image', 'audio_url', 'audio', 'name', 'models', 'combos', 'source', 'file', 'inlineData', 'fileData', 'input_audio', 'url', 'data', 'contentType', 'mediaType', 'format', 'file_data', 'media_type', 'mimeType', 'length', 'stop', 'extra'])] = rval(depth + 1);
  return o;
}
for (let i = 0; i < 2500; i++) {
  const v = rval(0);
  add('detectRequiredCapabilities', v);
  add('isZeroContentResponse', rval(0));
  add('getComboModelsFromData', rval(0), rval(0));
}

writeFileSync(new URL('./inputs.jsonl', import.meta.url), out.join('\n') + '\n');
console.log(`${out.length} inputs`);
