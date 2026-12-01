// Input generator for cursor-resp — covers cursorToOpenAIResponse(chunk, state).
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

const F = "cursorToOpenAIResponse";

const scalars = [
  undefined, null, false, true, 0, -0, 1, -1, 1.5, NaN, Infinity, -Infinity,
  "", " ", "x", "0", "chat.completion.chunk", "chat.completion",
  {}, [], [1], { object: "chat.completion.chunk", choices: [1] },
  { object: "chat.completion", choices: [] }, { object: "chat.completion.chunk" },
  { choices: [1] }, { object: 5, choices: "x" },
  U(), N("NaN"), N("Infinity"), N("-Infinity"), N("-0"), N("0"),
  B("0"), B("5"), B("-3"),
  BY([72]), BY([]), BF([104]), BF([]), M([]), ST([]),
  S([0x61]), S([]), D("2025-01-02T03:04:05.000Z"), D("Invalid"),
];
const states = [undefined, null, {}, { foo: 1 }, [], "state", 0, true];

for (const c of scalars) add(F, [c]);
for (const c of scalars) add(F, [c, undefined]);
for (const c of scalars) for (const s of states.slice(0, 4)) add(F, [c, s]);
add(F, []);
add(F, [{}]);

writeFileSync(new URL("./inputs.jsonl", import.meta.url), out.map((o) => JSON.stringify(o)).join("\n") + "\n");
console.log(`wrote ${out.length} cases`);
