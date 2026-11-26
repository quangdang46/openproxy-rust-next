// Manual parity harness: original deltaV1.js vs rust/chatgpt-web-delta.
// Requires .deltaV1.orig.js next to the adapter — regenerate with:
//   git show HEAD:js/9router/open-sse/executors/chatgpt-web/deltaV1.js > js/9router/open-sse/executors/chatgpt-web/.deltaV1.orig.js
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/chatgpt-web/.deltaV1.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/chatgpt-web/deltaV1.js');

let pass = 0, fail = 0;
const fails = [];

// V8 embeds lone surrogates raw in error text; Rust uses U+FFFD.
const norm = (s) => (typeof s === 'string' ? s.replace(/[\uD800-\uDFFF]/g, '�') : s);

function outcome(fn, ...args) {
  try {
    return { ok: true, value: fn(...args) };
  } catch (e) {
    return { ok: false, error: norm(e?.message ?? String(e)) };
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

// ---------- parseChatGptWebEncodedItem ----------
const sseCases = [
  '',
  '\n',
  'data: hello\n\n',
  'data: {"a":1}\n\n',
  'event: delta\ndata: {"p":"/x","o":"add","v":1}\n\n',
  'event:delta_encoding\ndata: "v1"\n\n',
  'event: delta\ndata: line1\ndata: line2\n\n',
  ': comment\ndata: x\n\n',
  'data:x\n\ndata:y\n\n',           // no space after colon
  'data:  x\n\n',                    // two spaces → one stripped
  'event:\ndata: x\n\n',             // empty event → "message"
  'data: [DONE]\n\n',
  'data: [DONE]\n\nevent: delta\ndata: {}\n\n',
  'data: not-json\n\n',              // unparseable → no json key
  'data: {"a":}\n\n',
  'data: {"a":1}\r\n\r\n',           // CRLF
  'data: {"a":1}\r\r',               // lone CR
  'event: a\ndata: 1\nunknown: field\ndata: 2\n\n',
  'data: "\\uD800"\n\n',             // lone surrogate in JSON string
  'data: {"k\\uD800y":1}\n\n',       // lone surrogate key → $utf16obj
  'data: 123\n\n',
  'data: null\n\n',
  'data: true\n\n',
  'event: delta_encoding\ndata: v1\n\n', // unquoted → json is... parse fails? "v1" bare invalid JSON → no json
  'data: {"big":1e999}\n\n',         // Infinity
  'no-colon-line\n\ndata: x\n\n',
  'data:\n\n',                       // empty data value
  'data: \n\n',                      // space → stripped → empty
  'data:a\ndata:b\n\n',              // multiline join "a\nb"
  '  data: x\n\n',                   // leading spaces before field → field="  data" ignored
  'data : x\n\n',                    // space before colon → field "data " ignored
];
for (const s of sseCases) {
  check(`parse(${JSON.stringify(s).slice(0, 40)})`,
    outcome(orig.parseChatGptWebEncodedItem, s),
    outcome(adapter.parseChatGptWebEncodedItem, s));
}
for (const bad of [null, undefined, 5, {}, [], true]) {
  check(`parse nonstring ${JSON.stringify(bad)}`,
    outcome(orig.parseChatGptWebEncodedItem, bad),
    outcome(adapter.parseChatGptWebEncodedItem, bad));
}

// ---------- decoder sequences ----------
const enc = (name, obj) => `event: ${name}\ndata: ${JSON.stringify(obj)}\n\n`;
const rawData = (s) => `data: ${s}\n\n`;

const sequences = [
  // basic add/append/replace/patch
  ['delta_encoding', 'delta'],
  [],
  ['delta'],
  ['delta_encoding', 'delta', 'delta', 'delta'],
];

function runSeq(items) {
  const d1 = new orig.ChatGptWebDeltaV1Decoder();
  const d2 = new adapter.ChatGptWebDeltaV1Decoder();
  const trace = [];
  for (const item of items) {
    const r1 = outcome(() => d1.ingest(item));
    const r2 = outcome(() => d2.ingest(item));
    const snap1 = outcome(() => d1.snapshot());
    const snap2 = outcome(() => d2.snapshot());
    trace.push({ r1, r2, snap1, snap2 });
  }
  return trace;
}

const seqCases = [
  // [name, items[]]
  ['empty', []],
  ['encoding only', ['event: delta_encoding\ndata: "v1"\n\n']],
  ['encoding + root add', [
    'event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '', o: 'add', v: { a: 1 } }),
  ]],
  ['full doc ops', [
    'event: delta_encoding\ndata: "v1"\n\n'
      + enc('delta', { p: '', o: 'add', v: { a: { b: [1, 2] }, s: 'hi', n: null } })
      + enc('delta', { p: '/a/b/-', o: 'add', v: 3 })
      + enc('delta', { p: '/s', o: 'append', v: '!' })
      + enc('delta', { p: '/a/b/0', o: 'replace', v: 9 })
      + enc('delta', { p: '', o: 'patch', v: [{ p: '/s', o: 'append', v: '?' }, { p: '/new', o: 'add', v: 1 }] })
      + 'data: [DONE]\n\n',
  ]],
  ['inherit p/o', [
    'event: delta_encoding\ndata: "v1"\n\n'
      + enc('delta', { p: '/x', o: 'add', v: 1 })
      + enc('delta', { v: 2 })              // inherits /x add → replace? add on existing
      + enc('delta', { o: 'append', v: 3 }), // inherits p=/x, o=append → appendValue(2,3) throws
  ]],
  ['bad encoding', ['event: delta_encoding\ndata: "v2"\n\n']],
  ['encoding no json', ['event: delta_encoding\ndata: not-json\n\n']],
  ['delta before encoding', [enc('delta', { p: '', o: 'add', v: 1 })]],
  ['non-object delta', ['event: delta_encoding\ndata: "v1"\n\n' + rawData('[1,2]')]],
  ['unsafe key', ['event: delta_encoding\ndata: "v1"\n\n' + rawData('{"p":"","o":"add","v":{"__proto__":1}}')]],
  ['unsafe pointer', ['event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '/__proto__/x', o: 'add', v: 1 })]],
  ['bad op', ['event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '', o: 'frobnicate', v: 1 })]],
  ['missing path+op', ['event: delta_encoding\ndata: "v1"\n\n' + rawData('{"v":1}')]],
  ['null p', ['event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: null, o: 'add', v: 1 })]],
  ['patch non-array', ['event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '', o: 'patch', v: {} })]],
  ['patch bad entry', ['event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '', o: 'patch', v: [{ p: 5, o: 'add' }] })]],
  ['nested patch', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: { a: {} } })
    + enc('delta', { p: '/a', o: 'patch', v: 1 })]],
  ['path missing', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: { a: 1 } })
    + enc('delta', { p: '/zzz', o: 'add', v: 1 })]],
  ['array oob', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: [1] })
    + enc('delta', { p: '/5', o: 'add', v: 1 })]],
  ['array dash add', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: [1, 2] })
    + enc('delta', { p: '/-', o: 'add', v: 3 })]],
  ['array append elem', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: { list: ['a'] } })
    + enc('delta', { p: '/list/0', o: 'append', v: 'b' })]],
  ['append obj merge', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: { o: { x: 1, y: 2 } } })
    + enc('delta', { p: '/o', o: 'append', v: { y: 9, z: 3 } })]],
  ['append array spread', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: { l: [1] } })
    + enc('delta', { p: '/l', o: 'append', v: [2, 3] })]],
  ['append type mismatch', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: { n: 5 } })
    + enc('delta', { p: '/n', o: 'append', v: 'x' })]],
  ['pointer escapes', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: { 'a/b': { '~k': 1 } } })
    + enc('delta', { p: '/a~1b/~0k', o: 'replace', v: 2 })]],
  ['pointer no slash', ['event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: 'abc', o: 'add', v: 1 })]],
  ['root append null doc', [enc('delta', { p: '', o: 'append', v: { z: 1 } })]],
  ['root append str doc', [
    enc('delta', { p: '', o: 'add', v: 'ab' }),
    enc('delta', { p: '', o: 'append', v: 'cd' }),
  ]],
  ['re-encode resets', [
    'event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '', o: 'add', v: { a: 1 } })
      + 'event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '/b', o: 'add', v: 2 }),
  ]],
  ['done mid-stream', [
    'event: delta_encoding\ndata: "v1"\n\n' + enc('delta', { p: '', o: 'add', v: 1 }) + 'data: [DONE]\n\n'
      + enc('delta', { p: '', o: 'add', v: 2 }),
  ]],
  ['multi-line data json', [
    'event: delta_encoding\ndata: "v1"\n\n'
      + 'event: delta\ndata: {"p":"",\ndata: "o":"add","v":{"x":[1,\ndata: 2]}}\n\n',
  ]],
  ['big index', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: [0] })
    + enc('delta', { p: '/9007199254740991', o: 'add', v: 1 })]],
  ['leading zero index', ['event: delta_encoding\ndata: "v1"\n\n'
    + enc('delta', { p: '', o: 'add', v: [0] })
    + enc('delta', { p: '/01', o: 'add', v: 1 })]],
];

for (const [name, items] of seqCases) {
  const trace = runSeq(items);
  for (let i = 0; i < trace.length; i++) {
    const { r1, r2, snap1, snap2 } = trace[i];
    check(`${name}#${i} ingest`, r2, r1);
    check(`${name}#${i} snapshot`, snap2, snap1);
  }
}

console.log(`\n${pass} pass, ${fail} fail`);
for (const f of fails) {
  console.log('FAIL', f.name);
  console.log('  got :', JSON.stringify(f.got)?.slice(0, 300));
  console.log('  want:', JSON.stringify(f.want)?.slice(0, 300));
}
process.exit(fail ? 1 : 0);
