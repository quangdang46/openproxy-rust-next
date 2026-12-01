// Parity: replay inputs.jsonl + curated combos vs the preserved original.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as orig from "../../js/9router/open-sse/translator/response/.cursor-to-openai.orig.js";
import * as adp from "./index.cjs";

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
// deepStrictEqual treats two Invalid Dates as different (NaN time);
// normalize Dates recursively so value-equality is what is compared.
const norm = (v) => v instanceof Date
  ? (Number.isNaN(v.getTime()) ? "[Invalid Date]" : `d:${v.getTime()}`)
  : Array.isArray(v) ? v.map(norm)
  : v !== null && typeof v === "object" && (Object.getPrototypeOf(v) === Object.prototype || Object.getPrototypeOf(v) === null)
    ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, norm(x)]))
    : v;
const valEq = (a, b) => {
  try { assert.deepStrictEqual(norm(a), norm(b)); return true; }
  catch { return false; }
};


let pass = 0, fail = 0;
const fails = [];
const check = (fn, args) => {
  const rargs = revArgs(args);
  let a, o;
  try { a = { ok: true, v: adp[fn](...rargs) }; }
  catch (e) { a = { ok: false, e: String(e && e.message || e) }; }
  try { o = { ok: true, v: orig[fn](...rargs) }; }
  catch (e) { o = { ok: false, e: String(e && e.message || e) }; }
  let same;
  if (a.ok !== o.ok) same = false;
  else if (!a.ok) same = a.e === o.e || a.e.split(":")[0] === o.e.split(":")[0];
  else {
    same = valEq(a.v, o.v);
  }
  if (same) pass++;
  else { fail++; fails.push({ fn, args: JSON.stringify(args)?.slice(0, 300), got: a, want: o }); }
};

for (const line of readFileSync(new URL("./inputs.jsonl", import.meta.url), "utf8").trim().split("\n")) {
  const c = JSON.parse(line);
  check(c.fn, c.args);
}

const F = "cursorToOpenAIResponse";
const extra = [
  [],
  [{}],
  [null, null],
  [undefined, undefined],
  [{ object: "chat.completion.chunk", choices: [{ delta: {} }] }, { stream: true }],
  [{ object: "chat.completion", choices: [{ message: {} }] }],
  [{ object: "chat.completion.chunk", choices: null }],
  [{ object: "chat.completion.chunk", choices: 0 }],
  [{ object: "chat.completion.chunk", choices: "" }],
  [{ object: "chat.completion.chunk", choices: {} }],
  [{ object: "other", choices: [1] }],
  [{ object: "chat.completion.chunk", choices: [1], extra: { nested: [1, { a: 2 }] } }],
  [0, { state: "unused" }],
  ["", { state: "unused" }],
  [NaN],
  [new Date(0)],
  [new Date("invalid")],
  [100n],
  // Symbol/function args are wire-unencodable — the JS adapter delegates
  // them to .cursor-to-openai.orig.js (wireSafe); index.cjs alone rejects.
];
for (const args of extra) check(F, args);

// Getter-throwing chunk: revive() can't express it — call both sides raw.
{
  const throwing = { get object() { throw new Error("boom"); } };
  let a, o;
  try { a = { ok: true, v: adp.cursorToOpenAIResponse(throwing) }; }
  catch (e) { a = { ok: false, e: String(e && e.message || e) }; }
  try { o = { ok: true, v: orig.cursorToOpenAIResponse(throwing) }; }
  catch (e) { o = { ok: false, e: String(e && e.message || e) }; }
  const same = a.ok === o.ok && (a.ok ? valEq(a.v, o.v) : a.e.split(":")[0] === o.e.split(":")[0]);
  if (same) pass++; else { fail++; fails.push({ fn: F, args: "[getter-throw]", got: a, want: o }); }
}

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails.slice(0, 10)) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
