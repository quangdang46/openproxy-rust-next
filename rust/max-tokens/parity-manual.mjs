// Parity: replay inputs.jsonl + curated combos vs the original maxTokens.js.
// adjustMaxTokens does not mutate `body` — no cloning needed.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import * as orig from "../../js/9router/open-sse/translator/formats/.maxTokens.orig.js";
import * as adp from "../../js/9router/open-sse/translator/formats/maxTokens.js";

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
    try { assert.deepStrictEqual(a.v, o.v); same = true; }
    catch (e) { same = false; if (fail < 3) console.log("DSE:", e.message.slice(0, 300)); }
  }
  if (same) pass++;
  else { fail++; fails.push({ fn, args: JSON.stringify(args)?.slice(0, 300), got: a, want: o }); }
};

// 1) recorded inputs
for (const line of readFileSync(new URL("./inputs.jsonl", import.meta.url), "utf8").trim().split("\n")) {
  const c = JSON.parse(line);
  check(c.fn, c.args);
}

// 2) curated extras — arg-count and ceiling edges
const F = "adjustMaxTokens";
const extra = [
  [],
  [{}],
  [{}, undefined],
  [{}, null],
  [null],
  [null, 100],
  [undefined],
  [undefined, undefined],
  [{ max_tokens: 1 }, 2],
  [{ max_tokens: 1 }, "2"],
  [{ max_tokens: "1" }, 2],
  [{ max_tokens: true }, false],
  [{ max_tokens: [] }, []],
  [{ max_tokens: [10] }, [5]],
  [{ max_tokens: { valueOf: () => 5 } }],
  [{ max_tokens: new Date(0) }],
  [{ max_tokens: new Date("invalid") }],
  [{ max_tokens: 100n }],
  [{ max_tokens: 100n }, 200n],
  [{ max_tokens: 100, thinking: { budget_tokens: 50n } }],
  [{ max_tokens: 100, thinking: { budget_tokens: 5000n } }],
  [{ max_tokens: "50", thinking: { budget_tokens: "40" } }],
  [{ max_tokens: "b", thinking: { budget_tokens: "a" } }],
  [{ max_tokens: "10", thinking: { budget_tokens: "9" } }],
  [{ max_tokens: 10, thinking: { budget_tokens: "9" } }],
  [{ max_tokens: "x", tools: [1], thinking: { budget_tokens: {} } }, "y"],
  [{ max_tokens: new Uint8Array([53]) }],       // "5"
  [{ max_tokens: Buffer.from("50") }],          // "50"
  [{ max_tokens: new Map() }],
  [{ max_tokens: new Set([1]) }],
  [{ thinking: { budget_tokens: new Uint8Array([53]) } , max_tokens: 10 }],
  [{ thinking: { budget_tokens: Buffer.from("5000") }, max_tokens: 10 }],
  [{ max_tokens: 100 }, new Date(0)],
  [{ max_tokens: 100 }, new Map()],
  [{ max_tokens: 100 }, 64000n],
];
for (const args of extra) check(F, args);

console.log(`parity-manual: ${pass} pass, ${fail} fail`);
for (const f of fails.slice(0, 10)) console.log(JSON.stringify(f));
process.exit(fail ? 1 : 0);
