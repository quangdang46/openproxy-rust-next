// Input generator for max-tokens — covers adjustMaxTokens(body, ceiling?).
import { writeFileSync } from "node:fs";
const out = [];
const add = (fn, args) => out.push({ fn, args });

const U = () => ({ $undefined: true });
const S = (arr) => ({ $utf16: arr });
const N = (s) => ({ $num: s });
const B = (s) => ({ $bigint: s });
const D = (s) => ({ $date: s });
const BY = (a) => ({ $bytes: a });
const BF = (a) => ({ $buffer: a });
const M = (a) => ({ $map: a });
const ST = (a) => ({ $set: a });

const F = "adjustMaxTokens";

// Scalar zoo for max_tokens / budget_tokens / ceiling.
// NOTE: $date is excluded from budget_tokens — `budget + 1024` would hit
// Date#toString (locale/TZ-bound), which no port can reproduce faithfully.
const scalars = [
  undefined, null, false, true, 0, -0, 1, 100, 31999, 32000, 32001, 63999, 64000, 64001,
  128000, -5, 1.5, NaN, Infinity, -Infinity,
  "", " ", "0", "00", "100", " 42 ", "abc", "12x", "0x10", "1e3", "-7", "NaN", "Infinity",
  {}, [], [5], [1, 2], { a: 1 },
  U(), N("NaN"), N("Infinity"), N("-Infinity"), N("-0"),
  B("0"), B("5"), B("-3"), B("123456789012345678901234567890"),
  BY([72, 105]), BY([]), BF([104, 105]), BF([]), M([]), ST([]),
  S([0x61]), S([]), // "a", ""
];
const budgetScalars = scalars.filter((v) => {
  const s = JSON.stringify(v);
  return !(s && s.includes('"$date"'));
});

// ── body shapes ──
const bodies = [
  null, undefined, U(), 5, "str", true, B("7"), N("3"),
  {},
  { max_tokens: undefined },
  { max_tokens: null },
  { tools: null },
  { thinking: null },
  { max_tokens: 100 },
  { max_tokens: 100, tools: [{ type: "function" }] },
  { max_tokens: 100, tools: [] },
  { max_tokens: 100, tools: null },
  { max_tokens: 100, tools: "yes" },
  { max_tokens: 100, tools: {} },
  { max_tokens: 31999, tools: [1] },
  { max_tokens: 32000, tools: [1] },
  { max_tokens: 0, tools: [1] },
  { max_tokens: "50", tools: [1] },
  { max_tokens: 100, thinking: { budget_tokens: 5000 } },
  { max_tokens: 100, thinking: { budget_tokens: 99000 } },
  { max_tokens: 100, thinking: { budget_tokens: 100 } },
  { max_tokens: 100, thinking: { budget_tokens: 101 } },
  { max_tokens: 64000, thinking: { budget_tokens: 65000 } },
  { max_tokens: 100, thinking: {} },
  { max_tokens: 100, thinking: null },
  { max_tokens: 100, thinking: undefined },
  { max_tokens: 100, thinking: 5 },
  { max_tokens: 100, thinking: "x" },
  { max_tokens: 100, thinking: { budget_tokens: 0 } },
  { max_tokens: 100, thinking: { budget_tokens: "5000" } },
  { max_tokens: 100, thinking: { budget_tokens: "abc" } },
  { max_tokens: 100, thinking: { budget_tokens: {} } },
  { max_tokens: 100, thinking: { budget_tokens: [5] } },
  { max_tokens: 100, thinking: { budget_tokens: true } },
  { max_tokens: 100, thinking: { budget_tokens: null } },
  { max_tokens: 100, thinking: { budget_tokens: U() } },
  { max_tokens: 100, thinking: { budget_tokens: B("5000") } },
  { max_tokens: 100, thinking: { budget_tokens: B("5") } },
  { max_tokens: "abc", tools: [1], thinking: { budget_tokens: "5" } },
  { max_tokens: [5], thinking: { budget_tokens: 10 } },
];

// ── scalar sweeps on the three read positions ──
for (const v of scalars) add(F, [{ max_tokens: v }]);
for (const v of scalars) add(F, [{ max_tokens: v }, undefined]);
for (const v of scalars) add(F, [{ max_tokens: 100, tools: v }]);
for (const v of scalars) add(F, [{ max_tokens: 100, thinking: v }]);
for (const v of budgetScalars) {
  add(F, [{ max_tokens: 100, thinking: { budget_tokens: v } }]);
  add(F, [{ max_tokens: "abc", thinking: { budget_tokens: v } }]);
  add(F, [{ max_tokens: 100000, thinking: { budget_tokens: v } }]);
}
for (const v of scalars) add(F, [{ max_tokens: 100 }, v]);

// ── combined chaos ──
const ceilings = [undefined, null, 0, 1, 32000, 64000, 128000, -1, "64000", "abc", {}, [], true, false, NaN, Infinity, B("9"), D("2025-01-02T03:04:05.000Z"), U(), N("NaN")];
const mt = [undefined, null, 0, 100, 31999, 64000, 70000, "50", "abc", {}, [], B("5"), N("NaN"), D("2025-06-01T00:00:00.000Z")];
const tools = [undefined, null, [], [1], {}, "x"];
const thinking = [undefined, null, {}, { budget_tokens: 5000 }, { budget_tokens: "5000" }, { budget_tokens: B("5") }, 5];
let i = 0;
for (const c of ceilings)
  for (const m of mt)
    for (const t of tools)
      for (const th of thinking) {
        if (++i % 7 !== 0) continue; // ~1/7 of the product, still broad
        add(F, [{ max_tokens: m, tools: t, thinking: th }, c]);
      }

// ── arg-count edges ──
add(F, []);
add(F, [{}, undefined]);
add(F, [null]);
add(F, [null, 100]);
add(F, [undefined, undefined]);
add(F, [{ max_tokens: 1e21 }]);
add(F, [{ max_tokens: 1e21 }, 1e21]);
add(F, [{ max_tokens: -1e21 }]);
add(F, [{ max_tokens: 5e-324 }]);
add(F, [{ max_tokens: Number.MAX_SAFE_INTEGER }, Number.MAX_SAFE_INTEGER]);

writeFileSync(new URL("./inputs.jsonl", import.meta.url), out.map((o) => JSON.stringify(o)).join("\n") + "\n");
console.log(`wrote ${out.length} cases`);
