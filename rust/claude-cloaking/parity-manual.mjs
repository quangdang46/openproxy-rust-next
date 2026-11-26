// Manual parity harness: original claudeCloaking.js vs rust/claude-cloaking.
// Run from rust/claude-cloaking/: node parity-manual.mjs
// Requires .claudeCloaking.orig.js next to the adapter — regenerate with:
//   git show HEAD:js/9router/open-sse/utils/claudeCloaking.js > js/9router/open-sse/utils/.claudeCloaking.orig.js
// (pre-adapter revision)
import { inspect } from 'node:util';

const orig = await import('../../js/9router/open-sse/utils/.claudeCloaking.orig.js');
const rust = await import('../../js/9router/open-sse/utils/claudeCloaking.js');

// ---- deep equality (JSON.stringify can't tell {a:undefined} from {}) ---------
function deepEq(a, b) {
  if (Object.is(a, b)) return true;
  if (typeof a === 'number' && typeof b === 'number' && Number.isNaN(a) && Number.isNaN(b)) return true;
  if (a instanceof Map || b instanceof Map) {
    if (!(a instanceof Map && b instanceof Map) || a.size !== b.size) return false;
    const ea = [...a.entries()], eb = [...b.entries()];
    return ea.every(([k, v], i) => deepEq(k, eb[i][0]) && deepEq(v, eb[i][1]));
  }
  if (a instanceof Set || b instanceof Set) {
    if (!(a instanceof Set && b instanceof Set) || a.size !== b.size) return false;
    return [...a].every(x => [...b].some(y => deepEq(x, y)));
  }
  if (Array.isArray(a) || Array.isArray(b)) {
    return Array.isArray(a) && Array.isArray(b) && a.length === b.length && a.every((x, i) => deepEq(x, b[i]));
  }
  const aView = ArrayBuffer.isView(a), bView = ArrayBuffer.isView(b);
  if (aView || bView) {
    if (!(aView && bView) || a.constructor !== b.constructor || a.length !== b.length) return false;
    return [...a].every((x, i) => x === b[i]);
  }
  if (a instanceof Date || b instanceof Date) {
    return a instanceof Date && b instanceof Date && a.getTime() === b.getTime();
  }
  if (a && b && typeof a === 'object' && typeof b === 'object') {
    const ka = Object.keys(a), kb = Object.keys(b);
    return ka.length === kb.length && ka.every(k => Object.prototype.hasOwnProperty.call(b, k) && deepEq(a[k], b[k]));
  }
  return false;
}

let pass = 0, fail = 0;
const fails = [];
function outcome(fn, ...args) {
  try { return { v: fn(...args) }; } catch (e) { return { e }; }
}
function show(x) {
  if (x.e) {
    const msg = x.e.message.replace(/[\uD800-\uDFFF]/g, '�');
    return `THROW:${x.e.constructor.name}:${msg}`;
  }
  try { return inspect(x.v, { depth: 8 }); } catch { return String(x.v); }
}
function check(name, args) {
  const a = outcome((...x) => orig[name](...x), ...args);
  const b = outcome((...x) => rust[name](...x), ...args);
  const same = (a.e || b.e) ? (a.e && b.e && a.e.constructor === b.e.constructor && a.e.message.replace(/[\uD800-\uDFFF]/g, '�') === b.e.message.replace(/[\uD800-\uDFFF]/g, '�'))
    : deepEq(a.v, b.v);
  if (same) { pass++; return; }
  fail++;
  if (fails.length < 60) fails.push({ name, args: inspect(args, { depth: 5 }).slice(0, 250), sa: show(a).slice(0, 400), sb: show(b).slice(0, 400) });
}

const LONE = 'x\uD800y';
const ASTRAL = 'a\u{1F600}b';

// ============================ extractClaudeSessionIdFromUserId =================
const extractArgs = [
  undefined, null, '', 'x', 'claude:', 'CLAUDE:', 'Claude:abc', 'claude:  spaced  ',
  '  plain  ', ' claude:pre ', '\u00A0claude:nbsp\u00A0', 'claude:\u2003deep\u2003',
  '{', '{}', '{bad', '{"session_id":"s1"}', '{"session_id":"claude:s2"}',
  '{"session_id":"  claude:  s3  "}', '{"session_id":""}', '{"session_id":"   "}',
  '{"session_id":"claude:"}', '{"session_id":123}', '{"session_id":null}',
  '{"session_id":true}', '{"session_id":[1]}', '{"session_id":{"a":1}}',
  '{"other":"x"}', '{"session_id":"a","session_id":"b"}', '[1,2]', '"str"', '5', 'null', 'true',
  '{"session_id":"' + LONE + '"}', '{"session_id":"héllo ✓"}', '{"session_id":"a\\u0041"}',
  '{"session_id":"a"} trailing', ' {"session_id":"lead"}', '\t{"session_id":"tab"}\n',
  '{"session_id":"x",}', '{"session_id":01}', '{"session_id":"\\ud800"}',
  0, 1, -1, 1.5, NaN, Infinity, true, false, [], [1], {}, {a:1}, new Map(), new Set([1]),
  new Uint8Array([1]), 8n, LONE, ASTRAL, 'x\uD800', '\uD800',
];
for (const a of extractArgs) check('extractClaudeSessionIdFromUserId', [a]);
check('extractClaudeSessionIdFromUserId', []);
check('extractClaudeSessionIdFromUserId', ['a', 'extra']);

// ============================ cloakClaudeTools ==================================
const tool = (o) => o;
const bodies = [
  undefined, null, 0, 1, 5, -1, 1.5, NaN, Infinity, true, false, '', 'str', 'ab', LONE,
  [], [1], {}, { tools: undefined }, { tools: null }, { tools: 0 }, { tools: '' },
  { tools: false }, { tools: [] }, { tools: [1, 2] }, { tools: {} }, { tools: { length: 0 } },
  { tools: { length: '0' } }, { tools: { length: 1 } }, { tools: { length: -1 } },
  { tools: 'ab' }, { tools: LONE }, { tools: new Map() }, { tools: new Set() },
  { tools: new Uint8Array(0) }, { tools: new Uint8Array([65, 66]) }, { tools: Buffer.from([1, 2]) },
  { tools: [{ name: 'a' }] }, { tools: [{ name: 'a' }, { name: 'b' }] },
  { tools: [{ name: 'Task' }] }, { tools: [{ name: 'Task_ide' }] }, { tools: [{ name: 'a_ide' }] },
  { tools: [{ name: 1 }] }, { tools: [{ name: '1' }] }, { tools: [{ name: 1 }, { name: '1' }] },
  { tools: [{ name: null }] }, { tools: [{}] }, { tools: [{ name: undefined }] },
  { tools: [{ name: true }] }, { tools: [{ name: false }] }, { tools: [{ name: [] }] },
  { tools: [{ name: {} }] }, { tools: [{ name: 8n }] }, { tools: [{ name: LONE }] },
  { tools: [{ name: 'a', type: 'server_tool' }] }, { tools: [{ name: 'a', type: '' }] },
  { tools: [{ name: 'a', type: 0 }] }, { tools: [{ name: 'a', type: false }] },
  { tools: [{ name: 'a', type: null }] }, { tools: [{ name: 'a', type: 1 }] },
  { tools: [null] }, { tools: [undefined] }, { tools: [5] }, { tools: ['ab'] },
  { tools: [[1, 2]] }, { tools: [new Map([['k', 'v']])] }, { tools: [new Date(0)] },
  { tools: [{ name: 'a', extra: 1, z: 2 }] },
  { tools: [{ name: 'a' }], messages: undefined }, { tools: [{ name: 'a' }], messages: null },
  { tools: [{ name: 'a' }], messages: [] }, { tools: [{ name: 'a' }], messages: 'xy' },
  { tools: [{ name: 'a' }], messages: 5 }, { tools: [{ name: 'a' }], messages: {} },
  { tools: [{ name: 'a' }], messages: new Map() }, { tools: [{ name: 'a' }], messages: new Set([1]) },
  { tools: [{ name: 'a' }], messages: new Uint8Array([1, 2]) }, { tools: [{ name: 'a' }], messages: Buffer.from([3]) },
  { tools: [{ name: 'a' }], messages: [null] }, { tools: [{ name: 'a' }], messages: [undefined] },
  { tools: [{ name: 'a' }], messages: [5] }, { tools: [{ name: 'a' }], messages: ['str'] },
  { tools: [{ name: 'a' }], messages: [[1]] }, { tools: [{ name: 'a' }], messages: [{}] },
  { tools: [{ name: 'a' }], messages: [{ content: 'str' }] },
  { tools: [{ name: 'a' }], messages: [{ content: null }] },
  { tools: [{ name: 'a' }], messages: [{ content: 5 }] },
  { tools: [{ name: 'a' }], messages: [{ content: [] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [null] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [undefined] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [5] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{}] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_use', name: 'a' }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_use' }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_use', name: 5 }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_use', name: null }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_result', content: [{ type: 'tool_reference', tool_name: 'a' }] }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_result', content: [{ type: 'tool_reference', tool_name: 'b' }] }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_result', content: [{ type: 'tool_reference' }] }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_result', content: [{ type: 'tool_reference', tool_name: 5 }] }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_result', content: [null, { type: 'tool_reference', tool_name: 'a' }] }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_result', content: 'notarray' }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_result' }] }] },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'text', text: 'hi' }] }] },
  { tools: [{ name: 'a' }], messages: [{ role: 'user', content: [{ type: 'tool_use', name: 'a' }], extra: 1 }] },
  { tools: [{}], messages: [{ content: [{ type: 'tool_result', content: [{ type: 'tool_reference' }] }] }] },
  { tools: [{ name: 'a' }], tool_choice: { type: 'tool', name: 'a' } },
  { tools: [{ name: 'a' }], tool_choice: { type: 'tool', name: 'b' } },
  { tools: [{ name: 'a' }], tool_choice: { type: 'auto' } },
  { tools: [{ name: 'a' }], tool_choice: { type: 'tool' } },
  { tools: [{ name: 'a' }], tool_choice: 'x' },
  { tools: [{ name: 'a' }], tool_choice: null },
  { tools: [{ name: 'a' }], tool_choice: 5 },
  { tools: [{ name: 'a', type: 't' }], tool_choice: { type: 'tool', name: 'a' } },
  { tools: [{ name: 'a' }], system: 'sys', metadata: { user_id: 'u' } },
  { tools: [{ name: 'a' }], messages: [{ content: [{ type: 'tool_use', name: LONE }] }] },
];
for (const b of bodies) check('cloakClaudeTools', [b]);
check('cloakClaudeTools', []);
check('cloakClaudeTools', [{ tools: [{ name: 'a' }] }, 'extra']);

// a real cloak → decloak round-trip map for decloak tests
const realMap = orig.cloakClaudeTools({ tools: [{ name: 'a' }, { name: 'b_ide' }, { name: 'Task' }] }).toolNameMap;

// ============================ decloakToolNames =================================
const decloakBodies = [
  undefined, null, 0, 5, 'str', true, [], {}, { content: 'x' }, { content: null },
  { content: [] }, { content: [null] }, { content: [undefined] }, { content: [5] },
  { content: [{}] }, { content: [{ type: 'text' }] }, { content: [{ type: 'tool_use' }] },
  { content: [{ type: 'tool_use', name: 'a_ide' }] },
  { content: [{ type: 'tool_use', name: 'a_ide' }, { type: 'text' }, { type: 'tool_use', name: 'zzz_ide' }] },
  { content: [{ type: 'tool_use', name: 'Task' }] },
  { content: [{ type: 'tool_use', name: 'Bash_ide' }] },
  { content: [{ type: 'tool_use', name: '_ide' }] },
  { content: [{ type: 'tool_use', name: 'a_ide_ide' }] },
  { content: [{ type: 'tool_use', name: 5 }] },
  { content: [{ type: 'tool_use', name: null }] },
  { content: [{ type: 'tool_use', name: undefined }] },
  { content: [{ type: 'tool_use', name: LONE + '_ide' }] },
  { content: [{ type: 'tool_use', name: 'a_ide', extra: 1 }] },
];
const mapArgs = [
  undefined, null, realMap, new Map(), new Map([['a_ide', 'a']]), new Map([['zzz_ide', 'z']]),
  new Map([[5, 'x']]), new Set(['a_ide']), new Set(['zzz']), new Set(), {}, [], 'x', 5, true,
  new Map([[LONE + '_ide', 'orig']]),
];
for (const b of decloakBodies) {
  for (const m of mapArgs) check('decloakToolNames', [b, m]);
}
check('decloakToolNames', []);
check('decloakToolNames', [{ content: [] }]);

// ============================ decloakStreamChunk ===============================
const chunkArgs = [
  undefined, null, 0, 5, '', 'str', true, [], {},
  { type: 'content_block_start' },
  { type: 'content_block_start', content_block: null },
  { type: 'content_block_start', content_block: {} },
  { type: 'content_block_start', content_block: { type: 'text' } },
  { type: 'content_block_start', content_block: { type: 'tool_use' } },
  { type: 'content_block_start', content_block: { type: 'tool_use', name: 'a_ide' } },
  { type: 'content_block_start', content_block: { type: 'tool_use', name: 'zzz_ide' } },
  { type: 'content_block_start', content_block: { type: 'tool_use', name: 'Task' } },
  { type: 'content_block_start', content_block: { type: 'tool_use', name: '_ide' } },
  { type: 'content_block_start', content_block: { type: 'tool_use', name: 5 } },
  { type: 'content_block_start', content_block: { type: 'tool_use', name: LONE + '_ide' } },
  { type: 'content_block_delta' },
  { type: 'content_block_start', content_block: { type: 'tool_use', name: 'a_ide' }, index: 0 },
  { type: 'message_start' },
  { type: 5 }, { type: null },
];
for (const c of chunkArgs) {
  for (const m of mapArgs) check('decloakStreamChunk', [c, m]);
}
check('decloakStreamChunk', []);
// mapped value kept raw (non-string) — Map value 42
check('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', 42]])]);
check('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', '']])]);
check('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', null]])]);
check('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', 0]])]);

console.log(`\n${pass} pass, ${fail} fail`);
for (const f of fails) {
  console.log('\nFAIL', f.name, f.args);
  console.log('  orig:', f.sa);
  console.log('  rust:', f.sb);
}
process.exit(fail ? 1 : 0);
