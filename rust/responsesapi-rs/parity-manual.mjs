// Parity: replay inputs.jsonl + curated extras vs .orig oracle (staged: entropy pinned).
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as orig from "./oracle.mjs";
import * as adp from "./index.cjs";

const ENT = { now: 1700000000123 };
// marker revival (same codec as index.cjs) — applied to BOTH sides so the
// oracle sees the same JS values the adapter passes to Rust.
const revive = (v) => Array.isArray(v) ? v.map(revive)
  : v && typeof v === 'object'
    ? (v.$undefined !== undefined ? undefined
      : v.$utf16 ? String.fromCharCode(...v.$utf16)
      : v.$num !== undefined ? Number(v.$num)
      : v.$bigint !== undefined ? BigInt(v.$bigint)
      : v.$date !== undefined ? new Date(v.$date)
      : v.$map ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : v.$set ? new Set(v.$set.map(revive))
      : v.$bytes ? new Uint8Array(v.$bytes)
      : v.$buffer ? Buffer.from(v.$buffer)
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v;
const revArgs = (args) => args.map(revive);
const call = (m, fn, args) => { try { return { ok: true, v: m[fn](...args) }; } catch (e) { return { ok: false, e: String(e && e.message || e) }; } };
let pass = 0, fail = 0;
const check = (fn, args) => {
  // pin entropy.now for clampResponsesCallId fallback determinism (adapter contract)
  const rargs = revArgs(args);
  const a2 = fn === "clampResponsesCallId" && !(rargs[1] && typeof rargs[1] === "object" && "now" in rargs[1]) ? [rargs[0], ENT] : rargs;
  const a = call(adp, fn, a2), o = call(orig, fn, a2);
  try {
    assert.equal(a.ok, o.ok);
    if (a.ok) assert.deepStrictEqual(a.v, o.v); else assert.equal(a.e, o.e);
    pass++;
  } catch (e) {
    fail++;
    if (fail <= 10) console.log("FAIL", fn, JSON.stringify(args).slice(0, 160), "\n adp:", JSON.stringify(a).slice(0, 200), "\n org:", JSON.stringify(o).slice(0, 200));
  }
};
for (const line of readFileSync(new URL("./inputs.jsonl", import.meta.url), "utf8").trim().split("\n")) {
  const { fn, args } = JSON.parse(line);
  check(fn, args);
}
// curated extras
const extra = [
  ["normalizeResponsesInput", ["\t\n hi \r\n"]],
  ["normalizeResponsesInput", [[{ type: "message", role: "user", content: [{ type: "input_text", text: "x" }] }]]],
  ["clampResponsesCallId", ["a".repeat(64)]], ["clampResponsesCallId", ["a".repeat(65)]],
  ["clampResponsesCallId", ["", ENT]], ["clampResponsesCallId", [0, ENT]],
  ["coerceResponsesArguments", ["\n\t { } \n"]], ["coerceResponsesArguments", ["1e999"]],
  ["coerceResponsesArguments", [{ a: undefined }]], ["coerceResponsesArguments", [[undefined, 1]]],
  ["coerceResponsesOutput", [[{ text: "a" }, { text: "b" }]]],
  ["coerceResponsesOutput", [[null, [1, 2], { text: "x" }]]],
  ["convertResponsesApiFormat", [{ input: [{ type: "function_call", name: "f", arguments: "{}", call_id: "c" }, { type: "function_call_output", call_id: "c", output: [1, { text: "x" }] }] }]],
  ["convertResponsesApiFormat", [{ input: [{ type: "message", role: "user", content: [{ type: "input_image" }] }] }]],
  ["convertResponsesApiFormat", [{ input: [{ type: "message", role: "user", content: [{ type: "input_image", image_url: "", file_id: "" }] }] }]],
];
for (const [fn, args] of extra) check(fn, args);
console.log(`parity-manual: ${pass} pass / ${fail} fail`);
process.exit(fail ? 1 : 0);
