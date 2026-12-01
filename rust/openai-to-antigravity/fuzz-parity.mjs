// Fuzz parity: random chunks/states/entropy through index.cjs vs the
// preserved original. Date.now normalized (resp_<digits>).
import { openaiToAntigravityResponse as rustFn } from "./index.cjs";
import { openaiToAntigravityResponse as origFn } from "../../js/9router/open-sse/translator/response/.openai-to-antigravity.orig.js";

const NOW = 1700000000000;
let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 0x100000000;
const pick = (a) => a[Math.floor(rnd() * a.length)];

function canon(v, seen = new Set()) {
  if (v === undefined) return "«undef»";
  if (typeof v === "function") return "«fn»";
  if (typeof v === "bigint") return `«bigint:${v}»`;
  if (typeof v === "number") return Object.is(v, -0) ? "«-0»" : JSON.stringify(v);
  if (v === null || typeof v !== "object") return JSON.stringify(v);
  if (seen.has(v)) return "«cycle»";
  seen.add(v);
  let out;
  if (v instanceof Map) out = `Map{${[...v.entries()].map(([k, x]) => `${canon(k, seen)}=>${canon(x, seen)}`).sort().join(",")}}`;
  else if (v instanceof Set) out = `Set{${[...v].map((x) => canon(x, seen)).sort().join(",")}}`;
  else if (v instanceof Date) out = `Date(${v.getTime()})`;
  else if (Array.isArray(v)) out = `[${v.map((x) => (x === undefined || typeof x === "function" ? "null" : canon(x, seen))).join(",")}]`;
  else if (ArrayBuffer.isView(v)) out = `Bytes(${Array.from(v).join(",")})`;
  else out = `{${Object.keys(v).sort().filter((k) => v[k] !== undefined && typeof v[k] !== "function").map((k) => `${JSON.stringify(k)}:${canon(v[k], seen)}`).join(",")}}`;
  seen.delete(v);
  return out;
}
const norm = (s) => s.replace(/resp_\d+/g, "resp_T");
const eq = (a, b) => norm(canon(a)) === norm(canon(b));

const FR = ["stop", "length", "tool_calls", "content_filter", "weird", "toString", "__proto__", "constructor", null, 5, ""];
const SCALARS = [null, undefined, 0, 1, -1, "", "x", "hi", true, false, {}, [], [1], { a: 1 }, NaN, Infinity, -0];

function rv(depth = 0) {
  const r = rnd();
  if (depth > 3 || r < 0.35) return pick(SCALARS);
  if (r < 0.6) return Array.from({ length: Math.floor(rnd() * 4) }, () => rv(depth + 1));
  const o = {};
  const n = Math.floor(rnd() * 4);
  for (let i = 0; i < n; i++) o[pick(["a", "b", "content", "text", "index", "id", "name", "arguments", "function", "delta", "choices", "usage", "tool_calls", "finish_reason", "reasoning_content", "reasoning", "reasoning_details", "model", "0", "1"])] = rv(depth + 1);
  return o;
}

function genChunk() {
  const r = rnd();
  if (r < 0.08) return pick([null, 0, "", false, 5, "s", true]);
  const c = {};
  if (rnd() < 0.7) c.id = pick(["id1", "", "resp_x", 7, null]);
  if (rnd() < 0.7) c.model = pick(["m", "", "gpt-x", 3]);
  if (rnd() < 0.75) {
    c.choices = Array.from({ length: 1 + Math.floor(rnd() * 2) }, () => {
      const ch = {};
      if (rnd() < 0.8) {
        const d = {};
        if (rnd() < 0.5) d.content = pick(["txt", "", 5, null, ["a"], { x: 1 }]);
        if (rnd() < 0.3) d.reasoning_content = pick(["think", "", 9]);
        if (rnd() < 0.2) d.reasoning = pick(["r", ""]);
        if (rnd() < 0.2) d.reasoning_details = pick([[{ text: "d1" }, "s2", { content: "c3" }], "str", 5, null]);
        if (rnd() < 0.4) {
          d.tool_calls = pick([
            [{ index: pick([0, 1, 2, null, "0", 1.5, {}]), id: pick(["call_1", "", 7, null]), function: pick([{ name: pick(["f", "get_", 3, ""]), arguments: pick(['{"a":1}', "{}", "bad", "", 5, "1e999", "null", "[1,2]"]) }, null, 5, "s"]) }],
            "ab", {}, 5, [], null, "xy",
          ]);
        }
        ch.delta = pick([d, 5, "s", null, {}, [], true]);
      } else ch.delta = pick([5, "s", null]);
      if (rnd() < 0.6) ch.finish_reason = pick(FR);
      return ch;
    });
  } else if (rnd() < 0.5) c.choices = pick([[], {}, "ab", 5, null]);
  if (rnd() < 0.4) c.usage = pick([{ prompt_tokens: pick([1, 0, "x", null]), completion_tokens: pick([2, "", 0]), total_tokens: pick([3, null]), completion_tokens_details: { reasoning_tokens: pick([4, 0, "x"]) }, prompt_tokens_details: { cached_tokens: pick([2, ""]) } }, "str", 5, 0, null]);
  return c;
}

function genState() {
  const r = rnd();
  if (r < 0.1) return pick([null, 5, "s", true, []]);
  const s = {};
  if (rnd() < 0.3) s._toolCallAccum = pick([{ "0": { id: "i", name: "n", arguments: "{}" } }, { "1": { id: "x", name: "y", arguments: "bad" } }, 5, "s", {}, null]);
  if (rnd() < 0.3) s._responseId = pick(["preset", "", 7]);
  if (rnd() < 0.3) s._modelVersion = pick(["pm", ""]);
  if (rnd() < 0.3) s._usage = pick([{ prompt_tokens: 8, total_tokens: 9 }, "u", 0]);
  if (rnd() < 0.3) s.toolNameMap = pick([new Map([["f", "real"], ["get_", "g_real"]]), new Map(), {}, "s", null, 5]);
  if (rnd() < 0.2) s.other = rv(2);
  return s;
}

const N = parseInt(process.argv[2] || "20000", 10);
let pass = 0, fail = 0;
for (let i = 0; i < N; i++) {
  const chunk = genChunk();
  const state = genState();
  const chunkO = structuredClone(chunk ?? null);
  const stateO = structuredClone(state ?? null);
  const chunkR = structuredClone(chunk ?? null);
  const stateR = structuredClone(state ?? null);
  let got, want, gotErr = null, wantErr = null;
  try { const r = rustFn(chunkR, stateR, { now: NOW + (i % 97) }); got = { response: r.response, state: r.state }; }
  catch (e) { gotErr = e.message; }
  try { const resp = origFn(chunkO, stateO); want = { response: resp, state: stateO }; }
  catch (e) { wantErr = e.message; }
  const ok = gotErr !== null || wantErr !== null ? gotErr === wantErr : eq(got, want);
  if (ok) pass++;
  else {
    fail++;
    if (fail <= 8) {
      console.log("FAIL", JSON.stringify(chunk)?.slice(0, 220), "| state:", JSON.stringify(state)?.slice(0, 120));
      console.log("  want:", wantErr ?? norm(canon(want)).slice(0, 320));
      console.log("  got :", gotErr ?? norm(canon(got)).slice(0, 320));
    }
  }
}
console.log(`fuzz-parity: ${pass} pass / ${fail} fail`);
process.exit(fail ? 1 : 0);
