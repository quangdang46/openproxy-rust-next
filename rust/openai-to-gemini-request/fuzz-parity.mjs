// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
// args: [model, body, stream, credentials, entropy]
// Constraints (documented in oracle.mjs header):
//   - openaiToAntigravityRequest credentials MUST carry a
//     toNumericSessionId-accepted _clientSessionId, else the real
//     session-manager deriveSessionId (randomUUID+Date.now) makes the case
//     inherently nondeterministic.
//   - entropy.thoughtSigs is left empty: the oracle's signature store is
//     module-level and accumulates across calls in-process, while the Rust
//     port scopes seeds per call — seeded ids could leak between iterations.
//   - entropy.maxOutput is filled from real capabilities for AG calls so the
//     claude path's env matches the oracle's rustEnv(model).
import assert from "node:assert/strict";
import { createRequire } from "node:module";
import { getCapabilitiesForModel } from "../../js/9router/open-sse/providers/capabilities.js";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
const NOW = 1767225600000;
const UUIDS = [
  "11111111-2222-4333-8444-555555555555", "aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee",
  "01234567-89ab-4cde-8f01-23456789abcd", "fedcba98-7654-4210-8fed-cba987654321",
  "99999999-8888-4777-8666-555544443333", "12345678-1234-4234-8234-123456789012",
  "abcdef01-2345-4678-89ab-cdef01234567", "0f1e2d3c-4b5a-4978-8a9b-0c1d2e3f4a5b",
];
const RANDS = [0.1, 0.9, 0.5, 0.3, 0.7, 0.2, 0.8, 0.4, 0.6, 0.25, 0.75, 0.05, 0.99, 0.01];
const maxOutputFor = (m) => {
  try { return getCapabilitiesForModel(null, m)?.maxOutput; } catch { return undefined; }
};
const ent = (model) => ({ now: NOW, uuids: [...UUIDS], rands: [...RANDS], thoughtSigs: {}, maxOutput: maxOutputFor(model) });

let seed = 0x9e3779b9;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) {
  const v = a[rnd() % a.length];
  // Deep-clone object/array scalars: the pool shares single {} / [] instances
  // across iterations, and any in-place mutation by either side would leak
  // state between cases (real request bodies are always fresh JSON).
  return v !== null && typeof v === "object" ? JSON.parse(JSON.stringify(v)) : v;
}

const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "a\nb", "http://x/y.png", "data:image/png;base64,QUJD", "data:application/pdf;base64,JVBERi0=", {}, []];
const roles = ["user", "assistant", "system", "developer", "tool", "", 5, null, undefined];
const partTypes = ["text", "image_url", "image", "file", "input_audio", "tool_result", "tool_use", "thinking", "weird", null, 5];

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
  const keys = ["role", "content", "type", "text", "name", "id", "tool_call_id", "tool_use_id", "tool_calls", "tools", "function", "arguments", "input", "output", "image_url", "url", "source", "file", "file_data", "mimeType", "media_type", "data", "parameters", "input_schema", "description", "thinking", "signature", "cache_control", "status", "is_error", "strict", "format", "schema", "json_schema", "max_tokens", "max_completion_tokens", "temperature", "top_p", "top_k", "tool_choice", "response_format", "messages", "stream", "model", "reasoning", "reasoning_content", "reasoning_effort", "service_tier", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata"];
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
  if (rnd() % 4) p.file = pick([{ file_data: pick(scalars) }, pick(scalars), null, {}]);
  if (rnd() % 4) p.tool_use_id = pick(scalars);
  if (rnd() % 4) p.tool_call_id = pick(scalars);
  if (rnd() % 4) p.content = pick([rv(2), "txt", [{ type: "text", text: "x" }]]);
  if (rnd() % 4) p.name = pick(scalars);
  if (rnd() % 4) p.id = pick(scalars);
  if (rnd() % 4) p.input = rv(2);
  if (rnd() % 4) p.is_error = pick([true, false, "error", null]);
  if (rnd() % 4) p.status = pick(["error", "ok", 5, null]);
  if (rnd() % 4) p.thinking = pick(scalars);
  if (rnd() % 4) p.signature = pick(scalars);
  if (rnd() % 4) p.cache_control = rv(1);
  return p;
}

function toolCall() {
  const t = {};
  if (rnd() % 4) t.type = pick(["function", "other", null, 5]);
  if (rnd() % 3) t.id = pick(scalars);
  if (rnd() % 3) t.function = pick([{ name: pick(scalars), arguments: pick(scalars) }, pick(scalars), null]);
  if (rnd() % 5) t.name = pick(scalars);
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
  if (rnd() % 4) t.format = rv(2);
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
  if (rnd() % 4) b.tool_choice = pick(["auto", "required", "none", "bogus", rv(2), null]);
  if (rnd() % 4) b.response_format = pick([{ type: "json_object" }, { type: "json_schema", json_schema: { schema: rv(2) } }, { type: "text" }, rv(2), null]);
  if (rnd() % 4) b.thinking = pick([{ type: "enabled", budget_tokens: pick([100, 32000, 999999, "x", -1]) }, rv(2), null]);
  for (const k of ["max_tokens", "max_completion_tokens", "temperature", "top_p", "top_k", "model", "stream", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata", "reasoning", "reasoning_content", "reasoning_effort", "service_tier"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

// credentials pools — AG pool always yields a deterministic sessionId
const CREDS_ANY = [null, undefined, {}, "str", 42, { projectId: "p" }, { projectId: "", _clientSessionId: "777" }, { _clientSessionId: "sess-abc" }, { _clientSessionId: 123 }, { _clientSessionId: "   " }, { projectId: { x: 1 }, _clientSessionId: "-9" }, { _clientSessionId: "sess-abc-999", projectId: "p", email: "e@x", connectionId: "c" }];
const CREDS_AG = [
  { projectId: "p", _clientSessionId: "777" },
  { _clientSessionId: "sess-abc-999" },
  { _clientSessionId: "12345" },
  { _clientSessionId: "-42" },
  { projectId: 0, _clientSessionId: "x" },
  { projectId: { n: 1 }, _clientSessionId: " padded " },
];
const MODELS = ["gemini-2.5-pro", "gemini-2.5-cli", "gemini-3-pro", "gemini-4", "claude-sonnet-4-5", "claude-opus-4-1", "CLAUDE-x", "my-claude-wrapper", "m", 5, null, undefined, "", "claude"];
const FNS = ["openaiToGeminiRequest", "openaiToGeminiCLIRequest", "openaiToAntigravityRequest"];

let pass = 0, fail = 0;
const t0 = Date.now();
// Canonicalize to what the JSON wire can represent: JS's cleanJSONSchema
// addPlaceholders writes type/properties/required as OWN PROPS on empty
// arrays (Object.keys([])===0), which JSON.stringify drops — the Rust port
// emits a plain []. Strip non-index array props before comparing.
function canon(v) {
  if (Array.isArray(v)) return v.map(canon);
  if (v !== null && typeof v === "object") {
    const o = {};
    for (const [k, x] of Object.entries(v)) o[k] = canon(x);
    return o;
  }
  return v;
}

// Live first-difference locator (sees undefined/NaN/-0 that JSON hides).
function firstDiff(a, b, path) {
  if (Object.is(a, b)) return null;
  if (typeof a !== typeof b) return `${path}: typeof ${typeof a} vs ${typeof b}`;
  if (a === null || b === null || typeof a !== "object") {
    return `${path}: ${String(a)} vs ${String(b)}`;
  }
  if (Array.isArray(a) !== Array.isArray(b)) return `${path}: array-vs-object`;
  const ka = Object.keys(a), kb = Object.keys(b);
  for (const k of new Set([...ka, ...kb])) {
    const inA = Object.prototype.hasOwnProperty.call(a, k);
    const inB = Object.prototype.hasOwnProperty.call(b, k);
    if (!inA) return `${path}.${k}: missing in got (want ${JSON.stringify(b[k])?.slice(0, 120)})`;
    if (!inB) return `${path}.${k}: extra in got (${JSON.stringify(a[k])?.slice(0, 120)})`;
    const d = firstDiff(a[k], b[k], `${path}.${k}`);
    if (d) return d;
  }
  return null;
}
for (let i = 0; i < N; i++) {
  const fn = pick(FNS);
  const model = pick(MODELS);
  const args = [
    model,
    pick([body(), rv(3), null, "str", 5, [], "abc"]),
    pick([true, false, undefined, 0, "s", null]),
    fn === "openaiToAntigravityRequest" ? pick(CREDS_AG) : pick(CREDS_ANY),
    ent(model),
  ];
  // Pre-call lossless snapshot: oracle may mutate shared input objects
  // mid-call (JS aliasing), which a post-call dump would mask.
  let snap = null;
  try { snap = (await import("node:v8")).serialize({ fn, args }); } catch {}
  let got, want, gerr, werr;
  try { got = rust[fn](...args); } catch (e) { gerr = e; }
  try { want = oracle[fn](...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(canon(got), canon(want));
    }
    pass++;
  } catch (e) {
    if (fail < 5) {
      const fd = (gerr || werr)
        ? `ERR got=${String(gerr?.message ?? gerr)} want=${String(werr?.message ?? werr)}`
        : firstDiff(canon(got), canon(want), "$");
      console.log("FAIL", fn, "iter", i, "diff:", fd);
      console.log("  args:", JSON.stringify(args, (k, v) => v === undefined ? "__UNDEF__" : typeof v === "number" && !Number.isFinite(v) ? "__" + v + "__" : v)?.slice(0, 600));
      try {
        const wt = want?.request?.tools?.[0]?.functionDeclarations?.[0]?.parameters?.temperature;
        const gt = got?.request?.tools?.[0]?.functionDeclarations?.[0]?.parameters?.temperature;
        console.log("  live want.temp:", typeof wt, Array.isArray(wt), JSON.stringify(wt)?.slice(0, 200), "keys:", wt && typeof wt === "object" ? Object.keys(wt) : "-");
        console.log("  live got .temp:", typeof gt, Array.isArray(gt), JSON.stringify(gt)?.slice(0, 200), "keys:", gt && typeof gt === "object" ? Object.keys(gt) : "-");
      } catch {}
      try {
        const v8 = await import("node:v8");
        const { writeFileSync } = await import("node:fs");
        writeFileSync(`fail-${i}.bin`, snap);
        writeFileSync(`fail-${i}-out.bin`, v8.serialize({ got, want, gerr: String(gerr), werr: String(werr) }));
      } catch {}
    }
    fail++;
  }
  if ((i + 1) % 5000 === 0) console.log(`  ${i + 1}/${N} (${pass} pass, ${fail} fail, ${((Date.now() - t0) / 1000).toFixed(0)}s)`);
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
