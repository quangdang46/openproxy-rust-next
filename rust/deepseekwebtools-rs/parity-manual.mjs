// Parity: adapter (Rust) vs .orig.js — same arg objects → same nonce (WeakMap identity).
import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
import * as orig from "../../js/9router/open-sse/translator/.deepseekWebTools.orig.js";
import * as adp from "../../js/9router/open-sse/translator/deepseekWebTools.js";

// Decode wire markers the same way index.cjs does, so orig sees the same
// JS values the Rust side decoded.
function dec(v) {
  if (Array.isArray(v)) return v.map(dec);
  if (v && typeof v === "object") {
    const k = Object.keys(v);
    if (k.length === 1) {
      if (v.$undefined === true) return undefined;
      if (typeof v.$num === "string") return v.$num === "-0" ? -0 : Number(v.$num);
      if (typeof v.$bigint === "string") return BigInt(v.$bigint);
      if (Array.isArray(v.$utf16)) return String.fromCharCode(...v.$utf16);
      if (Array.isArray(v.$bytes)) return new Uint8Array(v.$bytes);
      if (Array.isArray(v.$buffer)) return Buffer.from(v.$buffer);
      if (typeof v.$date === "string") return v.$date === "Invalid" ? new Date(NaN) : new Date(v.$date);
      if (Array.isArray(v.$map)) return new Map(v.$map.map(([a, b]) => [dec(a), dec(b)]));
      if (Array.isArray(v.$set)) return new Set(v.$set.map(dec));
    }
    const o = {};
    for (const [a, b] of Object.entries(v)) o[a] = dec(b);
    return o;
  }
  return v;
}

const FN = { serializeDeepSeekToolPrompt: "serializeDeepSeekToolPrompt", buildToolConversationPrompt: "buildToolConversationPrompt", parseDeepSeekToolCalls: "parseDeepSeekToolCalls" };
let pass = 0, fail = 0;
const inputs = readFileSync(new URL("./inputs.jsonl", import.meta.url), "utf8").trim().split("\n").map(JSON.parse);
for (const row of inputs) {
  const fn = FN[row.fn];
  if (!fn) continue;
  const args = row.args.map(dec);
  const call = (m) => {
    try { return { ok: true, v: m[fn](...args) }; }
    catch (e) { return { ok: false, e: e && e.message !== undefined ? e.message : String(e) }; }
  };
  const a = call(adp), o = call(orig);
  try {
    assert.equal(a.ok, o.ok, `threw mismatch adp=${JSON.stringify(a)} orig=${JSON.stringify(o)}`);
    if (a.ok) assert.deepStrictEqual(a.v, o.v);
    else assert.equal(a.e, o.e);
    pass++;
  } catch (e) {
    fail++;
    if (fail <= 20) console.log("FAIL", row.fn, JSON.stringify(row.args).slice(0, 140), "\n  ", String(e.message).slice(0, 300));
  }
}
console.log(`parity-manual: ${pass} pass / ${fail} fail`);
process.exit(fail ? 1 : 0);
