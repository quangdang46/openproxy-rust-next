import { writeFileSync } from "node:fs";
const cases = [];
const push = (...args) => cases.push(args);
const J = (o) => JSON.stringify(o);

// ── body edge cases ──
push("m", null, true); push("m", undefined, false); push("m", 5, true); push("m", "s", true); push("m", [], true); push("m", {}, true); push("m", {}, undefined); push("m", {}, null);
// model/stream pass-through
push(5, {}, true); push(null, {}, "s"); push("mdl", { contents: [] }, 0); push("mdl", { contents: [] }, "");

// ── generationConfig ──
push("m", { generationConfig: {} }, true);
push("m", { generationConfig: { maxOutputTokens: 100 } }, true);
push("m", { generationConfig: { maxOutputTokens: 100, temperature: 0.5, topP: 0.9 } }, true);
push("m", { generationConfig: { maxOutputTokens: 0 } }, true);
push("m", { generationConfig: { maxOutputTokens: "5000" } }, true);
push("m", { generationConfig: { maxOutputTokens: 100 }, tools: [{ functionDeclarations: [{}] }] }, true);
push("m", { generationConfig: { maxOutputTokens: 100 }, tools: [] }, true);
push("m", { generationConfig: { maxOutputTokens: 70000 } }, true);
push("m", { generationConfig: { maxOutputTokens: 100, temperature: undefined, topP: null } }, true);
push("m", { generationConfig: "str" }, true);
push("m", { generationConfig: null }, true);

// ── systemInstruction ──
push("m", { systemInstruction: "be nice" }, true);
push("m", { systemInstruction: { parts: [{ text: "a" }, { text: "b" }, {}] } }, true);
push("m", { systemInstruction: { parts: "not-array" } }, true);
push("m", { systemInstruction: { parts: [] } }, true);
push("m", { systemInstruction: 5 }, true);
push("m", { systemInstruction: { parts: [{ text: 0 }, { text: null }] } }, true);
push("m", { systemInstruction: "" }, true);

// ── contents ──
push("m", { contents: "not-array" }, true);
push("m", { contents: [] }, true);
push("m", { contents: [null, 5, "s", {}, { parts: null }, { parts: "x" }, { parts: [] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ text: "hi" }] }] }, true);
push("m", { contents: [{ role: "model", parts: [{ text: "hi" }] }] }, true);
push("m", { contents: [{ parts: [{ text: "hi" }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ text: "a" }, { text: "b" }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ text: "a" }, { inlineData: { mimeType: "image/png", data: "QUJD" } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ inlineData: { mimeType: "image/png", data: "QQ==" } }, { text: "cap" }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ text: 0 }, { text: null }, { text: false }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ text: undefined }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionCall: { name: "fn", args: { x: 1 } } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionCall: { name: "fn", id: "cid", args: null } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionCall: { name: "fn" } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionCall: "str" }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionCall: { name: "fn", args: [1, "a"] } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "fn", response: { result: "ok" } } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "fn", id: "rid", response: { result: 5 } } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "fn", response: null } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "fn" } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionResponse: "str" }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "fn", response: { result: { nested: [1] } } } }] }] }, true);
// mixed parts: text + call, call + response ordering
push("m", { contents: [{ role: "user", parts: [{ text: "look" }, { functionCall: { name: "f" } }] }] }, true);
push("m", { contents: [{ role: "model", parts: [{ text: "a" }, { functionCall: { name: "f", args: {} } }, { text: "b" }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ functionResponse: { name: "f", response: { result: 1 } } }, { text: "after" }] }] }, true);
push("m", { contents: [{ role: "model", parts: [{ functionCall: { name: "f" } }, { functionResponse: { name: "g", response: { result: 2 } } }] }] }, true);
push("m", { contents: [{ role: "user", parts: [{ text: "only" }] }, { role: "model", parts: [{ text: "reply" }] }] }, true);

// ── tools ──
push("m", { tools: "not-array" }, true);
push("m", { tools: [] }, true);
push("m", { tools: [null, 5, {}, { functionDeclarations: null }, { functionDeclarations: "x" }, { functionDeclarations: [] }] }, true);
push("m", { tools: [{ functionDeclarations: [{ name: "fn" }] }] }, true);
push("m", { tools: [{ functionDeclarations: [{ name: "fn", description: "d", parameters: { type: "object" } }] }] }, true);
push("m", { tools: [{ functionDeclarations: [{ name: "fn", description: "", parameters: null }] }] }, true);
push("m", { tools: [{ functionDeclarations: [null, 5, {}, { name: "x" }] }] }, true);
push("m", { tools: [{ functionDeclarations: [{ name: "a" }] }, { functionDeclarations: [{ name: "b" }] }, {}] }, true);
push("m", { tools: [{ other: 1, functionDeclarations: [{ name: "f" }] }] }, true);

// ── kitchen sink ──
push("gemini-2.5-pro", {
  generationConfig: { maxOutputTokens: 8192, temperature: 0.7, topP: 0.95 },
  systemInstruction: { parts: [{ text: "sys" }] },
  contents: [
    { role: "user", parts: [{ text: "hello" }] },
    { role: "model", parts: [{ text: "hi" }, { functionCall: { name: "search", args: { q: "x" } } }] },
    { role: "user", parts: [{ functionResponse: { name: "search", response: { result: "found" } } }, { text: "thanks" }] },
  ],
  tools: [{ functionDeclarations: [{ name: "search", description: "s", parameters: { type: "object", properties: { q: { type: "string" } } } }] }],
}, true);
push("m", { contents: [{ role: "user", parts: [{ text: "a" }] }] }, false);

writeFileSync(new URL("./inputs.jsonl", import.meta.url), cases.map((c) => JSON.stringify({ fn: "geminiToOpenAIRequest", args: c })).join("\n") + "\n");
console.log(cases.length, "cases");
