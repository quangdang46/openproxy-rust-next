// Manual parity harness: original stream-format.js vs adapter.
// Requires .streamFormat.orig.js next to the adapter.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/deepseek-web/.streamFormat.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/deepseek-web/stream-format.js');

let pass = 0, fail = 0;
const fails = [];

function outcome(fn, ...args) {
  try {
    return { ok: true, value: fn(...args) };
  } catch (e) {
    // lone-surrogate error text differs (V8 raw vs U+FFFD)
    return { ok: false, error: (e?.message ?? String(e)).replace(/[\uD800-\uDFFF]/g, '�') };
  }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}
function check(name, got, want) {
  if (eq(got, want)) { pass++; return; }
  fail++;
  if (fails.length < 15) fails.push({ name, got, want });
}
function run1(name, arg) {
  for (const fn of ['isThinkingModel', 'isSearchModel', 'cleanDeepSeekToken']) {
    check(`${fn} ${name}`, outcome(adapter[fn], arg), outcome(orig[fn], arg));
  }
}
function run2(name, a, b) {
  for (const fn of ['formatStreamContent', 'appendSearchCitations']) {
    check(`${fn} ${name}`, outcome(adapter[fn], a, b), outcome(orig[fn], a, b));
  }
}

// ---------- model pools ----------
const models = [
  'deepseek-chat', 'deepseek-reasoner', 'deepseek-r1', 'R1-FAST', 'ThinkModel',
  'my-think-x', 'reasoning-pro', 'REASON', 'search', 'web-search', 'SEARCH-silent',
  'search-silent', 'Search-Silent', 'fold', 'unfold', 'folder', 'searchfold',
  '', 'x', 'r', 'r10', '1r', 'thi', 'rea', 'sea', 'folded', 'FOLD',
  'THINK', 'Reason', 'SEARCH', 'silent-search', 'research', 'folding',
  undefined, null, true, false, 0, 1.5, {}, [], [1], { toLowerCase: undefined },
  'think\u00e9', 'r\u00e91', 'SEARCH\u00a0', ' search ', 'SEARCHING', 'web_search',
];
for (const [i, m] of models.entries()) {
  run1(`model[${i}]`, m);
  run2(`fmt model[${i}]`, 'text [citation:1] x', m);
  run2(`cit model[${i}]`, [{ cite_index: 1, title: 't', url: 'u' }], m);
}

// ---------- text pools for cleanDeepSeekToken / formatStreamContent ----------
const texts = [
  '', 'hello', 'FINISHED', 'FINISHEDFINISHED', 'xFINISHEDy', 'finished', 'Finished',
  'SEARCH results', 'searching now', 'WEB_SEARCH x', 'web_search y', 'SEARCHING z',
  'SEARCHING', 'search', 'SEARCH', ' SeArCh foo', 'WEB_SEARCHING', 'prefix SEARCH mid',
  'FINISHED SEARCH done', 'SEARCH FINISHED', 'FINISHEDWEB_SEARCH x',
  'a [citation:1] b', '[citation:12]', '[citation:0]', '[citation:999]',
  'x[citation:3]y[citation:4]z', '[citation:]', '[citation:abc]', '[citation:1',
  '[CITATION:1]', '[citation:١٢]', 'pre [citation:007] post',
  'FINISHED [citation:5] tail', 'SEARCH [citation:2] answer',
  'line1\nFINISHED\nline2', '\tSEARCH\there', '  WEB_SEARCH  spaced  ',
  undefined, null, true, 5, {}, [], 'x'.repeat(100),
];
for (const [i, t] of texts.entries()) {
  run1(`text[${i}]`, t);
  for (const m of ['search', 'search-silent', 'deepseek-chat', 'SEARCH-SILENT', 'foldx']) {
    run2(`fmt(${i},${m})`, t, m);
  }
}

// ---------- searchResults pools ----------
const sr = [
  [],
  [{ cite_index: 1, title: 'T', url: 'U' }],
  [{ cite_index: 2, title: 'B', url: 'b' }, { cite_index: 1, title: 'A', url: 'a' }],
  [{ cite_index: 0, title: 'z', url: 'z' }],
  [{ cite_index: '3', title: 's', url: 's' }],
  [{ cite_index: 1.5, title: 'f', url: 'f' }],
  [{ cite_index: -1, title: 'n', url: 'n' }],
  [{ cite_index: null, title: 'n', url: 'n' }],
  [{ cite_index: undefined, title: 'u', url: 'u' }],
  [{ cite_index: '', title: 'e', url: 'e' }],
  [{ cite_index: false, title: 'f', url: 'f' }],
  [{ cite_index: NaN, title: 'nan', url: 'nan' }],
  [{ cite_index: 1 }],
  [{ title: 'no-ci', url: 'u' }],
  [{ cite_index: 2, title: null, url: undefined }],
  [{ cite_index: 1, title: { a: 1 }, url: [1, 2] }],
  [{ cite_index: 1, title: 'x'.repeat(3), url: 'u' }, null],
  [null],
  [undefined],
  [5], ['str'], [true],
  [{ cite_index: 1, title: 't', url: 'u' }, { cite_index: 1, title: 't2', url: 'u2' }],
  [{ cite_index: 10 }, { cite_index: 2 }, { cite_index: 1 }],
  new Uint8Array([1, 2, 3]),
  Buffer.from([65, 66]),
  'abc',
  {}, { length: 0 }, { length: 2 },
  undefined, null, 5,
];
for (const [i, s] of sr.entries()) {
  for (const m of ['m', 'search', 'search-silent', 'SEARCH-SILENT', undefined, null, 5]) {
    run2(`cit(${i})`, s, m);
  }
}

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
