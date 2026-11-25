// Fuzz parity: random bodies/responses/combo-data through orig vs rust.
// Run from rust/combo-utils/: node fuzz-parity.mjs
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.combo.orig.js');
const rust = require('./index.cjs');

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

function outcome(fn, ...args) { try { return { v: fn(...args) }; } catch (e) { return { e }; } }
function norm(v) { return v instanceof Set ? [...v] : v; }
function show(x) { return x.e ? `THROW:${x.e.constructor.name}:${x.e.message}` : JSON.stringify(norm(x.v)); }

let pass = 0, fail = 0;
const fails = [];
const N = 6000;
for (let i = 0; i < N; i++) {
  const body = rval(0);
  const a = outcome(m => m.detectRequiredCapabilities(body), orig);
  const b = outcome(m => m.detectRequiredCapabilities(body), rust);
  if (show(a) === show(b)) pass++;
  else { fail++; if (fails.length < 15) fails.push({ i, fn: 'detect', sa: show(a).slice(0, 200), sb: show(b).slice(0, 200), body: JSON.stringify(body)?.slice(0, 250) }); }

  const resp = rval(0);
  const c = outcome(m => m.isZeroContentResponse(resp), orig);
  const d = outcome(m => m.isZeroContentResponse(resp), rust);
  if (show(c) === show(d)) pass++;
  else { fail++; if (fails.length < 15) fails.push({ i, fn: 'izc', sa: show(c).slice(0, 200), sb: show(d).slice(0, 200), resp: JSON.stringify(resp)?.slice(0, 250) }); }

  const ms = rval(0);
  const cd = rval(0);
  const e = outcome(m => m.getComboModelsFromData(ms, cd), orig);
  const f = outcome(m => m.getComboModelsFromData(ms, cd), rust);
  if (show(e) === show(f)) pass++;
  else { fail++; if (fails.length < 15) fails.push({ i, fn: 'gcmd', sa: show(e).slice(0, 200), sb: show(f).slice(0, 200), ms: JSON.stringify(ms)?.slice(0, 120), cd: JSON.stringify(cd)?.slice(0, 200) }); }
}
console.log(`${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
