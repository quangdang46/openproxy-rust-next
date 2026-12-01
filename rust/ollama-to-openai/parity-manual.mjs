// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

const E = { now: 1700000000000 };
let pass = 0, fail = 0;
const cases = [];
const resp = (c, s, e = E) => cases.push(["ollamaToOpenAIResponse", c, s, e]);
const body = (b, e = E) => cases.push(["ollamaBodyToOpenAI", b, e]);

resp(null, {}); resp(0, {}); resp("s", {}); resp([], {}); resp({}, {});
resp({ done: true }, {});
resp({ done: true, done_reason: "stop", prompt_eval_count: 10, eval_count: 5, prompt_eval_cached_count: 3 }, {});
resp({ done: true, done_reason: "length" }, {});
resp({ done: true, done_reason: "tool_calls" }, {});
resp({ done: true, done_reason: "tool_use" }, {});
resp({ done: true, done_reason: "max_tokens" }, {});
resp({ done: true, done_reason: "weird" }, {});
resp({ done: true }, { ollama: { id: "pre", created: 1, model: "pm" }, hadToolCalls: true });
resp({ done: 1, done_reason: "stop" }, {});
resp({ message: { role: "assistant", content: "hi" } }, {});
resp({ message: { content: "a", thinking: "t" } }, {});
resp({ message: { thinking: "only" } }, {});
resp({ message: {} }, {});
resp({ message: { content: 5, thinking: ["x"] } }, {});
resp({ message: { tool_calls: [{ function: { name: "f", arguments: { a: 1 } } }] } }, {});
resp({ message: { tool_calls: [{ id: "call_x", function: { index: 3, name: "g", arguments: '{"k":2}' } }] } }, {});
resp({ message: { tool_calls: [{ function: { name: "h", arguments: "raw" } }] } }, {});
resp({ message: { tool_calls: [{ function: { name: "", arguments: null } }] } }, {});
resp({ message: { tool_calls: [{ function: { arguments: [1, "a", null, true] } }] } }, {});
resp({ message: { tool_calls: [{ function: { arguments: "s" } }] } }, {});
resp({ message: { tool_calls: "x" } }, {});
resp({ message: { tool_calls: [] } }, {});
resp({ message: { content: "b" } }, { accumulatedContent: "p-", accumulatedThinking: "pt-", hadToolCalls: 1 });
resp({ message: { content: "x" } }, null);
resp({ message: { content: "x" } }, 5);
resp({ message: { content: "x" } }, "s");
resp({ message: { content: "x" } }, true);
resp({ message: { content: "x" } }, { ollama: 5 });
resp({ message: { content: "x" } }, { ollama: null });
resp({ message: { content: "x" } }, { ollama: "str" });
resp({ message: 5 }, {});
resp({ message: "str" }, {});
resp({ message: null }, {});
resp({ message: { tool_calls: [null] } }, {});
resp({ message: { tool_calls: [5] } }, {});
resp({ message: { tool_calls: ["s"] } }, {});
resp({ done: true, prompt_eval_count: "x", eval_count: null }, {});
resp({ done: true, prompt_eval_count: -3, eval_count: 2.5 }, {});
resp({ done: true, prompt_eval_cached_count: 100 }, {});
resp({ model: "m" }, {});
resp({ done: true, model: "mm" }, { model: "sm" });
resp({ message: { content: "x", tool_calls: [{ function: { name: "n", arguments: 42 } }] } }, { ollama: { id: "i", created: 2, model: "m" } });
// Array state: named-prop mutations can't cross the JSON wire — the JS
// adapter delegates Array.isArray(state) to the preserved original.
// (Recorded diff still passes: JSON.stringify drops array named props.)
resp(null, null, null);
resp(null, {}, null);
resp({}, {}, null);
resp({ done: true }, {}, null);
resp({ message: { content: "x" } }, {}, null);
resp({ message: { content: "x" } }, {}, {});
resp({ message: { content: "x" } }, {}, { now: "abc" });
resp({ message: { content: "x" } }, {}, { now: null });
resp({ message: { content: "x" } }, {}, { now: 0 });
resp({ message: { content: "x" } }, {}, { now: -5 });
resp({ message: { content: "x" } }, {}, { now: 1.5 });
resp({ message: { tool_calls: [{ id: 0, function: { index: null, name: 0, arguments: false } }] } }, {});
resp({ message: { tool_calls: [{ function: { index: "i", name: {}, arguments: true } }] } }, {});
resp({ message: { tool_calls: [{ function: null }] } }, {});
resp({ message: { tool_calls: [{ function: 5 }] } }, {});
resp({ message: { tool_calls: [{}] } }, {});
resp({ message: { content: "", thinking: "", tool_calls: null } }, {});
resp({ message: { content: "x" } }, { accumulatedContent: 5 });
resp({ message: { content: "x" } }, { accumulatedContent: {} });
resp({ message: { content: "x" } }, { accumulatedContent: [1, 2] });
resp({ done: true, done_reason: "tool_calls" }, { hadToolCalls: "yes" });
resp({ done: true, done_reason: "TOOL_CALLS" }, {});
resp({ done: true, done_reason: 5 }, {});
resp({ done: "yes", message: { content: "x" } }, {});

body(null); body(undefined); body(0); body(""); body({}); body([]); body("s"); body(5); body(true);
body({ message: { content: "hi", thinking: "th", tool_calls: [{ function: { name: "f", arguments: { x: 1 } } }] }, done_reason: "stop", model: "m", prompt_eval_count: 3, eval_count: 4 });
body({ message: { content: "only" }, done_reason: "length", model: "", prompt_eval_count: 0, eval_count: 0 });
body({ message: { tool_calls: [{ function: { name: "f", arguments: "s" } }] }, done_reason: "tool_calls" });
body({ message: {}, done_reason: "weird", model: "m2", prompt_eval_count: "x", eval_count: undefined });
body({ message: { content: "", thinking: "" }, done_reason: "stop" });
body({ message: { content: 0 }, done_reason: "stop" });
body({ message: { content: "x", tool_calls: [{ id: "pre", function: { name: "n", arguments: 42 } }] }, done_reason: "stop", prompt_eval_count: 1, eval_count: 1, prompt_eval_cached_count: 1 });
body({ message: { content: 5, thinking: {}, tool_calls: [{ function: { name: "f", arguments: [1] } }] }, done_reason: "stop", model: 7, prompt_eval_count: 2, eval_count: 3 });
body({ message: "str", done_reason: "stop" });
body({ message: 5, done_reason: "stop" });
body({ message: null, done_reason: "stop" });
body({ message: { tool_calls: [null] }, done_reason: "stop" });
body({ message: { tool_calls: [] }, done_reason: "stop" });
body({ message: { content: "x" } }, { now: "zzz" });
body({ message: { content: "x" } }, { now: null });
body({ message: { content: "x" } }, null);
body({ message: { content: "x" } }, {});
body({ message: { content: "x", tool_calls: [{ function: { arguments: "str" } }] } });
body({ message: { content: "x", tool_calls: [{ function: { arguments: {} } }] } });
body({ message: { content: "x", tool_calls: [{ function: { arguments: [] } }] } });
body({ message: { content: "x", tool_calls: [{ function: { arguments: 0 } }] } });
body({ done_reason: "tool_calls" });
body({ model: { nested: 1 }, message: { content: "x" } });

for (const [fn, ...args] of cases) {
  let got, want, gerr, werr;
  try { got = rust[fn](...args); } catch (e) { gerr = e; }
  try { want = oracle[fn](...args); } catch (e) { werr = e; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err ${fn}(${JSON.stringify(args)})`);
    } else {
      assert.deepEqual(got, want, `val ${fn}(${JSON.stringify(args).slice(0, 120)})`);
    }
    pass++;
  } catch (e) {
    fail++;
    console.log("FAIL", e.message.slice(0, 300));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
