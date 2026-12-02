// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
// args: [model, body, stream, env] — env = {maxOutput}
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
let seed = 0x1f123bb5;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "a\nb", "http://x/y.png", "data:image/png;base64,QUJD", "data:application/pdf;base64,JVBERi0=", {}, []];
const roles = ["user", "assistant", "system", "developer", "tool", "", 5, null, undefined];
const partTypes = ["text", "image_url", "image", "file", "tool_result", "tool_use", "thinking", "input_audio", "weird", null, 5];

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
  const keys = ["role", "content", "type", "text", "name", "id", "tool_call_id", "tool_use_id", "tool_calls", "tools", "function", "arguments", "input", "output", "image_url", "url", "source", "file", "file_data", "mimeType", "media_type", "data", "parameters", "input_schema", "description", "thinking", "signature", "cache_control", "status", "is_error", "strict", "format", "schema", "json_schema", "max_tokens", "max_completion_tokens", "temperature", "top_p", "tool_choice", "response_format", "messages", "stream", "model", "reasoning", "reasoning_content", "reasoning_effort", "service_tier", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata"];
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
  if (rnd() % 4) t.type = pick(["function", "web_search_20250305", "custom", null, 5]);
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
  for (const k of ["max_tokens", "max_completion_tokens", "temperature", "top_p", "model", "stream", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata", "reasoning", "reasoning_effort", "service_tier"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

const FNS = ["openaiToClaudeRequest", "openaiToClaudeRequestForAntigravity"];
const ENVS = [{}, { maxOutput: undefined }, { maxOutput: 128000 }, { maxOutput: 4096 }, { maxOutput: null }, { maxOutput: "64000" }, { maxOutput: 0 }, null, undefined, 5, "x", rv ? {} : {}];
let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const fn = pick(FNS);
  const model = pick(["m", "claude-opus-4-8", "claude-sonnet-4-5", "gemini-2.5-pro", 5, null, undefined, ""]);
  const args = [model, pick([body(), rv(3), null, "str", 5, [], "abc"]), pick([true, false, undefined, 0, "s", null]), pick(ENVS)];
  let got, want, gerr, werr;
  try { got = rust[fn](...args); } catch (e) { gerr = e; }
  try { want = oracle[fn](...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr));
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (e) {
    if (fail < 10) {
      fail++;
      console.log("FAIL", fn, JSON.stringify(args).slice(0, 300));
      console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
      console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
    } else fail++;
  }
}
console.log(`fuzz: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
