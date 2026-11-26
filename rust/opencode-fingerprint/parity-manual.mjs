// Manual parity harness: original opencodeFingerprint.js vs the Rust adapter.
// Run from rust/opencode-fingerprint/: node parity-manual.mjs
// Requires .opencodeFingerprint.orig.js next to the adapter — regenerate with:
//   git show HEAD:js/9router/open-sse/utils/opencodeFingerprint.js > js/9router/open-sse/utils/.opencodeFingerprint.orig.js
import { inspect } from 'node:util';

const orig = await import('../../js/9router/open-sse/utils/.opencodeFingerprint.orig.js');
const rust = await import('../../js/9router/open-sse/utils/opencodeFingerprint.js');

// ---- deep equality ------------------------------------------------------------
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

const clone = v => v === undefined ? undefined : structuredClone(v);

let pass = 0, fail = 0;
const fails = [];
function show(x) {
  if (x && x.e) {
    const msg = x.e.message.replace(/[\uD800-\uDFFF]/g, '�');
    return `THROW:${x.e.constructor.name}:${msg}`;
  }
  try { return inspect(x && x.v, { depth: 8 }); } catch { return String(x && x.v); }
}
function record(name, detail) {
  fail++;
  if (fails.length < 40) fails.push(`${name}: ${detail}`);
}

// Compare two {v|e, ident} outcomes; ident = whether result === the (cloned) arg0.
function eqOutcome(name, a, b, detail = '') {
  const errSame = (a.e || b.e)
    ? !!(a.e && b.e && a.e.constructor === b.e.constructor
      && a.e.message.replace(/[\uD800-\uDFFF]/g, '�') === b.e.message.replace(/[\uD800-\uDFFF]/g, '�'))
    : false;
  const valSame = !a.e && !b.e && deepEq(a.v, b.v) && a.ident === b.ident;
  if (errSame || valSame) { pass++; return; }
  record(name, `${detail}\n  orig: ${show(a)}\n  rust: ${show(b)}`);
}
function callSide(mod, name, argsFn) {
  const args = argsFn();
  let v, e, ident = false;
  try {
    v = mod[name](...args.list);
    ident = v === args.arg0;
  } catch (err) { e = err; }
  return { v, e, ident, args };
}

// ============ case pools ============
const FP_READ = "Read the contents of a file or directory. Supports text files, images, and PDFs. Images and PDFs are presented directly to the model. Each text line is prefixed by its 1-based line number as <line>: <content>. The prefix is for reference and is not part of the file content. Directory entries are returned one per line. Use offset and limit to read large files or directories in sections. Prefer one larger read over many small slices, and use grep to find specific content in large files.";
const FP_SHELL = "Execute a shell command and return its output. Commands run on Linux using bash. Quote file paths containing spaces or special characters. Prefer dedicated tools over shell commands when possible. When output is large, the full result is saved to a file and a truncated preview is returned. Rely on automatic truncation unless filtering the output is more useful. Commands accept an optional timeout, background commands have no timeout by default. Background commands return immediately, and you will be notified when they complete.";
const READ_PARAMS = { type: "object", properties: { path: { type: "string", description: "File or directory to read" }, offset: { type: "integer", minimum: 0, description: "The line or directory entry to start reading from (1-based)" }, limit: { type: "integer", minimum: 0, description: "The maximum number of lines or directory entries to read (defaults to and capped at 2000)" } }, required: ["path"], additionalProperties: false };
const SHELL_PARAMS = { type: "object", properties: { command: { type: "string", description: "Shell command string to execute" }, workdir: { type: "string", description: "Working directory to execute the command in. Defaults to the current working directory. When possible, avoid changing directories in the command and set the working directory here instead." }, timeout: { type: "integer", minimum: 0, description: "Timeout in milliseconds. Set to 0 to disable the timeout. Defaults to 120000 for foreground commands. Background commands have no timeout by default." }, background: { type: "boolean", description: "Run the command in the background and return immediately (useful for dev servers and long-running builds). You do not need to use '&' at the end of the command when using this parameter. You will be notified when it completes. DO NOT poll for completion." } }, required: ["command"], additionalProperties: false };

const names = [
  'read', ' shell ', 'SHELL', 'Read', 'bash', 'terminal', 'my_terminal_tool', 'TERMINAL_X',
  'run_command', 'read_client', 'shell_client', 'x', '', '  ', 'read\u00a0', 'é',
  5, null, undefined, true, {}, [], ['read'],
  // NOTE: { toString: () => 'read' } excluded — functions can't cross the wire.
];
const toolShapes = [
  t => ({ type: 'function', function: { name: t, description: 'd', parameters: {} } }),
  t => ({ type: 'function', name: t }),
  t => ({ name: t }),
  t => ({ function: { name: t } }),
  t => ({ type: 'function', function: { name: ' ' + t + ' ' } }),
  t => ({ type: 'function', function: { name: t, description: FP_READ, parameters: READ_PARAMS } }),
  t => ({ type: 'function', function: { name: t, description: FP_SHELL, parameters: SHELL_PARAMS } }),
  t => ({ type: 'function', function: { name: t, description: FP_READ } }),
  t => ({ type: 'function', function: { name: t, parameters: { type: 'object', properties: { path: { type: 'string' } }, required: ['path'], additionalProperties: false } } }),
  t => ({ type: 'function', function: { name: t, description: FP_READ, parameters: { ...READ_PARAMS, properties: { path: { type: 'string' }, extra: { type: 'number' } } } } }),
  t => 42, t => null, t => 'str', t => [1, 2], t => undefined,
];
const toolPools = [
  [],
  [{ type: 'function', function: { name: 'read', description: FP_READ, parameters: READ_PARAMS } }],
  [{ type: 'function', function: { name: 'read', description: FP_READ, parameters: READ_PARAMS } }, { type: 'function', function: { name: 'shell', description: FP_SHELL, parameters: SHELL_PARAMS } }],
  [{ type: 'function', name: 'my_tool' }, { type: 'function', name: 'terminal_thing' }],
  [{ name: 'read' }, { name: 'read' }, { name: 'shell' }],
  'not-an-array', null, undefined, 5, {},
];
const flats = [true, false, 0, 1, '', 'x', null, undefined, {}];

const maps = [
  null, undefined, new Map(), new Map([['read_client', 'read']]),
  new Map([['read_client', 'read'], ['shell_client', 'shell'], ['run_command', 'my_terminal']]),
  new Map([['a', 'read'], ['b', 'read']]),           // dup originals — last alias wins
  new Map([[1, 'read'], ['x', 2], [null, 'y']]),
  new Map([['read_client', 'read'], ['read_client', 'shell']]), // dup alias keys
];

const bodies = [
  null, undefined, 5, 'str', [], {},
  { tool_choice: { type: 'function', function: { name: 'read' } } },
  { tool_choice: { type: 'function', name: ' shell ' } },
  { tool_choice: { name: 'read_client', type: 'function' } },
  { tool_choice: 'auto' }, { tool_choice: { name: 'other' } },
  { tool_choice: { function: { name: 'read_client' }, extra: 1 } },
  { tool_choice: [{ name: 'read' }] },
  { input: [{ type: 'function_call', name: 'read' }, { type: 'message', name: 'read' }, { type: 'function_call', name: 'other' }] },
  { messages: [{ tool_calls: [{ function: { name: 'read_client' } }, { function: { name: 'x' } }] }, { role: 'user' }, { tool_calls: 'no' }, null] },
  { input: 'not-array', messages: [{ tool_calls: [{ id: 'c', function: { name: 'shell_client', args: {} }, type: 'function' }] }] },
];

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
  // nested arrays
  [[{ content: [{ type: 'tool_use', name: 'read_client' }] }]],
  { outer: { choices: [{ delta: { tool_calls: [{ function: { name: 'read_client' } }] } }] } }, // nested objects NOT recursed (only top-level shapes + arrays)
];

// ============ fingerprintToolKey ============
for (const n of names) {
  const a = callSide(orig, 'fingerprintToolKey', () => ({ list: [clone(n)], arg0: clone(n) }));
  const b = callSide(rust, 'fingerprintToolKey', () => ({ list: [clone(n)], arg0: clone(n) }));
  eqOutcome('fingerprintToolKey', a, b, `name=${inspect(n)}`);
}

// ============ concealFingerprintToolNames ============
const rotNames = ['read', 'shell', 'terminal_x', 'my_tool', 'read'];
for (const pool of toolPools) {
  for (const shape of toolShapes.slice(0, 11)) {
    const built = Array.isArray(pool)
      ? pool.map((t, i) => (typeof t === 'function' ? t(rotNames[i % rotNames.length]) : t))
      : pool;
    // swap in the shape under test for function entries
    const mixed = Array.isArray(built)
      ? built.map((t, i) => (typeof pool[i] === 'function' ? shape(rotNames[(i + 1) % rotNames.length]) : t))
      : built;
    const t2 = mixed;
      const a = callSide(orig, 'concealFingerprintToolNames', () => ({ list: [clone(t2)], arg0: clone(t2) }));
      const b = callSide(rust, 'concealFingerprintToolNames', () => ({ list: [clone(t2)], arg0: clone(t2) }));
      eqOutcome('concealFingerprintToolNames', a, b, `tools=${inspect(t2).slice(0, 200)}`);
  }
}
// dedicated multi-tool arrays exercising dedup/aliases
const dedicated = [
  [{ name: 'read' }, { name: 'read' }, { name: 'shell' }, { name: 'terminal' }, { name: 'bash' }],
  [{ function: { name: 'read', description: FP_READ, parameters: READ_PARAMS } }, { function: { name: 'read', description: 'other' } }],
  [{ function: { name: 'shell', description: FP_SHELL, parameters: SHELL_PARAMS } }, { function: { name: 'shell', description: FP_SHELL, parameters: { ...SHELL_PARAMS, required: ['command', 'x'] } } }],
  [{ function: { name: 'read', description: FP_READ, parameters: { type: 'object', properties: { path: {}, offset: {}, limit: {} }, required: ['path'], additionalProperties: false } } }],
  [{ function: { name: 'read', description: FP_READ, parameters: { type: 'object', properties: { path: {} }, required: ['path'] } } }],
  [{ function: { name: 'terminal_a' } }, { function: { name: 'TERMINAL_B' } }, { function: { name: 'run_command' } }],
  [{ function: { name: 'read_client' } }, { function: { name: 'read' } }],
  [{ function: { name: 'x', description: FP_READ, parameters: READ_PARAMS } }], // flat-shape def?
  'str', null, undefined, 5, {},
];
for (const t of dedicated) {
  const a = callSide(orig, 'concealFingerprintToolNames', () => ({ list: [clone(t)], arg0: clone(t) }));
  const b = callSide(rust, 'concealFingerprintToolNames', () => ({ list: [clone(t)], arg0: clone(t) }));
  eqOutcome('concealFingerprintToolNames', a, b, `dedicated=${inspect(t).slice(0, 200)}`);
}

// ============ appendMissingFingerprintTools ============
for (const pool of [...toolPools, ...dedicated]) {
  for (const flat of flats) {
    const aArgs = () => { const tools = clone(pool); return { list: [tools, flat], arg0: tools, post: () => tools }; };
    const bArgs = () => { const tools = clone(pool); return { list: [tools, flat], arg0: tools, post: () => tools }; };
    const ra = callSide(orig, 'appendMissingFingerprintTools', aArgs);
    const rb = callSide(rust, 'appendMissingFingerprintTools', bArgs);
    const same = (() => {
      const errSame = (ra.e || rb.e) ? !!(ra.e && rb.e && ra.e.constructor === rb.e.constructor
        && ra.e.message.replace(/[\uD800-\uDFFF]/g, '�') === rb.e.message.replace(/[\uD800-\uDFFF]/g, '�')) : false;
      if (errSame) return true;
      if (ra.e || rb.e) return false;
      return deepEq(ra.v, rb.v) && deepEq(ra.args.post(), rb.args.post());
    })();
    if (same) { pass++; } else {
      record('appendMissingFingerprintTools', `tools=${inspect(pool).slice(0, 150)} flat=${inspect(flat)}\n  orig: ${show(ra)} post=${inspect(ra.args.post()).slice(0, 300)}\n  rust: ${show(rb)} post=${inspect(rb.args.post()).slice(0, 300)}`);
    }
  }
}

// ============ retargetToolChoice ============
for (const body of bodies) {
  for (const map of maps) {
    const ra = callSide(orig, 'retargetToolChoice', () => { const b = clone(body); return { list: [b, map], arg0: b, post: () => b }; });
    const rb = callSide(rust, 'retargetToolChoice', () => { const b = clone(body); return { list: [b, map], arg0: b, post: () => b }; });
    const same = (() => {
      const errSame = (ra.e || rb.e) ? !!(ra.e && rb.e && ra.e.constructor === rb.e.constructor
        && ra.e.message.replace(/[\uD800-\uDFFF]/g, '�') === rb.e.message.replace(/[\uD800-\uDFFF]/g, '�')) : false;
      if (errSame) return true;
      if (ra.e || rb.e) return false;
      return deepEq(ra.args.post(), rb.args.post());
    })();
    if (same) { pass++; } else {
      record('retargetToolChoice', `body=${inspect(body).slice(0, 150)} map=${inspect([...map||[]])}\n  orig: ${show(ra)} post=${inspect(ra.args.post()).slice(0, 250)}\n  rust: ${show(rb)} post=${inspect(rb.args.post()).slice(0, 250)}`);
    }
  }
}

// ============ aliasHistoryToolCalls ============
for (const body of bodies) {
  for (const map of maps) {
    const ra = callSide(orig, 'aliasHistoryToolCalls', () => { const b = clone(body); return { list: [b, map], arg0: b, post: () => b }; });
    const rb = callSide(rust, 'aliasHistoryToolCalls', () => { const b = clone(body); return { list: [b, map], arg0: b, post: () => b }; });
    const same = (() => {
      const errSame = (ra.e || rb.e) ? !!(ra.e && rb.e && ra.e.constructor === rb.e.constructor
        && ra.e.message.replace(/[\uD800-\uDFFF]/g, '�') === rb.e.message.replace(/[\uD800-\uDFFF]/g, '�')) : false;
      if (errSame) return true;
      if (ra.e || rb.e) return false;
      return deepEq(ra.args.post(), rb.args.post());
    })();
    if (same) { pass++; } else {
      record('aliasHistoryToolCalls', `body=${inspect(body).slice(0, 150)} map=${inspect([...map||[]])}\n  orig: ${show(ra)} post=${inspect(ra.args.post()).slice(0, 250)}\n  rust: ${show(rb)} post=${inspect(rb.args.post()).slice(0, 250)}`);
    }
  }
}

// ============ restoreToolNames ============
for (const payload of payloads) {
  for (const map of maps) {
    const ra = callSide(orig, 'restoreToolNames', () => ({ list: [clone(payload), map], arg0: clone(payload) }));
    const rb = callSide(rust, 'restoreToolNames', () => ({ list: [clone(payload), map], arg0: clone(payload) }));
    eqOutcome('restoreToolNames', ra, rb, `payload=${inspect(payload).slice(0, 150)} map=${inspect([...(map||[])]).slice(0, 120)}`);
  }
}

console.log(`\n${pass} pass, ${fail} fail`);
for (const f of fails) console.log('FAIL', f);
process.exit(fail ? 1 : 0);
