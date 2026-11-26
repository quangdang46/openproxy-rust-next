// Generates inputs.jsonl for rust-anything record — record-codec markers.
// parseMembership + parsePlanWindows are deterministic (epoch→ISO is pure).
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

const NOW = 1700000000;
const memPool = [
  undefined, null, true, 5, 'x', [], {},
  { data: {} }, { has_token_plan: true }, { has_token_plan: false },
  { has_token_plan: 'yes' }, { has_token_plan: 1 },
  { data: { has_token_plan: true } },
  { data: { has_token_plan: false, token_plan_tier: 'pro' } },
  { data: { token_plan_expires_at: NOW } },
  { data: { token_plan_expires_at: 0 } },
  { data: { token_plan_expires_at: -5 } },
  { data: { token_plan_expires_at: '123' } },
  { data: { token_plan_expires_at: 1e20 } },
  { data: { op_group_id: ' g-1 ' } }, { data: { op_group_id: '' } },
  { data: { op_group_id: '   ' } }, { data: { op_group_id: 5 } },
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
for (const a of memPool) push('parseMembership', [a]);

const H = 3600_000;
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
const pwPool = [
  undefined, null, true, 5, 'x', [], {},
  { model_remains: [] }, { model_remains: [win()] },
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
  { model_remains: [win({ start_time: NOW, end_time: NOW + 2 * 86400000 + 5 * H })] },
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
for (const a of pwPool) push('parsePlanWindows', [a]);

// deterministic random cases
let seed = 99;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];
const names = ['general', 'GENERAL', 'General', 'MiniMax-M3', 'pro', 'x', '', 'é', 'ß'];
const statuses = [0, 1, 2, 3, 4, -1, 'x', null, undefined];
const pcts = [0, 25, 50, 80, 100, 150, -10, '50', NaN, null, undefined];
const times = [NOW - 100, NOW, NOW + 3600, NOW + 86400, 0, -5, 1e12 * 2, 'x', null];
for (let i = 0; i < 300; i++) {
  const w = {};
  if (rand() < 0.9) w.model_name = pick(names);
  for (const [k, pool] of [
    ['current_interval_remaining_percent', pcts], ['current_interval_status', statuses],
    ['start_time', times], ['end_time', times],
    ['current_weekly_remaining_percent', pcts], ['current_weekly_status', statuses],
    ['weekly_start_time', times], ['weekly_end_time', times],
    ['current_interval_total_count', statuses], ['current_weekly_total_count', statuses],
  ]) if (rand() < 0.6) w[k] = pick(pool);
  const body = { model_remains: [w] };
  if (rand() < 0.3) body.base_resp = { status_code: pick(statuses), status_msg: pick(['bad', 'err', 5, null]) };
  push('parsePlanWindows', [body]);
  if (rand() < 0.4) {
    push('parseMembership', [{
      data: {
        has_token_plan: pick([true, false, 'x', 1, null]),
        token_plan_tier: pick(['pro', 'max', '', ' x ']),
        token_plan_expires_at: pick([NOW, 0, -1, 'x', 1e20]),
        op_group_id: pick(['g', '', ' g ']),
        op_credit_summary: rand() < 0.5 ? { total_remaining_amount: pick(['1.5', '', 3, null]) } : undefined,
        opcredit_balance: pick(['9', 2.5, '', null]),
      },
      op_credit_summary: rand() < 0.3 ? { total_remaining_amount: 'outer' } : undefined,
    }]);
  }
}

writeFileSync(new URL('./inputs.jsonl', import.meta.url), lines.join('\n') + '\n');
console.log(`${lines.length} cases`);
