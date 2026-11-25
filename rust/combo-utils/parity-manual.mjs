// Manual parity harness: original combo.js helpers vs rust/combo-utils.
// Run from rust/combo-utils/: node parity-manual.mjs
// Requires .combo.orig.js next to the adapter — regenerate with:
//   git show <rev-before-adapter>:js/9router/open-sse/services/combo.js > js/9router/open-sse/services/.combo.orig.js
import { createRequire } from 'node:module';
const require = createRequire(import.meta.url);
const orig = await import('../../js/9router/open-sse/services/.combo.orig.js');
const rust = require('./index.cjs');

let pass = 0, fail = 0;
const fails = [];
function outcome(fn, ...args) {
  try { return { v: fn(...args) }; } catch (e) { return { e }; }
}
// Sets compare by insertion-ordered contents.
function norm(v) {
  if (v instanceof Set) return [...v];
  return v;
}
function show(x) {
  return x.e ? `THROW:${x.e.constructor.name}:${x.e.message}` : JSON.stringify(norm(x.v));
}
function check(name, method, args) {
  const a = outcome(m => m[method](...args), orig);
  const b = outcome(m => m[method](...args), rust);
  if (show(a) === show(b)) { pass++; return; }
  fail++;
  if (fails.length < 40) fails.push({ name, sa: show(a).slice(0, 300), sb: show(b).slice(0, 300) });
}

const lone = String.fromCharCode(0xD800);

// ---------- detectRequiredCapabilities ----------
const msg = (role, extra = {}) => ({ role, ...extra });
const bodies = [
  undefined, null, 0, '', 'str', 5, true, [], {},
  { messages: 'x' }, { messages: null }, { messages: [] },
  { messages: [null, 5, 'x', {}, [], true, undefined] },
  { messages: [msg('user', { content: 'plain text' })] },
  { messages: [msg('user', { content: 'has data:image/png;base64 inside' })] },
  { messages: [msg('user', { content: 'has data:audio/mp3 inside' })] },
  { messages: [msg('user', { content: 'has data:application/pdf inside' })] },
  { messages: [msg('user', { content: 'DATA:IMAGE/ uppercase' })] }, // case-sensitive
  { messages: [msg('user', { content: lone + 'data:image/' })] },
  { messages: [msg('user', { content: [{ type: 'image_url' }, { type: 'image' }, { type: 'input_image' }] })] },
  { messages: [msg('user', { content: [{ type: 'input_audio' }, { type: 'audio_url' }, { type: 'audio' }] })] },
  { messages: [msg('user', { content: [{ type: 'input_video' }, { type: 'video_url' }, { type: 'video' }] })] },
  { messages: [msg('user', { content: [{ type: 'file' }] })] }, // no mime → pdf
  { messages: [msg('user', { content: [{ type: 'document' }, { type: 'input_file' }] })] },
  { messages: [msg('user', { content: [{ type: 'file', input_audio: { format: 'mp3' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', input_audio: { format: 5 } }] })] }, // audio/5
  { messages: [msg('user', { content: [{ type: 'file', file: { file_data: 'data:image/jpeg;x' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', file: { file_data: 'notdata' } }] })] }, // no match → pdf
  { messages: [msg('user', { content: [{ type: 'file', file: { file_data: 5 } }] })] }, // String(5) no match → pdf
  { messages: [msg('user', { content: [{ type: 'file', file: { file_data: {} } }] })] }, // "[object Object]" → pdf
  { messages: [msg('user', { content: [{ type: 'file', source: { media_type: 'image/png' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', source: { media_type: 'application/pdf' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', source: { media_type: 5, data: 'data:video/mp4;x' } }] })] }, // source.data unreachable (media_type truthy non-string wins) → fmime=5 → addByMime skips → no pdf
  { messages: [msg('user', { content: [{ type: 'file', source: { data: 'data:;x' } }] })] }, // regex no match → fmime undefined → pdf
  { messages: [msg('user', { content: [{ type: 'file', source: { data: 'data:,x' } }] })] }, // capture empty → null → pdf
  { messages: [msg('user', { content: [{ type: 'file', inlineData: { mimeType: 'image/webp' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', fileData: { mimeType: 'audio/ogg' } }] })] },
  { messages: [msg('user', { content: [{ type: 'file', inlineData: { mimeType: '' }, fileData: { mimeType: 'video/mp4' } }] })] }, // '' falsy → fileData
  { messages: [msg('user', { content: [{ type: 'file', inlineData: { mimeType: 'image/png' }, fileData: { mimeType: 'video/mp4' } }] })] }, // inline wins
  { messages: [msg('user', { content: [null, 5, 'x', { type: 5 }, { type: 'text' }] })] },
  { messages: [msg('user', { images: ['a'] })] },
  { messages: [msg('user', { images: [] })] }, // empty → no vision
  { messages: [msg('user', { images: 'notarray' })] },
  { messages: [msg('user', { attachments: [{ contentType: 'image/png' }] })] },
  { messages: [msg('user', { attachments: [{ mediaType: 'application/pdf' }] })] },
  { messages: [msg('user', { attachments: [{ url: 'data:image/gif;base64,x' }] })] },
  { messages: [msg('user', { attachments: [{ url: 'data:;bad' }] })] }, // no capture → url truthy → vision!
  { messages: [msg('user', { attachments: [{ url: 'https://x' }] })] }, // url truthy, no mime → vision
  { messages: [msg('user', { attachments: [{ data: 'x' }] })] }, // data truthy → vision
  { messages: [msg('user', { attachments: [{ contentType: 5, url: 'data:image/png;x' }] })] }, // contentType truthy non-string → addByMime skip, NO vision fallback
  { messages: [msg('user', { attachments: [null, 0, '', false, { }] })] },
  { messages: [msg('user', { experimental_attachments: [{ contentType: 'video/mp4' }], attachments: [{ contentType: 'image/png' }] })] }, // exp wins
  { messages: [msg('user', { experimental_attachments: [], attachments: [{ contentType: 'image/png' }] })] }, // [] falsy? NO — [] is truthy! exp=[] → Array.isArray → loop none → attachments NOT consulted
  { messages: [msg('user', { image_url: 'x' })] },
  { messages: [msg('user', { image: {} })] },
  { messages: [msg('user', { audio_url: 'x' })] },
  { messages: [msg('user', { audio: 1 })] },
  { messages: [msg('assistant', { content: [{ type: 'image_url' }] }), msg('user', { content: 'clean' })] }, // history media NOT scanned
  { messages: [msg('user', { content: [{ type: 'image_url' }] }), msg('assistant', { content: 'a' }), msg('user', { content: 'tail' })] }, // only tail scanned → no vision
  { messages: [msg('user', { content: [{ type: 'image_url' }] }), msg('assistant', { content: 'a' }), msg('user', { content: [{ type: 'audio' }] })] }, // tail audio
  { messages: [msg('model', { content: [{ type: 'image_url' }] }), msg('user', { content: 'x' })] }, // 'model' role = assistant boundary
  { messages: [msg('user', { content: [{ type: 'image_url' }] })] }, // no assistant → ALL scanned
  { input: [{ role: 'user', content: [{ type: 'image_url' }] }] }, // responses shape — input items scanned via it.content
  { input: [{ content: [{ type: 'input_audio' }] }] }, // no role needed
  { input: 'notarray' },
  { input: [null] }, // it.content throws!
  { input: [5, 'x'] }, // it.content on primitives → undefined → ok
  { contents: [{ role: 'user', parts: [{ inlineData: { mimeType: 'image/png' } }] }] }, // gemini
  { contents: [{ parts: [{ fileData: { mimeType: 'application/pdf' } }] }] },
  { request: { contents: [{ parts: [{ inlineData: { mimeType: 'video/mp4' } }] }] } }, // antigravity wrapper
  { contents: [], request: { contents: [{ parts: [{ inlineData: { mimeType: 'image/png' } }] }] } }, // contents falsy? [] is TRUTHY → contents=[] wins → request ignored
  { contents: null, request: { contents: [{ parts: [{ type: 'image_url' }] }] } },
  { contents: [null] }, // c.parts throws!
  { contents: [5, 'x'] },
  { messages: [msg('user', { content: 'x' })], input: [{ content: [{ type: 'image_url' }] }], contents: [{ parts: [{ inlineData: { mimeType: 'audio/mp3' } }] }] }, // all three shapes
];
for (const b of bodies) check(`detect(${JSON.stringify(b)?.slice(0, 70)})`, 'detectRequiredCapabilities', [b]);

// ---------- isZeroContentResponse ----------
const izc = [
  undefined, null, 0, '', 'str', 5, true, [], {},
  { choices: [] },
  { choices: [null] }, { choices: [0] }, { choices: [''] }, { choices: [false] },
  { choices: [5] }, { choices: [{}] }, { choices: [[1]] },
  { choices: [{ message: null, delta: { content: 'x' } }] }, // message falsy → delta
  { choices: [{ message: { content: 'hi' }, finish_reason: 'stop' }] },
  { choices: [{ message: { content: '  ' }, finish_reason: 'stop' }] }, // ws-only → empty but normal finish → false? hasContent false, isNormalFinish true → condition (!isNormalFinish||special) false → NOT zero → check content branch too
  { choices: [{ message: { content: '' }, finish_reason: 'in_progress' }] },
  { choices: [{ message: { content: '' }, finish_reason: 'incomplete' }] },
  { choices: [{ message: { content: '' }, finish_reason: 'stop' }] }, // normal finish + empty → NOT zero
  { choices: [{ delta: { content: 'x' } }] }, // no finish → !isNormalFinish → but hasContent → false
  { choices: [{ message: { content: [{ type: 'text' }] } }] }, // array content len>0 → hasContent
  { choices: [{ message: { content: [] } }] }, // empty array → no content
  { choices: [{ message: { content: 5 } }] }, // non-string non-array → no content
  { choices: [{ message: { tool_calls: [{ id: 1 }] } }] }, // tool_calls → hasToolCalls
  { choices: [{ message: { tool_calls: [] } }] }, // empty → no
  { choices: [{ message: { function_call: { name: 'f' } } }] }, // function_call truthy
  { choices: [{ message: { function_call: null } }] },
  { choices: [{ message: { reasoning_content: 'thinking' } }] }, // reasoning → hasReasoning
  { choices: [{ message: { reasoning_content: '   ' } }] }, // ws → no
  { choices: [{ message: { reasoning_content: 5 } }] }, // non-string → no
  { choices: [{ message: { content: lone } }] }, // lone surrogate string → trim → len 1 → hasContent
  { choices: [{ message: { content: ' \t\n ' } }] }, // all-ws trim → empty
  { choices: [{ finish_reason: 'length' }] }, // no message → msg undefined → all false; finish length → normal → NOT zero
  { choices: [{ finish_reason: 'weird' }] }, // unknown finish → !normal → zero
  { choices: [{ message: { content: '' }, finish_reason: 'tool_calls' }] }, // tool_calls finish normal → not zero... wait hasToolCalls false but isNormalFinish true → condition false → then content branch
  { content: [{ type: 'text', text: 'hello' }] }, // anthropic has text → false
  { content: [{ type: 'text', text: '   ' }] }, // ws text → no content; stop_reason missing → zero
  { content: [{ type: 'text', text: '' }, { type: 'tool_use', name: 't' }] }, // tool_use → hasContent → false
  { content: [{ type: 'tool_result', content: 'x' }] }, // neither text nor tool_use → no content → zero
  { content: [{ type: 'text' }] }, // text missing → c.text?. → undefined → false → zero
  { content: [{ type: 'text', text: 5 }] }, // throws!
  { content: [{ type: 'text', text: {} }] }, // throws!
  { content: [{ type: 'text', text: null }] }, // nullish → false → zero
  { content: [null] }, // throws 'type'
  { content: [5, 'x', {}, []] }, // primitives → c.type undefined → skip → zero
  { content: [], stop_reason: 'end_turn' }, // empty → hasContent false; stop_reason truthy not special → false
  { content: [{ type: 'text', text: 'x' }], stop_reason: 'in_progress' }, // hasContent → false anyway
  { content: [{ type: 'text', text: '' }], stop_reason: 'in_progress' }, // no content + special → true
  { content: [{ type: 'text', text: '' }], stop_reason: 'max_tokens' }, // truthy non-special → false
  { choices: [{ message: { content: '' } }], content: [{ type: 'text', text: '' }] }, // BOTH branches — choices: finish undefined → !normal → zero via choices
  { choices: [{ message: { content: 'x' }, finish_reason: 'stop' }], content: [{ type: 'text', text: '' }] }, // choices hasContent → skip true; content: no content, stop missing → TRUE via anthropic!
];
for (const d of izc) check(`izc(${JSON.stringify(d)?.slice(0, 80)})`, 'isZeroContentResponse', [d]);

// ---------- getComboModelsFromData ----------
const combos = [
  undefined, null, 0, '', 'str', 5, true, [], {},
  [], [{ name: 'a', models: ['m1'] }], [{ name: 'a' }], [{ name: 'a', models: [] }],
  [{ name: 'a', models: 'abc' }], [{ name: 'a', models: 'a' }], [{ name: 'a', models: {} }],
  [{ name: 'a', models: { length: 2 } }], [{ name: 'a', models: { length: 0 } }],
  [{ name: 'a', models: { length: 'x' } }], [{ name: 'a', models: 5 }], [{ name: 'a', models: true }],
  [{ name: 'a', models: null }], [{ name: 'a', models: undefined }],
  [{ name: 'a', models: new Uint8Array([1, 2]) }], [{ name: 'a', models: new Uint8Array(0) }],
  [null], [5], ['x'], [{}], [{ name: 5, models: ['m'] }],
  { combos: [{ name: 'b', models: ['n1', 'n2'] }] },
  { combos: 'notarray' }, { combos: 5 }, { combos: null }, { combos: {} }, { combos: [] },
  { combos: [{ name: 'b', models: 'zz' }] },
  { other: 1 },
];
const modelStrs = [
  undefined, null, 0, '', 'combo', 'a/b', 'a', '/', 'x/y/z', 5, true, {}, [], ['/'], ['x'],
  NaN, -0, ' leading', 'trailing ', 'CON',
];
for (const ms of modelStrs) {
  for (const cd of combos) check(`gcmd(${JSON.stringify(ms)?.slice(0, 30)}, ${JSON.stringify(cd)?.slice(0, 50)})`, 'getComboModelsFromData', [ms, cd]);
}
// a couple of Set/Map modelStrs (non-array objects → includes missing)
for (const cd of combos.slice(0, 12)) {
  check('gcmd-set', 'getComboModelsFromData', [new Set(['x']), cd]);
  check('gcmd-map', 'getComboModelsFromData', [new Map(), cd]);
}

console.log(`\n${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
