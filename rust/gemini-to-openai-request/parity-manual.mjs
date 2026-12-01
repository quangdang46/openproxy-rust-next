// Parity: rust index.cjs vs staged oracle.mjs on hand-picked cases.
import assert from "node:assert/strict";
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("./index.cjs");
const oracle = await import("./oracle.mjs");

let pass = 0, fail = 0;
const cases = [];
const resp = (...args) => cases.push(args);

for (const b of [null, undefined, 5, "s", [], {}]) resp("m", b, true);
resp(5, {}, true); resp(null, {}, "s"); resp("mdl", { contents: [] }, 0); resp("mdl", {}, undefined);
resp("m", { generationConfig: {} }, true);
resp("m", { generationConfig: { maxOutputTokens: 100, temperature: 0.5, topP: 0.9 } }, true);
resp("m", { generationConfig: { maxOutputTokens: 0, temperature: 0, topP: null } }, true);
resp("m", { generationConfig: { maxOutputTokens: "5000" } }, true);
resp("m", { generationConfig: { maxOutputTokens: 70000 } }, true);
resp("m", { generationConfig: { maxOutputTokens: 100 }, tools: [{ functionDeclarations: [{}] }] }, true);
resp("m", { generationConfig: "str" }, true);
resp("m", { systemInstruction: "be nice" }, true);
resp("m", { systemInstruction: { parts: [{ text: "a" }, {}, { text: 0 }] } }, true);
resp("m", { systemInstruction: { parts: "x" } }, true);
resp("m", { systemInstruction: "" }, true);
resp("m", { contents: "x" }, true);
resp("m", { contents: [null, 5, "s", {}, { parts: null }, { parts: [] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ text: "hi" }] }] }, true);
resp("m", { contents: [{ role: "model", parts: [{ text: "hi" }] }, { parts: [{ text: "x" }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ text: "a" }, { text: "b" }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ inlineData: { mimeType: "image/png", data: "QQ==" } }, { text: "cap" }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ functionCall: { name: "fn", args: { x: 1 } } }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ functionCall: { name: "fn", id: "c", args: null } }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ functionCall: { name: "fn" } }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "fn", response: { result: "ok" } } }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "fn", response: null } }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ text: "look" }, { functionCall: { name: "f" } }] }] }, true);
resp("m", { contents: [{ role: "model", parts: [{ functionCall: { name: "f" } }, { functionResponse: { name: "g", response: { result: 2 } } }] }] }, true);
resp("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "f", response: { result: 1 } } }, { text: "after" }] }] }, true);
resp("m", { tools: "x" }, true);
resp("m", { tools: [{ functionDeclarations: [{ name: "fn", description: "d", parameters: { type: "object" } }] }] }, true);
resp("m", { tools: [{ functionDeclarations: [null, 5, {}] }] }, true);
resp("m", { tools: [{ functionDeclarations: "ab" }] }, true);
resp("m", { tools: [{ functionDeclarations: {} }] }, true);
resp("m", { generationConfig: { maxOutputTokens: 100 }, systemInstruction: { parts: [{ text: "s" }] }, contents: [{ role: "user", parts: [{ text: "u" }] }], tools: [{ functionDeclarations: [{ name: "t" }] }] }, true);

for (const args of cases) {
  let got, want, gerr, werr;
  try { got = rust.geminiToOpenAIRequest(...args); } catch (err) { gerr = err; }
  try { want = oracle.geminiToOpenAIRequest(...args); } catch (err) { werr = err; }
  try {
    if (gerr || werr) {
      assert.equal(String(gerr?.message ?? gerr), String(werr?.message ?? werr), `err`);
    } else {
      assert.deepEqual(got, want);
    }
    pass++;
  } catch (err) {
    fail++;
    console.log("FAIL", JSON.stringify(args).slice(0, 200));
    console.log("  got :", JSON.stringify(got ?? String(gerr)).slice(0, 300));
    console.log("  want:", JSON.stringify(want ?? String(werr)).slice(0, 300));
  }
}
console.log(`parity: ${pass} pass, ${fail} fail`);
process.exit(fail ? 1 : 0);
