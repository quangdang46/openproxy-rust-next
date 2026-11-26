// Generates inputs.jsonl for rust-anything record — record-codec markers.
// All five exports are deterministic pure functions.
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

const fns1 = ['isThinkingModel', 'isSearchModel', 'cleanDeepSeekToken'];
const fns2 = ['formatStreamContent', 'appendSearchCitations'];

const modelPool = [
  'deepseek-chat', 'deepseek-reasoner', 'deepseek-r1', 'R1-FAST', 'ThinkModel',
  'my-think-x', 'reasoning-pro', 'REASON', 'search', 'web-search', 'SEARCH-silent',
  'search-silent', 'Search-Silent', 'fold', 'unfold', 'folder', 'searchfold',
  '', 'x', 'r', 'r10', '1r', 'thi', 'rea', 'sea', 'folded', 'FOLD',
  'THINK', 'Reason', 'SEARCH', 'silent-search', 'research', 'folding',
  undefined, null, true, false, 0, 1.5, {}, [], [1], { toLowerCase: undefined },
  'thinké', 'ré1', 'SEARCH ', ' search ', 'SEARCHING', 'web_search',
  'SEARCHINGING', 'websearch', 'researchfold',
];
for (const m of modelPool) for (const fn of fns1) push(fn, [m]);

const textPool = [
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
  'FINISHEDSEARCH', 'FINISHED SEARCHING x', 'SEARCHSEARCH y',
];
for (const t of textPool) for (const fn of fns1) push(fn, [t]);

const models2 = ['search', 'search-silent', 'SEARCH-SILENT', 'deepseek-chat', 'foldx', 'm', undefined, null, 5, ''];
for (const t of textPool) {
  for (const m of models2) push('formatStreamContent', [t, m]);
}

const srPool = [
  [],
  [{ cite_index: 1, title: 'T', url: 'U' }],
  [{ cite_index: 2, title: 'B', url: 'b' }, { cite_index: 1, title: 'A', url: 'a' }],
  [{ cite_index: 0, title: 'z', url: 'z' }],
  [{ cite_index: '3', title: 's', url: 's' }],
  [{ cite_index: 1.5, title: 'f', url: 'f' }],
  [{ cite_index: -1, title: 'n', url: 'n' }],
  [{ cite_index: null, title: 'n', url: 'n' }],
  [{ cite_index: false, title: 'f', url: 'f' }],
  [{ cite_index: NaN, title: 'nan', url: 'nan' }],
  [{ cite_index: 1 }],
  [{ title: 'no-ci', url: 'u' }],
  [{ cite_index: 2, title: null, url: undefined }],
  [{ cite_index: 1, title: { a: 1 }, url: [1, 2] }],
  [{ cite_index: 1, title: 'x', url: 'u' }, null],
  [null], [undefined], [5], ['str'], [true],
  [{ cite_index: 1, title: 't', url: 'u' }, { cite_index: 1, title: 't2', url: 'u2' }],
  [{ cite_index: 10 }, { cite_index: 2 }, { cite_index: 1 }],
  [{ cite_index: 3, title: Buffer.from('B'), url: new Uint8Array([1, 2]) }],
  new Uint8Array([1, 2, 3]),
  Buffer.from([65, 66]),
  'abc', {}, { length: 0 }, { length: 2 },
  undefined, null, 5,
];
for (const s of srPool) {
  for (const m of models2) push('appendSearchCitations', [s, m]);
}

// Deterministic random cases
let seed = 4242;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];
const frags = ['FINISHED', 'SEARCH', 'search', 'WEB_SEARCH', 'SEARCHING', 'think',
  'r1', 'reason', 'fold', '[citation:', ']', ' ', 'a', '1', 'é', 'ſ',
  'search-silent', 'silent', '12', '007'];
function rs() {
  const n = ri(8);
  let s = '';
  for (let i = 0; i < n; i++) s += rand() < 0.7 ? pick(frags) : String.fromCharCode(32 + ri(95));
  return s;
}
for (let i = 0; i < 300; i++) {
  const kind = rand();
  if (kind < 0.3) {
    push(pick(fns1), [rs()]);
  } else if (kind < 0.6) {
    push('formatStreamContent', [rs(), pick(modelPool)]);
  } else {
    const arr = Array.from({ length: ri(4) }, () => ({
      cite_index: rand() < 0.7 ? ri(20) - 5 : rs().slice(0, 6),
      title: rs().slice(0, 8),
      url: rs().slice(0, 8),
    }));
    push('appendSearchCitations', [arr, pick(models2)]);
  }
}

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
