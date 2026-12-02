// Semantic inputs for antigravity-to-openai-request.
// Format: {"fn": "antigravityToOpenaiRequest", "args": [model, body, stream]}
const cases = [];
const add = (...args) => cases.push({ fn: "antigravityToOpenaiRequest", args });

// body shapes — body.request || body
for (const b of [null, undefined, 5, "s", [], {}, { request: null }, { request: 5 }, { request: "x" }, { request: {} }]) {
  add("m", b, true);
}
add("m", { request: { contents: [] } }, false);
add(5, { request: {} }, "s");

// generationConfig
add("m", { request: { generationConfig: null } }, true);
add("m", { request: { generationConfig: 5 } }, true);
add("m", { request: { generationConfig: {} } }, true);
add("m", { request: { generationConfig: { maxOutputTokens: 100 } } }, true);
add("m", { request: { generationConfig: { maxOutputTokens: 0, temperature: 0.5, topP: 0.9, topK: 40 } } }, true);
add("m", { request: { generationConfig: { maxOutputTokens: "x", temperature: null, topP: undefined, topK: 0 } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: null } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: {} } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: { thinkingBudget: 0 } } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: { thinkingBudget: 100 } } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: { thinkingBudget: 3000 } } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: { thinkingBudget: 99999 } } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: { thinkingBudget: "x" } } } }, true);
add("m", { request: { generationConfig: { thinkingConfig: { thinkingBudget: -5 } } } }, true);
add("m", { request: { generationConfig: { maxOutputTokens: 10, tools: [{ functionDeclarations: [] }] } } }, true);
add("m", { request: { generationConfig: { maxOutputTokens: 10 }, tools: [{ functionDeclarations: [{}] }] } }, true);

// systemInstruction
add("m", { request: { systemInstruction: "sys" } }, true);
add("m", { request: { systemInstruction: "" } }, true);
add("m", { request: { systemInstruction: 5 } }, true);
add("m", { request: { systemInstruction: { parts: [{ text: "a" }, { text: "b" }, { text: 5 }, {}, null] } } }, true);
add("m", { request: { systemInstruction: { parts: "no" } } }, true);
add("m", { request: { systemInstruction: { parts: [] } } }, true);
add("m", { request: { systemInstruction: [1, 2] } }, true);

// contents
add("m", { request: { contents: "no" } }, true);
add("m", { request: { contents: 5 } }, true);
add("m", { request: { contents: [] } }, true);
add("m", { request: { contents: [null, 5, "s", {}] } }, true);
add("m", { request: { contents: [{ role: "user", parts: [{ text: "hi" }] }] } }, true);
add("m", { request: { contents: [{ role: "model", parts: [{ text: "hi" }] }] } }, true);
add("m", { request: { contents: [{ role: "system", parts: [{ text: "hi" }] }] } }, true);
add("m", { request: { contents: [{ parts: "no" }] } }, true);
add("m", { request: { contents: [{ parts: null }] } }, true);
add("m", { request: { contents: [{ parts: [] }] } }, true);
add("m", { request: { contents: [{ role: "user" }] } }, true);

// parts: thought / thoughtSignature / text / inlineData / functionCall / functionResponse
add("m", { request: { contents: [{ role: "model", parts: [
  { thought: true, text: "thinking " },
  { thought: true, text: "more" },
  { thought: true, text: "" },
  { thought: true },
  { thought: false, text: "visible" },
  { text: "a" }, { text: "" }, { text: 0 }, { text: false }, { text: null }, { text: {} },
  null, 5, "s",
] }] } }, true);
add("m", { request: { contents: [{ role: "model", parts: [
  { thoughtSignature: "sig", text: "after" },
  { thoughtSignature: "sig", text: "" },
  { thoughtSignature: "sig", text: 0 },
  { thoughtSignature: "sig" },
  { thoughtSignature: "", text: "x" },
  { thoughtSignature: 5, text: "y" },
] }] } }, true);
add("m", { request: { contents: [{ role: "user", parts: [
  { inlineData: { mimeType: "image/png", data: "QQ==" } },
  { inlineData: { data: "xx" } },
  { inlineData: null },
  { inlineData: 5 },
  { inlineData: { mimeType: {}, data: [] } },
] }] } }, true);
add("m", { request: { contents: [{ role: "model", parts: [
  { functionCall: { name: "fn", args: { a: 1 } } },
  { functionCall: { id: "id1", name: "fn2", args: "str" } },
  { functionCall: { name: "fn3", args: null } },
  { functionCall: { name: "fn4" } },
  { functionCall: { name: 5, args: [1, 2] } },
  { functionCall: {} },
  { functionCall: null },
] }] } }, true);
add("m", { request: { contents: [{ role: "user", parts: [
  { functionResponse: { name: "fn", response: { result: "done" } } },
  { functionResponse: { id: "r1", name: "fn2", response: { other: 1 } } },
  { functionResponse: { name: "fn3", response: null } },
  { functionResponse: { name: "fn4" } },
  { functionResponse: { name: "fn5", response: "raw" } },
  { functionResponse: { name: "fn6", response: { result: 0 } } },
  { functionResponse: {} },
] }] } }, true);
// functionResponse + co-located text/toolCalls/reasoning
add("m", { request: { contents: [{ role: "model", parts: [
  { text: "calling" },
  { functionCall: { name: "fn", args: {} } },
  { functionResponse: { name: "fn", response: { result: "ok" } } },
] }] } }, true);
add("m", { request: { contents: [{ role: "model", parts: [
  { thought: true, text: "hmm" },
  { functionResponse: { name: "fn", response: {} } },
] }] } }, true);
add("m", { request: { contents: [{ role: "model", parts: [
  { functionResponse: { name: "a", response: {} } },
  { functionResponse: { name: "b", response: {} } },
] }] } }, true);
add("m", { request: { contents: [{ role: "user", parts: [
  { text: "only text" },
] }] } }, true);
add("m", { request: { contents: [{ role: "model", parts: [
  { thought: true, text: "only thought" },
] }] } }, true);
add("m", { request: { contents: [{ role: "model", parts: [
  { inlineData: { mimeType: "image/png", data: "QQ==" } },
  { text: "with img" },
] }] } }, true);

// tools / functionDeclarations
add("m", { request: { tools: "no" } }, true);
add("m", { request: { tools: 5 } }, true);
add("m", { request: { tools: [] } }, true);
add("m", { request: { tools: [null, 5, "s", {}] } }, true);
add("m", { request: { tools: [{ functionDeclarations: null }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [{}] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [
  { name: "fn", description: "d", parameters: { type: "OBJECT", properties: { A: { type: "STRING" } }, enumDescriptions: ["x"], items: { type: "NUMBER" } } },
  { name: "g" },
  { name: "h", parameters: "str" },
  { name: "i", parameters: 0 },
  { name: "j", parameters: null },
  { name: "k", parameters: [1, { type: "X" }] },
  { name: "l", parameters: { properties: { nested: { properties: { deep: { type: "BOOL" } } } } } },
  { name: "m", parameters: { type: "object", enumDescriptions: "x", items: null } },
  null, 5,
] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: "str" }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: 5 }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: {} }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: true }] } }, true);
add("m", { request: { tools: [{ other: 1 }, { functionDeclarations: [{ name: "x" }] }] } }, true);
// schema edge cases
add("m", { request: { tools: [{ functionDeclarations: [{ name: "p", parameters: { properties: "ab" } }] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [{ name: "q", parameters: { properties: 5 } }] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [{ name: "r", parameters: { properties: [10, 20] } }] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [{ name: "s", parameters: { properties: { "__proto__": { type: "X" }, ok: 1 } } }] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [{ name: "t", parameters: { type: 5, items: "s", properties: null } }] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [{ name: "u", description: 0, parameters: false }] }] } }, true);
add("m", { request: { tools: [{ functionDeclarations: [{ name: "v", parameters: { items: { items: { type: "A" } } } }] }] } }, true);

// combined
add("m", { request: {
  generationConfig: { maxOutputTokens: 50000, temperature: 0.7, topP: 0.95, topK: 20, thinkingConfig: { thinkingBudget: 5000 } },
  systemInstruction: { parts: [{ text: "sys" }] },
  contents: [
    { role: "user", parts: [{ text: "hello" }] },
    { role: "model", parts: [{ thought: true, text: "h" }, { text: "answer" }, { functionCall: { name: "f", args: { x: 1 } } }] },
    { role: "user", parts: [{ functionResponse: { name: "f", response: { result: "r" } } }] },
  ],
  tools: [{ functionDeclarations: [{ name: "f", description: "d", parameters: { type: "OBJECT" } }] }],
} }, true);

console.log(cases.map((c) => JSON.stringify(c)).join("\n"));
