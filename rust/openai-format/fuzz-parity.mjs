// Fuzz parity: random bodies through index.cjs vs the original openai.js.
import * as orig from "../../js/9router/open-sse/translator/formats/.openai.orig.js";
import * as adpJs from "../../js/9router/open-sse/translator/formats/openai.js";
import * as adpDirect from "./index.cjs";
const adp = { ...adpDirect, filterToOpenAIFormat: (...a) => adpJs.filterToOpenAIFormat(...a) };

let seed = 0x9E3779B9;
const rand = () => (seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296;
const ri = (n) => Math.floor(rand() * n);
const pick = (a) => a[ri(a.length)];

const SCALARS = [
  undefined, null, true, false, 0, -0, 1, -1, 1.5, NaN, Infinity,
  "", " ", "hi", "  pad  ", "\t\n", "日本語", "a".repeat(50),
  "thinking", "redacted_thinking", "text", "image_url", "image",
  "input_audio", "audio_url", "file", "tool_use", "tool_result",
  "developer", "system", "user", "assistant", "tool", "auto", "any",
  "function", "none", "\u00A0", "\u2003x\u2003",
];
const BLOCK_TYPES = [
  "text", "image_url", "image", "input_audio", "audio_url", "file",
  "tool_use", "tool_result", "thinking", "redacted_thinking", "mystery", "",
];

const rScalar = () => pick(SCALARS);
const rString = () => {
  const r = rand();
  if (r < 0.5) return pick(SCALARS.filter((s) => typeof s === "string"));
  if (r < 0.7) return String(ri(100));
  if (r < 0.8) return "x".repeat(ri(20));
  if (r < 0.9) return " ".repeat(ri(4)) + pick(["a", "", "b"]);
  return pick(["{}", "[]", "null", "true", "5", "\""]);
};

const rValue = (depth) => {
  const r = rand();
  if (depth > 3 || r < 0.45) return rScalar();
  if (r < 0.6) return rString();
  if (r < 0.7) return ri(2) ? rand() * 100 - 50 : ri(1000);
  if (r < 0.85) {
    const n = ri(4);
    return Array.from({ length: n }, () => rValue(depth + 1));
  }
  const o = {};
  const n = ri(4);
  for (let i = 0; i < n; i++) o[rString() || "k" + i] = rValue(depth + 1);
  return o;
};

const rBlock = () => {
  const b = {};
  if (rand() < 0.9) b.type = pick(BLOCK_TYPES);
  const n = ri(4);
  for (let i = 0; i < n; i++) {
    const k = pick(["text", "signature", "cache_control", "thinking", "data",
      "image_url", "source", "tool_use_id", "content", "name", "id", "extra"]);
    b[k] = rValue(2);
  }
  return b;
};

const rMessage = () => {
  const m = {};
  if (rand() < 0.9) m.role = pick(["developer", "system", "user", "assistant", "tool", "other", ""]);
  const r = rand();
  if (r < 0.4) m.content = rString();
  else if (r < 0.75) m.content = Array.from({ length: ri(4) }, rBlock);
  else m.content = rValue(2);
  if (rand() < 0.3) m.tool_calls = rand() < 0.5 ? [{ id: "x", type: "function" }] : rValue(1);
  if (rand() < 0.2) m.extra = rValue(2);
  return m;
};

const rTool = () => {
  const t = {};
  const r = rand();
  if (r < 0.3) { t.type = "function"; t.function = { name: rString() || "f", parameters: rValue(1) }; }
  else if (r < 0.55) {
    if (rand() < 0.8) t.name = pick(["tool", "f", "", 5, null, undefined]);
    if (rand() < 0.7) t.description = rValue(1);
    if (rand() < 0.7) t.input_schema = rValue(2);
  } else if (r < 0.75) {
    t.functionDeclarations = Array.from({ length: ri(3) }, () => ({
      name: rString() || "fd", description: rValue(1), parameters: rValue(1),
    }));
  } else {
    const n = ri(3);
    for (let i = 0; i < n; i++) t[rString() || "k" + i] = rValue(2);
  }
  return t;
};

const rToolChoice = () => {
  const r = rand();
  if (r < 0.3) return pick(["auto", "none", "required", "any", "tool", ""]);
  if (r < 0.8) {
    const t = {};
    if (rand() < 0.9) t.type = pick(["auto", "any", "tool", "function", "none", ""]);
    if (rand() < 0.7) t.name = pick(["f", "tool", "", 5, null]);
    if (rand() < 0.3) t.function = { name: "f" };
    return t;
  }
  return rValue(1);
};

const rOpts = () => {
  const r = rand();
  if (r < 0.3) return undefined;
  if (r < 0.5) return pick([null, {}, [], "x", 5, true]);
  const o = {};
  if (rand() < 0.8) o.preserveCacheControl = pick([true, false, 1, "", null, undefined, {}, []]);
  if (rand() < 0.3) o.extra = rValue(1);
  return o;
};

const rBody = () => {
  const r = rand();
  if (r < 0.05) return rScalar();
  if (r < 0.1) return Array.from({ length: ri(3) }, rMessage);
  const b = {};
  const mr = rand();
  if (mr < 0.75) b.messages = Array.from({ length: ri(5) }, rMessage);
  else b.messages = pick([null, undefined, "x", {}, 0, "", true, 5]);
  if (rand() < 0.5) {
    const tr = rand();
    if (tr < 0.6) b.tools = Array.from({ length: ri(4) }, rTool);
    else b.tools = pick([[], null, "x", {}, 0, true]);
  }
  if (rand() < 0.5) b.tool_choice = rToolChoice();
  if (rand() < 0.3) b.model = pick(["gpt-4", "claude", "", 5]);
  if (rand() < 0.2) b.extra = rValue(2);
  return b;
};

const clone = (v) => {
  try { return structuredClone(v); } catch { return v; }
};
const call = (m, args) => {
  try { return { ok: true, v: m.filterToOpenAIFormat(clone(args[0]), clone(args[1])) }; }
  catch (e) { return { ok: false, e: String(e && e.message || e) }; }
};

let pass = 0, fail = 0;
const N = 20000;
const fails = [];
for (let i = 0; i < N; i++) {
  const body = rBody();
  const opts = rOpts();
  const args = opts === undefined && rand() < 0.5 ? [body] : [body, opts];
  const a = call(adp, args);
  const o = call(orig, args.map(clone));
  let same;
  if (a.ok !== o.ok) same = false;
  else if (!a.ok) same = a.e.split(":")[0] === o.e.split(":")[0];
  else {
    try {
      const { deepStrictEqual } = await import("node:assert/strict");
      deepStrictEqual(a.v, o.v); same = true;
    } catch { same = false; }
  }
  if (same) pass++;
  else {
    fail++;
    if (fails.length < 8) fails.push({ args: JSON.stringify(args)?.slice(0, 400), got: a, want: o });
  }
}
console.log(`${pass}/${N} pass, ${fail} fail`);
for (const f of fails) console.log("FAIL", f.args, "\n got:", JSON.stringify(f.got).slice(0, 300), "\nwant:", JSON.stringify(f.want).slice(0, 300));
process.exit(fail ? 1 : 0);
