// Fuzz parity: rust index.cjs vs staged oracle.mjs on random inputs.
// args: [model, body, stream, credentials, entropy]
//   body = Claude Messages API shape; entropy = {now} only.
import assert from "node:assert/strict";
import { appendFileSync } from "node:fs";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const N = 20000;
let seed = 0x51f15e;
function rnd() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0; }
function pick(a) { return a[rnd() % a.length]; }

const roles = ["user", "assistant", "system", "tool", "developer", "", 5, null];
const blockTypes = ["text", "image", "tool_use", "tool_result", "thinking", "weird", 5, null, undefined];
const scalars = [null, undefined, true, false, 0, 1, -1, 1.5, NaN, Infinity, "", "s", "text", "call_1", "a\nb", "hi", "{}", 10n, {}, []];
const efforts = ["low", "high", "max", "", 5, null, undefined];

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
  const keys = ["role", "content", "type", "text", "source", "media_type", "data", "tool_use_id", "input", "id", "name", "cache_control", "messages", "system", "tools", "tool_choice", "max_tokens", "temperature", "top_p", "thinking", "budget_tokens", "signature", "reasoning", "reasoning_effort", "output_config", "effort", "metadata", "user_id", "session_id", "prompt_cache_key", "conversation_id", "is_error", "status", "stream", "model", "service_tier", "stop", "n", "seed", "user", "parallel_tool_calls", "presence_penalty", "frequency_penalty"];
  const n = rnd() % 5;
  for (let i = 0; i < n; i++) o[pick(keys)] = rv(depth - 1);
  return o;
}

function imageSource() {
  const r = rnd() % 4;
  if (r === 0) return { type: "base64", media_type: pick(["image/png", "image/jpeg", "image/webp", 5, null, ""]), data: pick(scalars) };
  if (r === 1) return pick([null, 5, "s", { type: "url", url: pick(scalars) }, { type: "base64" }]);
  return rv(1);
}

function block() {
  const t = pick(blockTypes);
  const b = { type: t };
  switch (t) {
    case "text":
      b.text = pick(scalars);
      if (rnd() % 3 === 0) b.cache_control = pick([{ type: "ephemeral" }, 1, null, "x"]);
      break;
    case "image":
      b.source = imageSource();
      break;
    case "tool_use":
      b.id = pick(scalars); b.name = pick(scalars); b.input = rnd() % 3 ? rv(2) : pick([null, {}, { a: 1 }, "s", 5]);
      break;
    case "tool_result":
      b.tool_use_id = pick(scalars);
      b.content = rnd() % 3 === 0 ? pick(["done", "", 42, null, { a: 1 }])
        : Array.from({ length: rnd() % 4 }, () => blockInner());
      if (rnd() % 3 === 0) b.is_error = pick([true, false, "error", null]);
      break;
    case "thinking":
      b.thinking = pick(scalars); b.signature = pick(scalars);
      break;
    default:
      if (rnd() % 2) b.text = pick(scalars);
  }
  return b;
}
function blockInner() {
  const t = pick(["text", "image", "other", 5, null]);
  const b = { type: t };
  if (t === "text") b.text = pick(scalars);
  if (t === "image") b.source = imageSource();
  return b;
}

function msg() {
  const m = {};
  if (rnd() % 4) m.role = pick(roles);
  const r = rnd() % 10;
  if (r < 4) m.content = pick(["hi", "", "sys text", pick(scalars)]);
  else if (r < 8) {
    m.content = Array.from({ length: rnd() % 5 }, () => block());
  } else m.content = rv(2);
  return m;
}

function systemVal() {
  const r = rnd() % 10;
  if (r < 4) return pick(["sys", "", "<thinking_mode>enabled</thinking_mode>", pick(scalars)]);
  if (r < 8) {
    return Array.from({ length: rnd() % 4 }, () => {
      const s = {};
      if (rnd() % 4) s.text = pick(scalars);
      if (rnd() % 3 === 0) s.cache_control = pick([{ type: "ephemeral" }, 1, null]);
      return s;
    });
  }
  return rv(2);
}

function toolDef() {
  const t = {};
  if (rnd() % 4) t.name = pick(scalars);
  if (rnd() % 4) t.description = pick(scalars);
  if (rnd() % 4) t.input_schema = rv(2);
  if (rnd() % 5) t.type = pick(["custom", "function", null, 5]);
  if (rnd() % 6) t.cache_control = pick([{ type: "ephemeral" }, 1, null]);
  return t;
}

function body() {
  const b = {};
  const r = rnd() % 10;
  if (r < 7) {
    const n = rnd() % 5, ms = [];
    for (let i = 0; i < n; i++) ms.push(rnd() % 8 === 0 ? rv(2) : msg());
    b.messages = rnd() % 12 === 0 ? pick(["abc", 5, { length: rnd() % 3 }, null, rv(1)]) : ms;
  } else {
    b.messages = pick([rv(2), "str", 7, null]);
  }
  if (rnd() % 3 === 0) b.system = systemVal();
  if (rnd() % 4 === 0) b.max_tokens = pick([0, 1, 100, 31999, 32000, 40000, 64000, 64001, 70000, "50", true, null, 10n, rv(1)]);
  if (rnd() % 3 === 0) b.temperature = pick(scalars);
  if (rnd() % 4 === 0) b.top_p = pick(scalars);
  if (rnd() % 5 === 0) b.thinking = pick([{ type: "enabled", budget_tokens: pick([0, 1000, 50000, "x", null]) }, { type: "disabled" }, null, 5, "s"]);
  if (rnd() % 4 === 0) b.tools = pick([[], [toolDef(), rv(1)], "x", rv(2), [null, 5, {}]]);
  if (rnd() % 4 === 0) b.tool_choice = pick(["auto", "none", "any", "", { type: pick(["auto", "any", "tool", "other", 5]), name: pick(scalars) }, 5, null]);
  if (rnd() % 5 === 0) b.reasoning_effort = pick(efforts);
  if (rnd() % 5 === 0) b.output_config = pick([{ effort: pick(efforts) }, null, 5, "s"]);
  if (rnd() % 5 === 0) b.reasoning = pick([{ effort: pick(efforts), other: rv(1) }, "str", 5, null]);
  if (rnd() % 8 === 0) b.metadata = pick([{ user_id: pick(scalars) }, rv(1), null]);
  for (const k of ["session_id", "prompt_cache_key", "conversation_id"]) {
    if (rnd() % 10 === 0) b[k] = pick([`sess-b-${rnd() % 50}`, pick(scalars), 5, null]);
  }
  for (const k of ["stream", "model", "service_tier", "stop", "n", "seed", "user", "parallel_tool_calls", "presence_penalty", "frequency_penalty"]) {
    if (rnd() % 8 === 0) b[k] = rv(2);
  }
  return b;
}

// NOTE: scope "kiro" falls back to a RANDOM conversationId when no session
// hint exists — nondeterministic across processes, so credentials always
// carry a usable session hint (body session keys above are deterministic too,
// but headers win when both exist; the guarantee below keeps a fallback).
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
  // else a fresh x-session-id (random fallback is untestable).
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
    now: pick([1767225600000, 1700000000000, 0, -1, 8.64e15, 8.64e15 + 1, "bad", null, undefined, pick(scalars)]),
  };
}

// The binary wire cannot carry JS Maps: the Rust port emits index.cjs marker
// objects ({"$map": [[k,v]], ...}) literally while the oracle returns real
// Maps (payload._toolNameMap). Normalize both sides (plain objects only).
const single = (v, key) => {
  if (v === null || typeof v !== "object" || Array.isArray(v)) return false;
  const p = Object.getPrototypeOf(v);
  return (p === Object.prototype || p === null) && Object.keys(v).length === 1 && key in v;
};
const fromUnits = (units) => {
  let out = "";
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192));
  return out;
};
const revive = (v) => Array.isArray(v) ? v.map(revive)
  : single(v, "$undefined") ? undefined
  : single(v, "$utf16") ? fromUnits(v.$utf16)
  : single(v, "$num") ? Number(v.$num)
  : single(v, "$bigint") ? BigInt(v.$bigint)
  : single(v, "$date") ? new Date(v.$date)
  : single(v, "$bytes") ? Uint8Array.from(v.$bytes)
  : single(v, "$buffer") ? Buffer.from(v.$buffer)
  : single(v, "$map") ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
  : single(v, "$set") ? new Set(v.$set.map(revive))
  : (v !== null && typeof v === "object" && !Array.isArray(v)
      && (Object.getPrototypeOf(v) === Object.prototype || Object.getPrototypeOf(v) === null)
      ? Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)]))
      : v);
const norm = (v) => revive(v);

const FNS = ["claudeToKiroRequest"];
const MODELS = ["m", "claude-sonnet-4-5", "claude-opus-4-8", "claude-haiku-4-5", "claude-sonnet-4-5-agentic", "claude-opus-4-6-thinking", "gpt-5.6-sol", "gpt-5.6-terra", "auto", "deepseek-v3", "glm-5", "minimax-m2", "qwen3-coder", "kimi-k2", "m-agentic", "m-thinking", 5, null, undefined, "", "SONNET-4.5", "Claude-Opus-4-7-20260101"];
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
      // Both sides throwing counts; compare messages like parity-manual.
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
