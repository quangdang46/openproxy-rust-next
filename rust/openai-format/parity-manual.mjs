// Parity: replay inputs.jsonl + curated combos vs the original openai.js.
// filterToOpenAIFormat mutates `body` — each side gets a fresh deep clone.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as orig from "../../js/9router/open-sse/translator/formats/.openai.orig.js";
import * as adpJs from "../../js/9router/open-sse/translator/formats/openai.js";
import * as adpDirect from "./index.cjs";
const adp = { ...adpDirect, filterToOpenAIFormat: (...a) => adpJs.filterToOpenAIFormat(...a) };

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
const clone = (v) => structuredClone(v, { transfer: undefined });

// BigInt/Map/Set survive structuredClone; undefined object props are kept.
const call = (m, fn, args) => {
  const a = args.map((x) => clone(x));
  try { return { ok: true, v: m[fn](...a) }; }
  catch (e) { return { ok: false, e: String(e && e.message || e) }; }
};

let pass = 0, fail = 0;
const fails = [];
const check = (fn, args) => {
  const rargs = revArgs(args);
  const a = call(adp, fn, rargs);
  const o = call(orig, fn, rargs.map(clone));
  let same;
  if (a.ok !== o.ok) same = false;
  else if (!a.ok) same = a.e === o.e || a.e.split(":")[0] === o.e.split(":")[0];
  else {
    try { assert.deepStrictEqual(a.v, o.v); same = true; }
    catch { same = false; }
  }
  if (same) pass++;
  else { fail++; fails.push({ fn, args: JSON.stringify(args)?.slice(0, 300), got: a, want: o }); }
};

// 1) recorded inputs
for (const line of readFileSync(new URL("./inputs.jsonl", import.meta.url), "utf8").trim().split("\n")) {
  const c = JSON.parse(line);
  check(c.fn, c.args);
}

// 2) curated extras — combos not in inputs
const msg = (role, content, extra = {}) => ({ role, content, ...extra });
const bodies = [
  { messages: [msg("developer", [{ type: "text", text: "d", signature: "s" }]), msg("user", "u"), msg("assistant", [{ type: "tool_use", id: "1" }], { tool_calls: [{ id: "1" }] })] },
  { messages: [msg("user", [{ type: "text", text: "a" }, { type: "tool_result", content: [{ type: "text", text: "r" }] }])] },
  { messages: [msg("user", "x")], tools: [{ functionDeclarations: [{ name: "a", description: "d", parameters: { p: 1 } }, { name: "b", parameters: 0 }] }] },
  { messages: [msg("user", "x")], tools: [{ type: "function", function: { name: "f" } }, { name: "g", description: "", input_schema: null }] },
  { messages: [msg("user", "x")], tool_choice: { type: "tool", name: "f" }, tools: [{ type: "function", function: { name: "f" } }] },
  { messages: [msg("user", [{ type: "text", text: "  " }]), msg("user", [{ type: "image", source: {} }])], tools: [] },
  { messages: [msg("user", "x")], tools: [], tool_choice: { type: "any" } },
  { messages: [msg("system", [{ type: "thinking", thinking: "t" }])] },
  { messages: [msg("assistant", "", { tool_calls: {} }), msg("assistant", "s")] },
  { messages: [msg("tool", "t"), msg("user", "  "), msg("user", "y")] },
];
for (const b of bodies) check("filterToOpenAIFormat", [b]);
for (const b of bodies) check("filterToOpenAIFormat", [b, { preserveCacheControl: true }]);
check("filterToOpenAIFormat", [bodies[0], null]);
check("filterToOpenAIFormat", [bodies[0], { preserveCacheControl: { nested: true } }]);
check("filterToOpenAIFormat", [{ messages: [msg("user", [{ type: "text", text: "a", cache_control: 1, signature: 2, other: 3 }])] }, { preserveCacheControl: "yes" }]);

console.log(`${pass} pass / ${fail} fail`);
if (fails.length) {
  for (const f of fails.slice(0, 10)) console.log("FAIL", f.fn, f.args, "\n got:", JSON.stringify(f.got).slice(0, 400), "\nwant:", JSON.stringify(f.want).slice(0, 400));
  process.exit(1);
}
