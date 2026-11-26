// Generates inputs.jsonl for rust-anything record — record-codec markers.
// All four ported exports are deterministic → all recorded.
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

const LONE = 'x\uD800y';
const ASTRAL = 'a\u{1F600}b';

// ---- extractClaudeSessionIdFromUserId ----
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
  '{"a":{"b":[1,{"session_id":"nested"}]}}', '{"session_id":"\\uD83D\\uDE00"}',
  0, 1, -1, 1.5, NaN, Infinity, true, false, [], [1], {}, {a:1}, new Map(), new Set([1]),
  new Uint8Array([1]), 8n, LONE, ASTRAL, 'x\uD800', '\uD800', 'claude:' + LONE,
];
for (const a of extractArgs) push('extractClaudeSessionIdFromUserId', [a]);

// ---- cloakClaudeTools ----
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
for (const b of bodies) push('cloakClaudeTools', [b]);

// ---- decloak bodies / map args ----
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
  undefined, null, new Map(), new Map([['a_ide', 'a']]), new Map([['zzz_ide', 'z']]),
  new Map([[5, 'x']]), new Set(['a_ide']), new Set(['zzz']), new Set(), {}, [], 'x', 5, true,
  new Map([[LONE + '_ide', 'orig']]),
];
for (const b of decloakBodies) for (const m of mapArgs) push('decloakToolNames', [b, m]);

// ---- decloakStreamChunk ----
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
for (const c of chunkArgs) for (const m of mapArgs) push('decloakStreamChunk', [c, m]);
push('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', 42]])]);
push('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', '']])]);
push('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', null]])]);
push('decloakStreamChunk', [{ type: 'content_block_start', content_block: { type: 'tool_use', name: 'k' } }, new Map([['k', 0]])]);

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
