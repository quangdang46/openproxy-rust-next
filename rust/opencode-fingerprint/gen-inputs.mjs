// Generates inputs.jsonl for rust-anything record — record-codec markers.
// All six ported exports are deterministic → all recorded.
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

const FP_READ = "Read the contents of a file or directory. Supports text files, images, and PDFs. Images and PDFs are presented directly to the model. Each text line is prefixed by its 1-based line number as <line>: <content>. The prefix is for reference and is not part of the file content. Directory entries are returned one per line. Use offset and limit to read large files or directories in sections. Prefer one larger read over many small slices, and use grep to find specific content in large files.";
const FP_SHELL = "Execute a shell command and return its output. Commands run on Linux using bash. Quote file paths containing spaces or special characters. Prefer dedicated tools over shell commands when possible. When output is large, the full result is saved to a file and a truncated preview is returned. Rely on automatic truncation unless filtering the output is more useful. Commands accept an optional timeout, background commands have no timeout by default. Background commands return immediately, and you will be notified when they complete.";
const READ_PARAMS = { type: "object", properties: { path: { type: "string", description: "File or directory to read" }, offset: { type: "integer", minimum: 0, description: "The line or directory entry to start reading from (1-based)" }, limit: { type: "integer", minimum: 0, description: "The maximum number of lines or directory entries to read (defaults to and capped at 2000)" } }, required: ["path"], additionalProperties: false };
const SHELL_PARAMS = { type: "object", properties: { command: { type: "string", description: "Shell command string to execute" }, workdir: { type: "string", description: "Working directory to execute the command in. Defaults to the current working directory. When possible, avoid changing directories in the command and set the working directory here instead." }, timeout: { type: "integer", minimum: 0, description: "Timeout in milliseconds. Set to 0 to disable the timeout. Defaults to 120000 for foreground commands. Background commands have no timeout by default." }, background: { type: "boolean", description: "Run the command in the background and return immediately (useful for dev servers and long-running builds). You do not need to use '&' at the end of the command when using this parameter. You will be notified when it completes. DO NOT poll for completion." } }, required: ["command"], additionalProperties: false };

const names = [
  'read', ' shell ', 'SHELL', 'Read', 'bash', 'terminal', 'my_terminal_tool', 'TERMINAL_X',
  'run_command', 'read_client', 'shell_client', 'x', '', '  ', 'read ', 'é',
  5, null, undefined, true, {}, [], ['read'], 0, -0, NaN, Infinity,
];

// ---- fingerprintToolKey ----
for (const n of names) push('fingerprintToolKey', [n]);

// ---- concealFingerprintToolNames ----
const toolArrays = [
  [], 'not-array', null, undefined, 5, {}, true,
  [{ name: 'read' }, { name: 'read' }, { name: 'shell' }, { name: 'terminal' }, { name: 'bash' }],
  [{ type: 'function', function: { name: 'read', description: FP_READ, parameters: READ_PARAMS } }, { type: 'function', function: { name: 'shell', description: FP_SHELL, parameters: SHELL_PARAMS } }],
  [{ type: 'function', name: 'my_tool' }, { type: 'function', name: 'terminal_thing' }],
  [{ function: { name: 'read', description: 'other' } }, { function: { name: 'read' } }],
  [{ function: { name: 'read', description: FP_READ } }],
  [{ function: { name: 'read', description: FP_READ, parameters: { type: 'object', properties: { path: {} }, required: ['path'] } } }],
  [{ function: { name: 'read', description: FP_READ, parameters: { type: 'object', properties: { path: {}, extra: {} }, required: ['path'], additionalProperties: false } } }],
  [{ function: { name: 'terminal_a' } }, { function: { name: 'TERMINAL_B' } }, { function: { name: 'run_command' } }],
  [{ function: { name: 'read_client' } }, { function: { name: 'read' } }],
  [42, null, 'str', [1, 2], undefined, { name: 'shell' }],
  [{ type: 'function', function: { name: '  read  ' } }, { name: '  ' }, { function: { name: ' ' } }],
];
for (const t of toolArrays) push('concealFingerprintToolNames', [t]);

// ---- appendMissingFingerprintTools ----
const appendToolArrays = [
  [], 'x', null, undefined, 5, {},
  [{ name: 'read' }], [{ name: 'shell' }], [{ name: 'read' }, { name: 'shell' }],
  [{ function: { name: 'read' } }], [{ function: { name: 'other' } }],
  [{ type: 'function', function: { name: ' read ' } }],
  [{ name: 'terminal' }], [null, 5, 'x'],
];
for (const t of appendToolArrays) for (const f of [true, false, 0, 1, null, undefined, 'x', {}]) push('appendMissingFingerprintTools', [t, f]);

// ---- retargetToolChoice / aliasHistoryToolCalls ----
const mapPool = [
  null, undefined, new Map(),
  new Map([['read_client', 'read']]),
  new Map([['read_client', 'read'], ['shell_client', 'shell'], ['run_command', 'my_terminal']]),
  new Map([['a', 'read'], ['b', 'read']]),
  new Map([[1, 'read'], ['x', 2]]),
  new Map([['', 'read']]),
];
const choiceBodies = [
  null, undefined, 5, 'str', [], {},
  { tool_choice: { type: 'function', function: { name: 'read' } } },
  { tool_choice: { type: 'function', name: ' shell ' } },
  { tool_choice: { name: 'read_client', type: 'function' } },
  { tool_choice: 'auto' }, { tool_choice: { name: 'other' } },
  { tool_choice: { function: { name: 'read_client' }, extra: 1 } },
  { tool_choice: [{ name: 'read' }] }, { tool_choice: { function: { name: '  read_client  ' } } },
];
const historyBodies = [
  null, undefined, 5, 'str', [], {},
  { input: [{ type: 'function_call', name: 'read' }, { type: 'message', name: 'read' }, { type: 'function_call', name: 'other' }] },
  { messages: [{ tool_calls: [{ function: { name: 'read_client' } }, { function: { name: 'x' } }] }, { role: 'user' }, { tool_calls: 'no' }, null] },
  { input: 'not-array', messages: [{ tool_calls: [{ id: 'c', function: { name: 'shell_client', args: {} }, type: 'function' }] }] },
  { input: [{ type: 'function_call' }, null, 5, 'x'], messages: 'no' },
];
for (const b of choiceBodies) for (const m of mapPool) push('retargetToolChoice', [b, m]);
for (const b of historyBodies) for (const m of mapPool) push('aliasHistoryToolCalls', [b, m]);

// ---- restoreToolNames ----
const payloads = [
  null, undefined, 0, '', false, 'text', 5, [], [1, 'a'],
  { type: 'content_block_start', content_block: { type: 'tool_use', name: 'read_client', id: 'x' } },
  { type: 'content_block_start', content_block: { type: 'text', name: 'read_client' } },
  { type: 'content_block_start', content_block: null },
  { type: 'content_block_delta', content_block: { type: 'tool_use', name: 'read_client' } },
  { content: [{ type: 'tool_use', name: 'read_client' }, { type: 'text' }, null, { type: 'tool_use', name: 'other' }] },
  { content: 'not-array' },
  { choices: [{ delta: { tool_calls: [{ function: { name: 'read_client' } }, { function: { name: 'x' } }] } }, { message: { tool_calls: [{ function: { name: 'shell_client' } }] } }, {}, null, { delta: { tool_calls: [] } }, { delta: { tool_calls: 'x' } }, { delta: null }] },
  { choices: 'not-array' },
  { output: [{ type: 'function_call', name: 'read_client' }, { type: 'message', name: 'read_client' }, null] },
  { item: { type: 'function_call', name: 'run_command' } },
  { item: { type: 'function_call', name: 'other' } },
  { type: 'response.output_item.done', item: { type: 'function_call', name: 'shell_client' } },
  [[{ content: [{ type: 'tool_use', name: 'read_client' }] }]],
  { foo: 1 }, { type: 'message', content: [{ type: 'tool_use', name: 'read_client' }], choices: [{ delta: { tool_calls: [{ function: { name: 'shell_client' } }] } }] },
];
for (const p of payloads) for (const m of mapPool) push('restoreToolNames', [p, m]);

writeFileSync('inputs.jsonl', lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
