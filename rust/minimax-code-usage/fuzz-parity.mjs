// Fuzz parity: random membership/plan-window payloads through both parsers.
import assert from 'node:assert/strict';

const orig = await import('../../js/9router/open-sse/services/.minimaxCodeUsage.orig.js');
const adapter = await import('../../js/9router/open-sse/services/minimaxCodeUsage.js');

let seed = 0xdecaf;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

function outcome(fn, arg) {
  try { return { ok: true, value: fn(arg) }; }
  catch (e) { return { ok: false, error: e?.constructor?.name + ': ' + (e?.message ?? String(e)) }; }
}
function eq(a, b) {
  try { assert.deepStrictEqual(a, b); return true; } catch { return false; }
}

const scalars = [undefined, null, true, false, 0, 1, -1, 1.5, NaN, Infinity,
  -Infinity, '', ' ', 'x', 'pro', 'g-1', '  padded  ', [], {}, [1, 2],
  { a: 1 }, 'general', 'GENERAL', 'MiniMax', 'é', 'ß', 'İ'];
const memKeys = ['has_token_plan', 'token_plan_tier', 'token_plan_expires_at',
  'op_group_id', 'opcredit_balance', 'op_credit_summary', 'data', 'extra'];
const winKeys = ['model_name', 'current_interval_remaining_percent',
  'current_interval_status', 'start_time', 'end_time',
  'current_weekly_remaining_percent', 'current_weekly_status',
  'weekly_start_time', 'weekly_end_time', 'current_interval_total_count',
  'current_weekly_total_count'];

function randObj(keys, depth) {
  const o = {};
  const n = ri(5);
  for (let i = 0; i < n; i++) o[pick(keys)] = randVal(depth + 1);
  return o;
}
function randVal(depth) {
  const r = rand();
  if (depth > 2 || r < 0.55) return pick(scalars.concat([ri(2000) - 1000, ri(1e13)]));
  if (r < 0.8) return randObj(memKeys, depth);
  return Array.from({ length: ri(3) }, () => randVal(depth + 1));
}

const NOW = Math.floor(Date.now() / 1000);
function randWindow() {
  const o = {};
  for (const k of winKeys) {
    if (rand() < 0.7) {
      if (k === 'model_name') o[k] = pick(['general', 'GENERAL', 'MiniMax-M3', 'pro', '', 'x', 5, null, { a: 1 }]);
      else if (k.includes('status') || k.includes('count')) o[k] = pick([0, 1, 2, 3, 4, -1, 'x', null]);
      else if (k.includes('time')) o[k] = pick([NOW - 100, NOW, NOW + 3600, NOW + 86400, 0, -5, 1e12 * 2, 'x']);
      else o[k] = pick([0, 25, 50, 80, 100, 150, -10, '50', NaN, null]);
    }
  }
  return o;
}

const N = parseInt(process.env.FUZZ_N || '30000', 10);
let pass = 0, fail = 0;
const fails = [];
for (let i = 0; i < N; i++) {
  let arg;
  if (rand() < 0.5) {
    arg = rand() < 0.6 ? randObj(memKeys, 0)
      : rand() < 0.5 ? { data: randObj(memKeys, 0), op_credit_summary: randObj(['total_remaining_amount'], 0) }
      : randVal(0);
  } else {
    const kind = rand();
    if (kind < 0.6) {
      arg = { model_remains: Array.from({ length: ri(4) }, randWindow) };
      if (rand() < 0.3) arg.base_resp = randObj(['status_code', 'status_msg'], 0);
    } else if (kind < 0.8) {
      arg = { base_resp: randObj(['status_code', 'status_msg'], 0), model_remains: Array.from({ length: ri(3) }, randWindow) };
    } else {
      arg = randObj(['model_remains', 'base_resp', 'data'], 0);
    }
  }
  for (const fn of ['parseMembership', 'parsePlanWindows']) {
    const g = outcome(adapter[fn], arg);
    const w = outcome(orig[fn], arg);
    if (eq(g, w)) pass++;
    else {
      fail++;
      if (fails.length < 10) fails.push({ i, fn, arg: JSON.stringify(arg)?.slice(0, 300), got: g, want: w });
    }
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
for (const f of fails) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
