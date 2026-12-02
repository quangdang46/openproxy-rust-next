// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

let pass = 0, fail = 0;
const cases = [];
const resp = (...args) => cases.push(args);
const req = (o) => ({ request: o });

for (const b of [null, undefined, 5, "s", [], {}, { request: null }, { request: 5 }, { request: "x" }, { request: {} }]) resp("m", b, true);
resp("m", {}, true); resp(5, { request: {} }, "s");
resp("m", req({ generationConfig: { maxOutputTokens: 100, temperature: 0.5, topP: 0.9, topK: 40 } }), true);
resp("m", req({ generationConfig: { maxOutputTokens: 10 }, tools: [{ functionDeclarations: [{}] }] }), true);
resp("m", req({ generationConfig: { thinkingConfig: { thinkingBudget: 5000 } } }), true);
resp("m", req({ generationConfig: { thinkingConfig: { thinkingBudget: 500 } } }), true);
resp("m", req({ generationConfig: { thinkingConfig: { thinkingBudget: "x" } } }), true);
resp("m", req({ systemInstruction: "sys" }), true);
resp("m", req({ systemInstruction: { parts: [{ text: "a" }, { text: "b" }, { text: 5 }, {}, null] } }), true);
resp("m", req({ systemInstruction: { parts: [] } }), true);
resp("m", req({ contents: "no" }), true);
resp("m", req({ contents: [null, 5, "s", {}] }), true);
resp("m", req({ contents: [{ role: "user", parts: [{ text: "hi" }] }] }), true);
resp("m", req({ contents: [{ role: "model", parts: [
  { thought: true, text: "thinking " }, { thought: true, text: "more" },
  { thoughtSignature: "sig", text: "after" }, { thoughtSignature: "sig", text: "" },
  { text: "a" }, { text: "" }, { text: 0 }, { text: false }, { text: null }, { text: {} },
  null, 5, "s",
] }] }), true);
resp("m", req({ contents: [{ role: "user", parts: [
  { inlineData: { mimeType: "image/png", data: "QQ==" } },
  { inlineData: { data: "xx" } }, { inlineData: null }, { inlineData: 5 },
] }] }), true);
resp("m", req({ contents: [{ role: "model", parts: [
  { functionCall: { name: "fn", args: { a: 1 } } },
  { functionCall: { id: "id1", name: "fn2", args: "str" } },
  { functionCall: { name: "fn3", args: null } },
  { functionCall: { name: "fn4" } }, { functionCall: {} },
] }] }), true);
resp("m", req({ contents: [{ role: "user", parts: [
  { functionResponse: { name: "fn", response: { result: "done" } } },
  { functionResponse: { id: "r1", name: "fn2", response: { other: 1 } } },
  { functionResponse: { name: "fn3", response: null } },
  { functionResponse: { name: "fn5", response: "raw" } },
  { functionResponse: {} },
] }] }), true);
resp("m", req({ contents: [{ role: "model", parts: [
  { text: "calling" },
  { functionCall: { name: "fn", args: {} } },
  { functionResponse: { name: "fn", response: { result: "ok" } } },
] }] }), true);
resp("m", req({ contents: [{ role: "model", parts: [
  { thought: true, text: "hmm" },
  { functionResponse: { name: "fn", response: {} } },
] }] }), true);
resp("m", req({ contents: [{ role: "model", parts: [
  { functionResponse: { name: "a", response: {} } },
  { functionResponse: { name: "b", response: {} } },
] }] }), true);
resp("m", req({ contents: [{ role: "model", parts: [{ thought: true, text: "only thought" }] }] }), true);
resp("m", req({ tools: "no" }), true);
resp("m", req({ tools: [null, 5, "s", {}] }), true);
resp("m", req({ tools: [{ functionDeclarations: [
  { name: "fn", description: "d", parameters: { type: "OBJECT", properties: { A: { type: "STRING" } }, enumDescriptions: ["x"], items: { type: "NUMBER" } } },
  { name: "g" }, { name: "h", parameters: "str" }, { name: "i", parameters: 0 },
  { name: "j", parameters: null }, { name: "k", parameters: [1, { type: "X" }] },
  { name: "l", parameters: { properties: { nested: { properties: { deep: { type: "BOOL" } } } } } },
  { name: "m", parameters: { type: "object", enumDescriptions: "x", items: null } },
  null, 5,
] }] }), true);
resp("m", req({ tools: [{ functionDeclarations: "str" }] }), true);
resp("m", req({ tools: [{ functionDeclarations: {} }] }), true);
resp("m", req({ tools: [{ functionDeclarations: [{ name: "p", parameters: { properties: "ab" } }] }] }), true);
resp("m", req({ tools: [{ functionDeclarations: [{ name: "q", parameters: { properties: 5 } }] }] }), true);
resp("m", req({ tools: [{ functionDeclarations: [{ name: "r", parameters: { properties: [10, 20] } }] }] }), true);
resp("m", req({ tools: [{ functionDeclarations: [{ name: "s", parameters: { properties: { "__proto__": { type: "X" }, ok: 1 } } }] }] }), true);
resp("m", req({
  generationConfig: { maxOutputTokens: 50000, temperature: 0.7, topP: 0.95, topK: 20, thinkingConfig: { thinkingBudget: 5000 } },
  systemInstruction: { parts: [{ text: "sys" }] },
  contents: [
    { role: "user", parts: [{ text: "hello" }] },
    { role: "model", parts: [{ thought: true, text: "h" }, { text: "answer" }, { functionCall: { name: "f", args: { x: 1 } } }] },
    { role: "user", parts: [{ functionResponse: { name: "f", response: { result: "r" } } }] },
  ],
  tools: [{ functionDeclarations: [{ name: "f", description: "d", parameters: { type: "OBJECT" } }] }],
}), true);

for (const args of cases) {
  let got, want, gerr, werr;
  try { got = rust.antigravityToOpenAIRequest(...args); } catch (err) { gerr = err; }
  try { want = oracle.antigravityToOpenAIRequest(...args); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify(args).slice(0, 250));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
