import { writeFileSync } from "node:fs";
const cases = [];
const push = (...args) => cases.push(args);
const E = { now: 1700000000000 };
const cand = (parts, extra = {}) => ({ response: { candidates: [{ content: { parts }, ...extra }] } });
const wrap = (inner) => ({ response: inner });

// falsy / non-object chunks
for (const c of [null, 0, "", false, undefined, 5, "s", true]) push(c, {}, E);
push({}, {}, E); // no response/candidates
push({ response: null }, {}, E);
push({ response: {} }, {}, E);
push({ response: { candidates: [] } }, {}, E);
push({ response: { candidates: [null] } }, {}, E);
push({ response: { candidates: [0] } }, {}, E);
push({ response: { candidates: [5] } }, {}, E); // candidate=5 truthy → content undefined
push({ response: { candidates: ["s"] } }, {}, E); // candidate="s" → content undefined
push({ candidates: [{}] }, {}, E); // chunk without .response wrapper
push({ response: { candidates: [{}] } }, {}, E); // empty candidate → init only? content undefined → parts skip → results empty → null... but init pushes role chunk!
// state variants
push({ response: { candidates: [{ content: { parts: [{ text: "hi" }] } }] } }, null, E);
push({ response: { candidates: [{ content: { parts: [{ text: "hi" }] } }] } }, 5, E);
push({ response: { candidates: [{ content: { parts: [{ text: "hi" }] } }] } }, "s", E);
push({ response: { candidates: [{ content: { parts: [{ text: "hi" }] } }] } }, { messageId: "pre" }, E);
push({ response: { candidates: [{ content: { parts: [{ text: "hi" }] } }] } }, { messageId: 0 }, E); // falsy → re-init
push({ response: { candidates: [{ content: { parts: [{ text: "hi" }] } }] } }, { messageId: "m", model: "sm", sessionId: "sess", toolNameMap: { "$map": [["raw", "mapped"]] } }, E);
push({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "raw", args: { a: 1 } } }] } }] } }, { messageId: "m", toolNameMap: { "$map": [["raw", "mapped"]] } }, E);
push({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "raw" } }] } }] } }, { messageId: "m", toolNameMap: {} }, E); // plain object .get → TypeError
push({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "raw" } }] } }] } }, { messageId: "m", toolNameMap: 5 }, E);
push({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "raw" } }] } }] } }, { messageId: "m", toolNameMap: null }, E); // nullish → rawName
// init variants
push({ response: { responseId: "rid", modelVersion: "mv", candidates: [{}] } }, {}, E);
push({ response: { candidates: [{}] } }, { model: "keep" }, E); // modelVersion absent → state.model || "gemini"
push({ response: { candidates: [{}] } }, { model: 0 }, E); // falsy → "gemini"
// parts iteration
push(cand("str"), {}, E); // parts string → for-of chars → part="s" → prop reads undefined... part.text undefined → skip all → results has role chunk only
push(cand(5), {}, E); // parts=5 truthy non-iterable → TypeError
push(cand({}), {}, E); // parts={} → not iterable → TypeError
push(cand(null), {}, E); // parts null → skip
push(cand([{ text: "a" }, { text: "b" }]), {}, E);
push(cand([{ text: "" }, { text: null }, { text: 0 }, { text: false }]), {}, E); // !==undefined && !=="" → null/0/false all "have text"!
push(cand([{ text: "x", thought: true }]), {}, E);
push(cand([{ text: "x", thought: 1 }]), {}, E); // thought===true strict → 1 is not thought
push(cand([{ text: "x", thought: "true" }]), {}, E);
push(cand([{ reasoning_content: "alias" }]), {}, E);
// thoughtSignature variants
push(cand([{ text: "t", thoughtSignature: "sig1" }]), {}, E);
push(cand([{ text: "t", thought_signature: "sig2" }]), {}, E);
push(cand([{ thoughtSignature: "sig", functionCall: { name: "f", args: {} } }]), {}, E);
push(cand([{ thoughtSignature: "sig" }]), {}, E); // standalone sig → pending, continue
push(cand([{ thoughtSignature: "sig" }, { functionCall: { name: "f" } }]), {}, E); // pending → used
push(cand([{ thoughtSignature: 5, text: "t" }]), {}, E); // non-string sig truthy → sig branch, no pending set, effect signature=5
push(cand([{ thoughtSignature: "", text: "t" }]), {}, E); // "" falsy → normal branch
push(cand([{ thoughtSignature: null, text: "t" }]), {}, E);
push(cand([{ thoughtSignature: "s1", thoughtSignature2: "x" }]), {}, E);
// functionCall variants
push(cand([{ functionCall: { name: "f", args: { x: [1, "a", null] } } }]), {}, E);
push(cand([{ functionCall: { name: "f", args: "str-args" } }]), {}, E);
push(cand([{ functionCall: { name: "f", args: 5 } }]), {}, E);
push(cand([{ functionCall: { name: "f" } }]), {}, E); // args undefined → {}
push(cand([{ functionCall: { name: "f", args: null } }]), {}, E); // null → {}
push(cand([{ functionCall: { name: "f", args: false } }]), {}, E); // falsy → {}
push(cand([{ functionCall: { name: "f", id: "custom-id", args: {} } }]), {}, E);
push(cand([{ functionCall: { name: "", args: {} } }]), {}, E); // empty name → "-now-0"
push(cand([{ functionCall: {} }]), {}, E); // name undefined → fcName undefined → callId "undefined-now-0"? template ${undefined}
push(cand([{ functionCall: null }]), {}, E); // falsy → skip
push(cand([{ functionCall: 5 }]), {}, E); // truthy → functionCall.name read on 5 → undefined
push(cand([{ functionCall: "s" }]), {}, E);
// multiple functionCalls → functionIndex increments
push(cand([{ functionCall: { name: "a" } }, { functionCall: { name: "b" } }, { functionCall: { name: "c" } }]), {}, E);
// inlineData variants
push(cand([{ inlineData: { mimeType: "image/jpeg", data: "aGk=" } }]), {}, E);
push(cand([{ inline_data: { data: "eA==" } }]), {}, E); // no mime → image/png
push(cand([{ inlineData: { mime_type: "image/gif", data: "Zg==" } }]), {}, E);
push(cand([{ inlineData: { data: "" } }]), {}, E); // falsy data → skip
push(cand([{ inlineData: { data: "eA==", mimeType: "" } }]), {}, E); // "" falsy → next
push(cand([{ inlineData: 5 }]), {}, E); // truthy non-object → .data undefined → skip
push(cand([{ inlineData: { data: "eA==" }, text: "txt" }]), {}, E); // text + image same part
// finishReason + usage
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }] } }, {}, E);
push({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "f" } }] }, finishReason: "STOP" }] } }, {}, E); // toolCalls>0 → tool_calls
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "MAX_TOKENS" }] } }, {}, E);
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "SAFETY" }] } }, {}, E);
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "stop" }] } }, {}, E); // lowercase → "STOP"? no — toUpperCase("stop")="STOP" → stop
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }], usageMetadata: { promptTokenCount: 10, candidatesTokenCount: 5, totalTokenCount: 15, cachedContentTokenCount: 2, thoughtsTokenCount: 3 } } }, {}, E);
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }], usageMetadata: { promptTokenCount: 10, totalTokenCount: 20 } } }, {}, E); // candidates=0,total>0 → 20-10-0=10
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }], usageMetadata: { promptTokenCount: 10, totalTokenCount: 5 } } }, {}, E); // candidates=5-10-0=-5→0
push({ response: { candidates: [{ finishReason: "STOP" }] } }, {}, E); // no content → init + finish only
push({ candidates: [{ finishReason: "STOP" }], usageMetadata: { promptTokenCount: 1 } }, {}, E); // chunk.usageMetadata fallback
push({ response: { candidates: [{ finishReason: "STOP" }], usageMetadata: null } }, { usage: { pre: 1 } }, E); // state.usage pre-existing
push({ response: { candidates: [{ content: { parts: [{ text: "x" }] }, finishReason: "STOP" }] }, usageMetadata: { promptTokenCount: 1 } }, {}, E); // chunk.usageMetadata (no response.usageMetadata)
push({ response: { candidates: [{ finishReason: "weird" }] } }, {}, E);
push({ response: { candidates: [{ finishReason: 5 }] } }, {}, E); // truthy non-string → String(5).toUpperCase()="5"→stop
push({ response: { candidates: [{ finishReason: "" }] } }, {}, E); // falsy → skip
// multi-chunk state flow: first chunk inits, second continues
push({ response: { responseId: "r1", modelVersion: "m1", candidates: [{ content: { parts: [{ text: "a" }] } }] } }, {}, E);
// pre-seeded full state
push({ response: { candidates: [{ content: { parts: [{ text: "x", thoughtSignature: "s" }, { functionCall: { name: "f", args: { k: "v" } } }] }, finishReason: "STOP" }] } },
     { messageId: "mm", model: "mod", functionIndex: 5, geminiToolCallCount: 2, pendingThoughtSignature: "ps", sessionId: "sess", usage: { old: 1 }, finishReason: "old" }, E);
// entropy edge
push({ response: { candidates: [{}] } }, {}, {});
push({ response: { candidates: [{}] } }, {}, null);
push({ response: { candidates: [{}] } }, {}, { now: "x" });
push({ response: { candidates: [{ content: { parts: [{ functionCall: { name: "f" } }] } }] } }, {}, { now: 0 });

const lines = cases.map((c) => JSON.stringify({ fn: "geminiToOpenAIResponse", args: c }));
writeFileSync(new URL("./inputs.jsonl", import.meta.url), lines.join("\n") + "\n");
console.log("wrote", cases.length, "cases");
