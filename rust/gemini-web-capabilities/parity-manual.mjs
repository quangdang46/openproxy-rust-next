// Manual parity harness: original capabilities.js vs adapter (rust/gemini-web-capabilities).
// Requires .capabilities.orig.js next to the adapter — regenerate with:
//   git show HEAD~1:js/9router/open-sse/executors/gemini-web/capabilities.js > js/9router/open-sse/executors/gemini-web/.capabilities.orig.js
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/executors/gemini-web/.capabilities.orig.js');
const adapter = await import('../../js/9router/open-sse/executors/gemini-web/capabilities.js');

let pass = 0, fail = 0;
const fails = [];

function outcome(fn, arg) {
  try {
    return { ok: true, value: fn(arg) };
  } catch (e) {
    return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) };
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
function runAll(name, arg) {
  for (const fn of ['isForcingToolChoice', 'requestsThinkingBudget', 'checkGeminiWebUnsupportedControls']) {
    check(`${fn} ${name}`, outcome(adapter[fn], arg), outcome(orig[fn], arg));
  }
}

const toolChoiceCases = [
  undefined, null, true, false, 0, 1, '', ' ', 'required', 'REQUIRED', ' Required ',
  'any', 'ANY', 'auto', 'none', 'function', 'tool', 'xyz', 'requiredx',
  {}, { type: 'function' }, { type: ' FUNCTION ' }, { type: 'tool' }, { type: 'any' },
  { type: 'auto' }, { type: 'none' }, { type: 'required' }, { type: '' }, { type: '   ' },
  { type: 5 }, { type: null }, { type: undefined }, { type: {} }, { type: ['function'] },
  { type: 'function', name: 'f' }, { name: 'f' }, { function: {} },
  [], ['required'], [{ type: 'function' }],
  'function',
  { type: 'FuNcTiOn' }, { TYPE: 'function' },
  { type: '\u00a0required\u00a0' }, { type: 'requ\u0130red' },
];
for (const [i, a] of toolChoiceCases.entries()) runAll(`tc[${i}]`, a);

const effortCases = [
  undefined, null, true, 0, '', ' ', 'none', 'NONE', ' None ', 'minimal', 'MINIMAL',
  'low', 'medium', 'high', 'xhigh', 'max', 'auto', 'required', 'none ',
  ' minimAl ', '\tnone\n', 'n\u00f8ne', { toString: undefined }, [], {},
  'nonee', 'non', 'minimalx', 'NONE\u00a0',
];
for (const [i, a] of effortCases.entries()) runAll(`effort[${i}]`, a);

const bodyCases = [
  undefined, null, true, 5, 'x', [], {},
  { reasoning_effort: 'high' },
  { reasoning_effort: 'none' },
  { reasoning_effort: 'minimal' },
  { reasoning_effort: 'low' },
  { reasoning_effort: ' HIGH ' },
  { tool_choice: 'required' },
  { tool_choice: 'any' },
  { tool_choice: { type: 'function' } },
  { tool_choice: 'auto' },
  { tool_choice: { type: 'auto' } },
  { reasoning_effort: 'high', tool_choice: 'required' },
  { reasoning_effort: 'none', tool_choice: 'auto' },
  { reasoning_effort: 5, tool_choice: null },
  { reasoning_effort: 'none', tool_choice: { type: 'function' } },
  { other: 1 },
  { reasoning_effort: 'minimal', tool_choice: 'none' },
  { reasoning_effort: 'medium', tool_choice: { type: 'tool' } },
  { reasoning_effort: 'x', tool_choice: { type: 'any' } },
];
for (const [i, a] of bodyCases.entries()) runAll(`body[${i}]`, a);

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
