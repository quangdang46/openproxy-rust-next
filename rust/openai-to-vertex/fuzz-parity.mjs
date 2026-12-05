// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
// args: [model, body, stream, credentials, entropy]
//   entropy = { now, uuids[], rands[], thoughtSigs{}, maxOutput }
//   (openai-to-gemini-request contract — vertex delegates to the gemini port)
import assert from "node:assert/strict";
import { appendFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");
const { getCapabilitiesForModel } = await import(
  "../../js/9router/open-sse/providers/capabilities.js"
);

const N = 20000;
let seed = 0x9e3779b9;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "hi", "https://x/y.png", "data:image/png;base64,QUJD", {}, []];
const roles = ["user", "assistant", "system", "developer", "tool", "", 5, null, undefined];
const partTypes = ["text", "image_url", "image", "tool_result", "tool_use", "file", "weird", null, 5];

function rv(depth) {
  if (depth <= 0) return pick(scalars);
  const r = rnd() % 10;
  if (r < 3) return pick(scalars);
  if (r < 6) {
    const n = rnd() % 4, a = [];
    for (let i = 0; i < n; i++) a.push(rv(depth - 1));
    return a;
  }
  const o = {};
  const keys = ["role", "content", "type", "text", "name", "id", "tool_call_id", "tool_use_id", "tool_calls", "tools", "function", "arguments", "input", "output", "image_url", "url", "source", "file", "file_data", "mimeType", "media_type", "data", "parameters", "input_schema", "description", "thinking", "signature", "cache_control", "status", "is_error", "strict", "messages", "stream", "model", "reasoning", "reasoning_content", "reasoning_effort", "output_config", "service_tier", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata", "temperature", "top_p", "max_tokens", "max_completion_tokens", "system", "response_format", "modalities"];
  const n = rnd() % 6;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function contentPart() {
  const p = {};
  if (rnd() % 4) p.type = pick(partTypes);
  if (rnd() % 3) p.text = pick(scalars);
  if (rnd() % 3) p.image_url = pick([{ url: pick(scalars) }, pick(scalars), null, {}]);
  if (rnd() % 4) p.source = pick([{ type: "base64", media_type: "image/png", data: "QUJD" }, pick(scalars), null]);
  if (rnd() % 4) p.tool_use_id = pick(scalars);
  if (rnd() % 4) p.tool_call_id = pick(scalars);
  if (rnd() % 4) p.content = pick([rv(2), "txt", [{ type: "text", text: "x" }]]);
  if (rnd() % 4) p.name = pick(scalars);
  if (rnd() % 4) p.id = pick(scalars);
  if (rnd() % 4) p.input = rv(2);
  if (rnd() % 4) p.is_error = pick([true, false, "error", null]);
  if (rnd() % 4) p.status = pick(["error", "ok", 5, null]);
  return p;
}

function toolCall() {
  const t = {};
  if (rnd() % 4) t.type = pick(["function", "other", null, 5]);
  if (rnd() % 3) t.id = pick(scalars);
  if (rnd() % 3) t.function = pick([{ name: pick(scalars), arguments: pick(scalars) }, pick(scalars), null]);
  if (rnd() % 5) t.name = pick(scalars);
  if (rnd() % 5) t.input = rv(2);
  return t;
}

function toolDef() {
  const t = {};
  if (rnd() % 4) t.type = pick(["function", "custom", null, 5]);
  if (rnd() % 3) t.name = pick(scalars);
  if (rnd() % 3) t.function = pick([{ name: pick(scalars), description: pick(scalars), parameters: rv(2), input_schema: rv(2), strict: pick(scalars) }, pick(scalars), null]);
  if (rnd() % 4) t.description = pick(scalars);
  if (rnd() % 4) t.parameters = rv(2);
  if (rnd() % 4) t.input_schema = rv(2);
  if (rnd() % 4) t.strict = pick(scalars);
  return t;
}

function message() {
  const m = {};
  if (rnd() % 4) m.role = pick(roles);
  const r = rnd() % 10;
  if (r < 4) m.content = pick(["hi", "", rv(2), null, undefined]);
  else if (r < 8) {
    const n = rnd() % 5, parts = [];
    for (let i = 0; i < n; i++) parts.push(rnd() % 8 === 0 ? rv(2) : contentPart());
    m.content = parts;
  } else m.content = rv(2);
  if (rnd() % 5 === 0) m.tool_calls = rnd() % 3 ? [toolCall(), toolCall()] : rv(2);
  if (rnd() % 4) m.tool_call_id = pick(scalars);
  if (rnd() % 5) m.name = pick(scalars);
  if (rnd() % 6) m.is_error = pick([true, false, "e", null]);
  if (rnd() % 6) m.status = pick(["error", "ok", 5]);
  if (rnd() % 6) m.reasoning_content = pick(scalars);
  return m;
}

function body() {
  const b = {};
  const r = rnd() % 10;
  if (r < 7) {
    const n = rnd() % 7, ms = [];
    for (let i = 0; i < n; i++) ms.push(rnd() % 8 === 0 ? rv(2) : message());
    b.messages = ms;
  } else {
    b.messages = pick([rv(2), "str", 7, null, [], "x"]);
  }
  if (rnd() % 4) b.tools = rnd() % 2 ? [toolDef(), rv(2)] : rv(1);
  if (rnd() % 4) b.temperature = pick(scalars);
  if (rnd() % 4) b.top_p = pick(scalars);
  if (rnd() % 4) b.max_tokens = pick(scalars);
  if (rnd() % 4) b.max_completion_tokens = pick(scalars);
  if (rnd() % 4) b.reasoning_effort = pick(["low", "medium", "high", "xhigh", "max", "none", "bogus", rv(1), null]);
  if (rnd() % 5) b.response_format = pick([{ type: "json_object" }, { type: "text" }, rv(1), null]);
  if (rnd() % 5) b.modalities = pick([["text"], ["text", "image"], rv(1), null]);
  for (const k of ["model", "stream", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata", "reasoning", "reasoning_content", "service_tier", "system"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

// credentials feed the gemini path (projectId/sessionId derivation); entropy
// uuids[] keep id generation deterministic — long queues so the real
// randomUUID fallback is never reached.
const UUID_POOL = Array.from({ length: 24 }, (_, i) =>
  `00000000-0000-4000-8000-${String(i).padStart(12, "0")}`);
function credentials(i) {
  const r = rnd() % 10;
  if (r === 0) return pick([null, undefined, 5, "s", [], "x"]);
  const c = {};
  if (rnd() % 3) c._clientSessionId = pick([`sess-${i % 89}`, "12345", "", pick(scalars)]);
  if (rnd() % 4) c.projectId = pick([`proj-${i % 53}`, "p", "", pick(scalars)]);
  if (rnd() % 4) c.apiKey = pick(["k", "", pick(scalars)]);
  if (rnd() % 5) c.connectionId = pick([`conn-${i % 97}`, "c", pick(scalars), undefined]);
  if (rnd() % 6) c.providerSpecificData = pick([rv(2), null, {}]);
  return c;
}

function maxOutputFor(model) {
  try {
    return getCapabilitiesForModel(null, model)?.maxOutput;
  } catch {
    return undefined;
  }
}

function entropy(model) {
  const r = rnd() % 10;
  if (r === 0) return pick([null, undefined, 5, "s", {}, []]);
  const uuids = rnd() % 3 === 0 ? UUID_POOL.slice(0, rnd() % UUID_POOL.length) : [...UUID_POOL];
  return {
    now: pick([1767225600000, 0, -1, "bad", null, undefined, pick(scalars)]),
    uuids,
    rands: Array.from({ length: 12 }, () => rnd() / 0xffffffff),
    thoughtSigs: rnd() % 4 === 0 ? { "7": "SIG", gs1: pick(scalars) } : {},
    maxOutput: typeof model === "string" && model.includes("claude")
      ? (rnd() % 3 === 0 ? maxOutputFor(model) : pick([undefined, 32000, 8192, "x", -1, rv(1)]))
      : (rnd() % 6 === 0 ? pick([undefined, 32000, "x"]) : undefined),
  };
}

// revive() marker normalization — same as sibling harnesses.
const isPlain = (v) => {
  if (v === null || typeof v !== "object" || Array.isArray(v)) return false;
  const p = Object.getPrototypeOf(v);
  return p === Object.prototype || p === null;
};
const single = (v, key) => isPlain(v) && Object.keys(v).length === 1 && key in v;
const fromUnits = (units) => {
  let out = "";
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192));
  return out;
};
const revive = (v) => Array.isArray(v) ? v.map(revive)
  : isPlain(v)
    ? (single(v, "$undefined") ? undefined
      : single(v, "$utf16") ? fromUnits(v.$utf16)
      : single(v, "$num") ? Number(v.$num)
      : single(v, "$bigint") ? BigInt(v.$bigint)
      : single(v, "$date") ? new Date(v.$date)
      : single(v, "$bytes") ? Uint8Array.from(v.$bytes)
      : single(v, "$buffer") ? Buffer.from(v.$buffer)
      : single(v, "$map") ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : single(v, "$set") ? new Set(v.$set.map(revive))
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v;
const norm = (v) => revive(v);

const FNS = ["openaiToVertexRequest"];
const MODELS = ["m", "gemini-2.5-pro", "gemini-3-pro", "gemini-2.0-flash", "claude-sonnet-4-5", "claude-opus-4-5", "gpt-5", "auto", 5, null, undefined, "", "GEMINI-2.5-PRO"];
let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const fn = pick(FNS);
  const model = pick(MODELS);
  const args = [
    model,
    pick([body(), rv(3), null, "str", 5, [], "abc", true]),
    pick([true, false, undefined, 0, "s", null]),
    credentials(i),
    entropy(model),
  ];
  let got, want, gerr, werr;
  try { got = rust[fn](...args); } catch (e) { gerr = e; }
  try { want = oracle[fn](...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(norm(got), norm(want));
    }
    pass++;
  } catch (e) {
    if (fail < 10) {
      fail++;
      console.log("FAIL", fn, JSON.stringify(args).slice(0, 300));
      console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
      console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
      appendFileSync(new URL("./fuzz-fails.jsonl", import.meta.url), JSON.stringify({ args, got: got ?? String(gerr), want: want ?? String(werr) }) + "\n");
    } else fail++;
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
