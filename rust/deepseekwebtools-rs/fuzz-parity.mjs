// Fuzz parity: random tool-call texts/args vs .orig.js.
import assert from "node:assert/strict";
import * as orig from "../../js/9router/open-sse/translator/.deepseekWebTools.orig.js";
import * as adp from "../../js/9router/open-sse/translator/deepseekWebTools.js";

let seed = 0x9e3779b9;
const rnd = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 2 ** 32;
const pick = (a) => a[Math.floor(rnd() * a.length)];
const ri = (n) => Math.floor(rnd() * n);

const NAMES = ["bash", "read", "write", "search_web", "get_weather", "x", "tool_call", "a.b-c+d"];
const MARKS = ["<tool>", "</tool>", "<tool_call>", "</tool_call>", "<tool:bash>", "</tool>",
  "<｜｜DSML｜｜ calls>", "</｜｜DSML｜｜ calls>", "<｜｜DSML｜｜ invoke name=\"bash\">", "</｜｜DSML｜｜ invoke>",
  "<｜｜DSML｜｜ parameter name=\"command\">", "</｜｜DSML｜｜ parameter>",
  "<|DSML|invoke name=\"bash\">", "</|DSML|invoke>", "<|DSML|parameter name=\"q\">", "</|DSML|parameter>",
  "<｜DSML｜invoke name=\"x\">", "</｜DSML｜invoke>", "<parameter name=\"a\">", "</parameter>",
  "<name>", "</name>", "<arguments>", "</arguments>", "<|tool_call_begin|>", "<|tool_call_end|>",
  "{\"name\":\"bash\",\"arguments\":{\"command\":\"ls\"}}", "This response is AI-generated, for reference only.",
  "```", "hello", " ", "\n", "\"", "'", "\\", "{", "}", "<", ">"];
const toolish = () => pick(MARKS);

function randText() {
  const n = ri(12);
  let s = "";
  for (let i = 0; i < n; i++) s += toolish();
  return s;
}
function randTools() {
  if (rnd() < 0.2) return pick([null, undefined, [], "x", 42]);
  const n = ri(4);
  const out = [];
  for (let i = 0; i < n; i++) {
    out.push({ type: "function", function: { name: pick(NAMES), description: rnd() < 0.5 ? "d" : undefined,
      parameters: rnd() < 0.3 ? undefined : { type: "object", properties: { command: { type: "string" }, q: { type: "string" }, path: { type: "number" } }, required: rnd() < 0.5 ? ["command"] : [] } } });
  }
  return out;
}
function randMessages() {
  if (rnd() < 0.15) return pick([null, undefined, "x", 42]);
  const n = ri(5), out = [];
  for (let i = 0; i < n; i++) {
    const role = pick(["system", "user", "assistant", "tool", "other"]);
    const m = { role };
    if (rnd() < 0.8) m.content = pick(["text", "", [ { type: "text", text: "hi" } ], null, 42, [{ type: "image" }, { type: "text", text: "x" }] ]);
    if (role === "assistant" && rnd() < 0.6) m.tool_calls = [{ id: "c" + ri(3), type: "function", function: { name: pick(NAMES), arguments: pick(['{"a":1}', "raw", 5, null]) } }];
    if (role === "tool") { m.tool_call_id = "c" + ri(3); m.name = pick(NAMES); }
    out.push(m);
  }
  return out;
}

const call = (m, fn, args) => { try { return { ok: true, v: m[fn](...args) }; } catch (e) { return { ok: false, e: String(e && e.message || e) }; } };
let pass = 0, fail = 0;
const N = 20000;
for (let i = 0; i < N; i++) {
  const kind = ri(3);
  let args;
  if (kind === 0) args = [randTools()];
  else if (kind === 1) args = [randMessages(), rnd() < 0.5 ? "SYS" : undefined];
  else args = [randText(), pick(["call", "seed", 7, undefined]), randTools()];
  const fn = kind === 0 ? "serializeDeepSeekToolPrompt" : kind === 1 ? "buildToolConversationPrompt" : "parseDeepSeekToolCalls";
  const a = call(adp, fn, args), o = call(orig, fn, args);
  try {
    assert.equal(a.ok, o.ok);
    if (a.ok) assert.deepStrictEqual(a.v, o.v); else assert.equal(a.e, o.e);
    pass++;
  } catch (e) {
    fail++;
    if (fail <= 15) console.log("FAIL", fn, JSON.stringify(args).slice(0, 200), "\n adp:", JSON.stringify(a).slice(0, 250), "\n org:", JSON.stringify(o).slice(0, 250));
  }
}
console.log(`fuzz-parity: ${pass} pass / ${fail} fail`);
process.exit(fail ? 1 : 0);
