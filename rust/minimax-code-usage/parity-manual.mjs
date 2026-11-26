// Manual parity harness: original minimaxCodeUsage.js vs adapter.
// Requires .minimaxCodeUsage.orig.js next to the adapter.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/services/.minimaxCodeUsage.orig.js');
const adapter = await import('../../js/9router/open-sse/services/minimaxCodeUsage.js');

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
function runBoth(name, arg) {
  for (const fn of ['parseMembership', 'parsePlanWindows']) {
    check(`${fn} ${name}`, outcome(adapter[fn], arg), outcome(orig[fn], arg));
  }
}

// ---------- parseMembership cases ----------
const NOW = 1700000000;
const memCases = [
  undefined, null, true, 5, 'x', [], {},
  { data: {} },
  { has_token_plan: true },
  { has_token_plan: false },
  { has_token_plan: 'yes' },
  { has_token_plan: 1 },
  { data: { has_token_plan: true } },
  { data: { has_token_plan: false, token_plan_tier: 'pro' } },
  { data: { token_plan_expires_at: NOW } },
  { data: { token_plan_expires_at: 0 } },
  { data: { token_plan_expires_at: -5 } },
  { data: { token_plan_expires_at: '123' } },
  { data: { token_plan_expires_at: 1e20 } },
  { data: { op_group_id: ' g-1 ' } },
  { data: { op_group_id: '' } },
  { data: { op_group_id: '   ' } },
  { data: { op_group_id: 5 } },
  { data: { token_plan_tier: ' Max ' } },
  { op_group_id: 'top', data: { op_group_id: 'nested' } },
  { token_plan_tier: 'outer', data: { token_plan_tier: null } },
  { has_token_plan: null, data: { has_token_plan: true } },
  { op_credit_summary: { total_remaining_amount: '42.5' } },
  { data: { op_credit_summary: { total_remaining_amount: '7' } } },
  { data: { op_credit_summary: {} } },
  { data: { opcredit_balance: '99' } },
  { data: { opcredit_balance: 12.5 } },
  { data: { opcredit_balance: '  ' } },
  { data: { opcredit_balance: 0 } },
  { data: { opcredit_balance: NaN } },
  { data: { opcredit_balance: Infinity } },
  { opcredit_balance: 'outer', data: { op_credit_summary: { total_remaining_amount: 'inner' } } },
  { data: { op_credit_summary: { total_remaining_amount: '' }, opcredit_balance: 'fb' } },
  { data: { op_credit_summary: null, opcredit_balance: 3 } },
  { op_credit_summary: 'str', data: { opcredit_balance: 'x' } },
  { data: { op_credit_summary: [1, 2] } },
  { data: { extra: { nested: true } } },
];
for (const [i, a] of memCases.entries()) runBoth(`mem[${i}]`, a);

// ---------- parsePlanWindows cases ----------
const H = 3600_000, D = 86400_000;
const win = (over = {}) => ({
  model_name: 'general',
  current_interval_remaining_percent: 50,
  current_interval_status: 1,
  start_time: NOW - 100,
  end_time: NOW + 5 * 3600,
  current_weekly_remaining_percent: 80,
  current_weekly_status: 1,
  weekly_start_time: NOW - 1000,
  weekly_end_time: NOW + 7 * 24 * 3600,
  ...over,
});
const pwCases = [
  undefined, null, true, 5, 'x', [], {},
  { model_remains: [] },
  { model_remains: [win()] },
  { model_remains: [win({ model_name: 'MiniMax-M3.1' })] },
  { model_remains: [win({ model_name: 'GENERAL' })] },
  { model_remains: [win({ model_name: '  general  ' })] },
  { model_remains: [win({ model_name: '' })] },
  { model_remains: [win({ model_name: 5 })] },
  { model_remains: [win({ model_name: null })] },
  { model_remains: [win({ model_name: { a: 1 } })] },
  { model_remains: [win({ model_name: ['a', 'b'] })] },
  { model_remains: [win({ model_name: 'éclair' })] },
  { model_remains: [win({ current_interval_status: 3, current_weekly_status: 3, current_interval_total_count: 0, current_weekly_total_count: 0 })] },
  { model_remains: [win({ current_interval_status: 3, current_weekly_status: 3, current_interval_total_count: 5 })] },
  { model_remains: [win({ current_interval_status: 2 })] },
  { model_remains: [win({ current_interval_remaining_percent: undefined })] },
  { model_remains: [win({ current_interval_remaining_percent: -10 })] },
  { model_remains: [win({ current_interval_remaining_percent: 150 })] },
  { model_remains: [win({ current_interval_remaining_percent: '50' })] },
  { model_remains: [win({ current_interval_remaining_percent: NaN })] },
  { model_remains: [win({ start_time: 0, end_time: 0 })] },
  { model_remains: [win({ start_time: NOW, end_time: NOW + 30 * 60 })] },
  { model_remains: [win({ start_time: NOW, end_time: NOW + 90 * 60 })] },
  { model_remains: [win({ start_time: NOW, end_time: NOW + 25 * 3600 })] },
  { model_remains: [win({ start_time: NOW, end_time: NOW + 2 * D + 5 * H })] },
  { model_remains: [win({ start_time: NOW * 1000, end_time: (NOW + 3600) * 1000 })] },
  { model_remains: [win({ end_time: NOW + 86400 })] },
  { model_remains: [win({ end_time: 1e20 })] },
  { model_remains: [win({ current_weekly_status: 3 })] },
  { model_remains: [win({ current_interval_status: 3 })] },
  { model_remains: [null, win()] },
  { model_remains: [5, 'x', win()] },
  { model_remains: 'not-array' },
  { model_remains: { 0: win() } },
  { base_resp: { status_code: 0 }, model_remains: [win()] },
  { base_resp: { status_code: 1, status_msg: 'bad plan' } },
  { base_resp: { status_code: 2 } },
  { base_resp: { status_code: 'x' }, model_remains: [] },
  { base_resp: null, model_remains: [win()] },
  { base_resp: { status_code: 0 } },
  { base_resp: { status_code: 5 }, model_remains: [win()] },
];
for (const [i, a] of pwCases.entries()) runBoth(`pw[${i}]`, a);

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
