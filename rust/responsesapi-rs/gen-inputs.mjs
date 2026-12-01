// Input generator for responsesapi-rs — covers all 5 exports incl. edge cases.
import { writeFileSync } from "node:fs";
const out = [];
const add = (fn, args) => out.push({ fn, args });

const U = (s) => ({ $undefined: true });
const S = (arr) => ({ $utf16: arr });
const N = (s) => ({ $num: s });
const B = (s) => ({ $bigint: s });
const D = (s) => ({ $date: s });
const BY = (a) => ({ $bytes: a });
const BF = (a) => ({ $buffer: a });
const M = (a) => ({ $map: a });
const ST = (a) => ({ $set: a });

// normalizeResponsesInput
const normInputs = [
  "hello", "", "   ", "  hi  ", "日本語", "...",
  [], [1, "x"], [{ type: "message", role: "user", content: [] }],
  null, undefined, 0, false, {}, "x".repeat(100),
  [null], [undefined], [{ role: "user" }], "😀emoji", "\uD800lone",
];
for (const i of normInputs) add("normalizeResponsesInput", [i]);

// clampResponsesCallId — always pass entropy.now for fallback determinism
const clampIds = [
  "short", "x".repeat(64), "x".repeat(65), "x".repeat(100),
  "", null, undefined, 0, false, {}, [], "😀".repeat(40), "\uD800".repeat(70),
  { $utf16: [0x61, 0x62] }, 123, true,
];
for (const id of clampIds) add("clampResponsesCallId", [id, { now: 1700000000000 }]);
add("clampResponsesCallId", [null]); // no entropy → Date.now path (nondeterministic, skip record)
add("clampResponsesCallId", ["ok", { now: "notanum" }]);
add("clampResponsesCallId", ["ok", { now: null }]);
add("clampResponsesCallId", ["ok", U()]);
add("clampResponsesCallId", ["ok", { now: N("NaN") }]);
add("clampResponsesCallId", ["ok", { now: N("Infinity") }]);

// coerceResponsesArguments
const coerceArgs = [
  undefined, null, "", "{}", "{bad", "[1,2]", "  {\"a\":1}  ", "null", "123", "\"str\"",
  5, -0, N("NaN"), N("Infinity"), true, false, {}, { a: 1, b: [2, null] }, [], [1, "x"],
  B("123"), B("-5"), D("2024-01-01T00:00:00.000Z"), D("Invalid"), BY([1, 2, 255]),
  BF([104, 105]), M([[["k", 1]]]), ST([1, 2]), { nested: U() }, [U(), { a: U() }],
  "😀", S([0x61, 0xD800]), { $utf16: [0x61, 0xD800] },
];
for (const v of coerceArgs) add("coerceResponsesArguments", [v]);

// coerceResponsesOutput
const coerceOuts = [
  "text", "", undefined, null, 0, 5, -3.14, N("NaN"), N("-0"), true, false,
  {}, { a: 1 }, [], [1, "x"], [null, undefined, "a", 5, {}, [1, 2]],
  [{ text: "hello" }, { text: 5 }, { noText: 1 }, null, "str", { text: null }, { text: [1, 2] }, { text: { a: 1 } }],
  B("42"), D("2024-06-01T12:00:00.000Z"), D("Invalid"), BY([65, 66]), BF([1]),
  M([]), ST([]), { $undefined: true }, { nested: { deep: [1, { x: U() }] } },
];
for (const v of coerceOuts) add("coerceResponsesOutput", [v]);

// convertResponsesApiFormat
const mkMsg = (role, content) => ({ type: "message", role, content });
const mkText = (t, ty = "input_text") => ({ type: ty, text: t });
const bodies = [
  {}, { input: "" }, { input: null }, { input: 0 }, { input: false },
  { input: "hello" }, { input: "   " }, { input: [] },
  { input: [{ type: "message", role: "user", content: [mkText("hi")] }] },
  { input: [{ role: "user", content: "plain" }] }, // no type → role fallback
  { input: [{ type: "message", role: "user" }] }, // no content
  { input: [{ type: "message", role: "user", content: "str content" }] },
  { input: [{ type: "message", role: "user", content: [mkText("a"), { type: "input_text", text: "b" }, { type: "output_text", text: "c" }, { type: "input_image", image_url: "http://x", detail: "high" }, { type: "input_image", file_id: "fid" }, { type: "other", keep: 1 }, "raw", 5, null] }] },
  { input: [{ type: "function_call", name: "fn", arguments: "{}", call_id: "c1" }] },
  { input: [{ type: "function_call", call_id: "c1" }] }, // nameless → skip
  { input: [{ type: "function_call", name: "  ", call_id: "c1" }] },
  { input: [{ type: "function_call", name: 5, call_id: "c1" }] },
  { input: [{ type: "function_call", name: "f", arguments: { a: 1 }, call_id: "c1" }, { type: "function_call", name: "g", arguments: "[1]", call_id: "c2" }, { type: "function_call_output", call_id: "c1", output: "res1" }, { type: "function_call_output", call_id: "c2", output: { x: 1 } }, { type: "message", role: "user", content: [mkText("next")] }] },
  { input: [{ type: "reasoning", summary: [] }, { type: "message", role: "assistant", content: [mkText("think", "output_text")] }] },
  { input: [{ type: "unknown_type", foo: 1 }, { type: "message", role: "user", content: [] }] },
  { input: [null] }, { input: [undefined] }, { input: [5, "str", true] },
  { input: "txt", instructions: "be nice", include: ["x"], prompt_cache_key: "k", store: true, reasoning: { e: 1 }, extra: "keep" },
  { input: [{ type: "message", role: "user", content: [mkText("a")] }], messages: [{ role: "old" }] }, // messages key position
  null, undefined, "str", 5, true, [], [1],
];
for (const b of bodies) add("convertResponsesApiFormat", [b]);

writeFileSync(new URL("./inputs.jsonl", import.meta.url), out.map((o) => JSON.stringify(o)).join("\n") + "\n");
console.log("wrote", out.length, "inputs");
