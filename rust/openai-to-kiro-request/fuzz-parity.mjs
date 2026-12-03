// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
// args: [model, body, stream, credentials, entropy]
import assert from "node:assert/strict";
import { appendFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
let seed = 0x9e3779b9;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "a\nb", "http://x/y.png", "https://x/y.png", "data:image/png;base64,QUJD", "data:application/pdf;base64,JVBERi0=", "data:image/jpeg;base64,", {}, []];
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
  const keys = ["role", "content", "type", "text", "name", "id", "tool_call_id", "tool_use_id", "tool_calls", "tools", "function", "arguments", "input", "output", "image_url", "url", "source", "file", "file_data", "mimeType", "media_type", "data", "parameters", "input_schema", "description", "thinking", "signature", "cache_control", "status", "is_error", "strict", "messages", "stream", "model", "reasoning", "reasoning_content", "reasoning_effort", "output_config", "service_tier", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata", "temperature", "top_p", "max_tokens", "system"];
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
  if (rnd() % 4) b.reasoning_effort = pick(["low", "medium", "high", "xhigh", "max", "none", "bogus", rv(1), null]);
  if (rnd() % 5) b.output_config = pick([{ effort: pick(scalars) }, rv(1), null]);
  if (rnd() % 6) b.thinking = pick([{ type: "enabled", budget_tokens: pick([100, 32000, 999999, "x", -1]) }, { type: "disabled" }, rv(1), null]);
  if (rnd() % 5) b.system = pick(["sys", "<thinking_mode>enabled</thinking_mode>", rv(1), null]);
  for (const k of ["max_tokens", "model", "stream", "stop", "n", "presence_penalty", "frequency_penalty", "seed", "user", "parallel_tool_calls", "metadata", "reasoning", "reasoning_content", "service_tier"]) {
    if (rnd() % 6 === 0) b[k] = rv(2);
  }
  return b;
}

// NOTE: scope "kiro" falls back to a RANDOM conversationId when no session
// hint exists (headers x-session-id/session-id/session_id/x-amp-thread-id,
// x-claude-code-session-id, body.prompt_cache_key/session_id/conversation_id)
// — nondeterministic across processes, so credentials always carry
// x-session-id here (uniquely per iteration for replay-store coverage).
function credentials(i) {
  const r = rnd() % 10;
  if (r === 0) return { rawHeaders: { "x-session-id": `sess-f-${i}` } };
  const c = { rawHeaders: { "x-session-id": `sess-f-${i}` } };
  if (rnd() % 3) c.connectionId = pick([`conn-${i % 97}`, "conn-x", pick(scalars), undefined]);
  if (rnd() % 3) {
    const h = c.rawHeaders;
    if (rnd() % 2) h["x-session-id"] = pick([`sess-x-${i}`, pick(scalars)]);
    if (rnd() % 4 === 0) h["anthropic-beta"] = pick(["interleaved-thinking-2025-05-14", "other", pick(scalars)]);
    if (rnd() % 6 === 0) c.rawHeaders = pick([h, pick(scalars), null]);
  }
  if (rnd() % 4 === 0) {
    const auth = pick(["api_key", "idc", "external_idp", "google", "github", "oauth", "", pick(scalars), undefined]);
    c.providerSpecificData = pick([
      { authMethod: auth },
      { authMethod: auth, profileArn: pick(["arn:x", "", pick(scalars), undefined]) },
      pick(scalars), null, {},
    ]);
  }
  // guarantee a deterministic conversationId: a usable session header,
  // else fall back to a fresh x-session-id (body.session_id is covered by
  // the manual suite; random fallback is untestable across processes).
  const SKEYS = ["x-session-id", "session-id", "session_id", "x-amp-thread-id", "x-claude-code-session-id"];
  const h = c.rawHeaders;
  const hasSess = h !== null && typeof h === "object" && !Array.isArray(h)
    && SKEYS.some((k) => typeof h[k] === "string" && h[k].length > 0);
  if (!hasSess) c.rawHeaders = { "x-session-id": `sess-f-${i}` };
  return c;
}

function entropy() {
  const r = rnd() % 10;
  if (r === 0) return pick([null, undefined, 5, "s", {}, []]);
  return {
    now: pick([1767225600000, 0, -1, 8.64e15, 8.64e15 + 1, "bad", null, undefined, pick(scalars)]),
    uuid: pick(["123e4567-e89b-42d3-a456-426614174000", "u", "", pick(scalars), undefined, null]),
  };
}

// The binary wire cannot carry JS Maps: the Rust port emits index.cjs marker
// objects ({"$map": [[k,v]], ...}) literally while the oracle returns real
// Maps. Normalize both sides (plain objects only) before comparing.
const isPlain = (v) => {
  if (v === null || typeof v !== "object" || Array.isArray(v)) return false;
  const p = Object.getPrototypeOf(v);
  return p === Object.prototype || p === null;
};
const single = (v, key) => isPlain(v) && Object.keys(v).length === 1 && key in v;
const revive = (v) => Array.isArray(v) ? v.map(revive)
  : isPlain(v)
    ? (single(v, "$undefined") ? undefined
      : single(v, "$num") ? Number(v.$num)
      : single(v, "$bigint") ? BigInt(v.$bigint)
      : single(v, "$date") ? new Date(v.$date)
      : single(v, "$map") ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : single(v, "$set") ? new Set(v.$set.map(revive))
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v;
const norm = (v) => revive(v);

const FNS = ["openaiToKiroRequest"];
const MODELS = ["m", "claude-sonnet-4-5", "claude-opus-4-8", "claude-haiku-4-5", "gpt-5.6-sol", "gpt-5.6-terra", "auto", "deepseek-v3", "glm-5", "minimax-m2", "qwen3-coder", "kimi-k2", "m-agentic", "m-thinking", "claude-sonnet-4-5-agentic-thinking", 5, null, undefined, "", "SONNET-4.5", "Claude-Opus-4-7-20260101"];
let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const fn = pick(FNS);
  const args = [
    pick(MODELS),
    pick([body(), rv(3), null, "str", 5, [], "abc", true]),
    pick([true, false, undefined, 0, "s", null]),
    credentials(i),
    entropy(),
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
