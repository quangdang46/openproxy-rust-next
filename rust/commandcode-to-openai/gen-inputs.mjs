import { writeFileSync } from "node:fs";
const cases = [];
const push = (...args) => cases.push(args);
const E = { now: 1700000000000 };
const S = {}; // fresh state
// mid-stream state: responseId set → ensureState skipped
const MID = { responseId: "chatcmpl-x", created: 1, model: "m", chunkIndex: 3, toolIndex: 2, toolIndexById: { "$map": [["tc1", 0]] }, openTools: { "$set": ["tc1"] }, openText: true, finishReason: null, usage: null };
const ev = (type, extra = {}) => ({ type, ...extra });
const J = (o) => JSON.stringify(o);

// ── falsy / non-event chunks ──
push(null, {}, E);
push(0, {}, E);
push("", {}, E);
push(false, {}, E);
push(undefined, {}, E);
push(5, {}, E);
push(true, {}, E);
// entropy evaluated eagerly: null/undefined entropy throws even for falsy chunk
push(null, {}, null);
push(null, {}, undefined);
push(null, {}, {}); // now=undefined → still returns null for falsy chunk

// ── pass-through ──
push({ object: "chat.completion.chunk", choices: [] }, {}, E);
push({ object: "chat.completion.chunk" }, MID, E);
push({ object: "other" }, {}, E); // not pass-through → no .type → null

// ── string chunks ──
push("   ", {}, E);
push("\n\t ", {}, E);
push("[DONE]", {}, E);
push("data: [DONE]", {}, E);
push("data:[DONE]", {}, E);
push("data:   ", {}, E);
push("not json", {}, E);
push("{bad", {}, E);
push(J(null), {}, E);
push(J(5), {}, E);
push(J("str"), {}, E);
push(J(true), {}, E);
push(J([]), {}, E);
push("data: " + J(ev("text-delta", { text: "hi" })), {}, E);
push("data:" + J(ev("text-delta", { text: "hi" })), MID, E);
push(J(ev("text-delta", { text: "x" })), {}, E);

// ── object chunks: gating ──
push({}, {}, E); // no type
push({ type: "" }, {}, E);
push({ type: null }, {}, E);
push({ type: 0 }, {}, E);
push({ type: 5 }, {}, E); // truthy non-string → default → null
push({ type: "unknown-type" }, {}, E);
push({ type: "start" }, {}, E);
push({ type: "start-step" }, {}, E);
push({ type: "reasoning-start" }, {}, E);
push({ type: "reasoning-end" }, {}, E);
push({ type: "text-start" }, {}, E);
push({ type: "text-end" }, {}, E);
push({ type: "provider-metadata" }, {}, E);
push({ type: "message-metadata" }, {}, E);
// state undefined → ensureState throws on first valid event
push(ev("text-delta", { text: "hi" }), undefined, E);
push(ev("start"), undefined, E); // ignored type → null before ensureState? NO — ensureState runs before switch!
// wait: ensureState runs for ANY event with truthy type, even ignored ones
push(ev("start"), null, E); // state null → responseId read throws
push(ev("start"), 5, E); // primitive state → index_write throws
push(ev("start"), "str", E);
push(ev("start"), [], E); // array state → named props invisible? array accepts named props in JS!
// array state: state.responseId read → undefined → ensure writes named props on array (works in JS!)

// ── text-delta ──
push(ev("text-delta", { text: "hello" }), {}, E);
push(ev("text-delta", { text: "hello" }), MID, E);
push(ev("text-delta", { delta: "d" }), {}, E);
push(ev("text-delta", { text: "", delta: "d2" }), {}, E);
push(ev("text-delta", { text: 0, delta: "d3" }), {}, E); // 0 falsy → delta
push(ev("text-delta", { text: 5 }), {}, E); // truthy non-string content
push(ev("text-delta", { text: { a: 1 } }), {}, E);
push(ev("text-delta"), {}, E);
push(ev("text-delta", { text: "", delta: "" }), {}, E);
push(ev("text-delta", { text: "a" }), { responseId: "r", created: 9, model: "mm", chunkIndex: 0 }, E);
push(ev("text-delta", { text: "a" }), { responseId: "r", created: 9, model: "mm", chunkIndex: "0" }, E); // "0" !== 0
push(ev("text-delta", { text: "a" }), { responseId: "r", created: 9, model: "mm", chunkIndex: 1.5 }, E);
// state.model falsy → model param → "commandcode"
push(ev("text-delta", { text: "a", model: "evt-model" }), { responseId: "r", created: 1, model: "" }, E);
push(ev("text-delta", { text: "a" }), { responseId: "r", created: 1 }, E); // model absent → "commandcode"

// ── reasoning-delta ──
push(ev("reasoning-delta", { text: "think" }), {}, E);
push(ev("reasoning-delta", { text: "think" }), MID, E);
push(ev("reasoning-delta"), {}, E);
push(ev("reasoning-delta", { text: "" }), {}, E);
push(ev("reasoning-delta", { text: 7 }), {}, E);

// ── tool-input-start ──
push(ev("tool-input-start", { id: "t1", toolName: "fn" }), {}, E);
push(ev("tool-input-start", { toolCallId: "t2", toolName: "fn2" }), {}, E);
push(ev("tool-input-start", { toolName: "fn3" }), {}, E); // fallback id call_<idx>_<now>
push(ev("tool-input-start", { id: "t1" }), MID, E); // map hit → idx 0
push(ev("tool-input-start", { id: "t1" }), { responseId: "r", created: 1, model: "m", toolIndexById: { "$map": [["t1", 5]] }, openTools: { "$set": [] }, chunkIndex: 0 }, E);
push(ev("tool-input-start", { id: 42, toolName: "num" }), {}, E); // numeric id
push(ev("tool-input-start", { id: "t", toolName: "" }), {}, E);
push(ev("tool-input-start"), {}, E); // all id sources missing → fallback
// toolIndexById wrong type → .get not a function
push(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: {} }, E);
push(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: 5 }, E);
push(ev("tool-input-start", { id: "x" }), { responseId: "r" }, E); // missing → .get on undefined throws
// openTools wrong type → .add throws (after map ops)
push(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: { "$map": [] }, openTools: {} }, E);
// toolIndex non-number → postfix ToNumber
push(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: { "$map": [] }, openTools: { "$set": [] }, toolIndex: "7", chunkIndex: 0 }, E);
push(ev("tool-input-start", { id: "x" }), { responseId: "r", toolIndexById: { "$map": [] }, openTools: { "$set": [] }, toolIndex: undefined, chunkIndex: 0 }, E);

// ── tool-input-delta ──
push(ev("tool-input-delta", { id: "tc1", delta: "args" }), MID, E);
push(ev("tool-input-delta", { toolCallId: "tc1", inputTextDelta: "itd" }), MID, E);
push(ev("tool-input-delta", { id: "nope", delta: "x" }), MID, E); // unknown id → null
push(ev("tool-input-delta", { delta: "x" }), MID, E); // no id → get(undefined) → miss → null
push(ev("tool-input-delta", { id: "tc1" }), MID, E); // no delta → ""
push(ev("tool-input-delta", { id: "tc1", delta: 5 }), MID, E);
push(ev("tool-input-delta", { id: "tc1", delta: "" }), MID, E);
push(ev("tool-input-delta", { id: "x" }), { responseId: "r", toolIndexById: {} }, E); // .get throws
push(ev("tool-input-delta", { id: "x" }), { responseId: "r" }, E);

// ── tool-call ──
push(ev("tool-call", { toolCallId: "tc9", toolName: "fn", input: { a: 1 } }), {}, E);
push(ev("tool-call", { toolCallId: "tc9", input: "raw-string" }), {}, E);
push(ev("tool-call", { toolCallId: "tc9" }), {}, E); // input missing → {}
push(ev("tool-call", { toolCallId: "tc9", input: null }), {}, E); // ?? → {}
push(ev("tool-call", { toolCallId: "tc9", input: [1, 2] }), {}, E);
push(ev("tool-call", { toolCallId: "tc1", toolName: "dup" }), MID, E); // has → skip → null
push(ev("tool-call", { toolName: "no-id" }), {}, E); // toolCallId undefined → has(undefined)? then set
push(ev("tool-call", { toolCallId: "x", input: 10n ? 1 : 1 }), {}, E); // placeholder no bigint over jsonl
push(ev("tool-call", { toolCallId: "x", input: { nested: { deep: [1, "a", null] } } }), {}, E);

// ── finish-step ──
for (const r of ["stop", "length", "tool-calls", "tool_use", "content-filter", "error", "weird", "", null, undefined, 5, { x: 1 }]) {
  push(ev("finish-step", { finishReason: r }), MID, E);
}
push(ev("finish-step", { finishReason: "stop", usage: { inputTokens: 3, outputTokens: 4 } }), MID, E);
push(ev("finish-step", { finishReason: "stop", usage: 0 }), MID, E);
push(ev("finish-step"), MID, E); // finishReason undefined → "stop"

// ── finish ──
push(ev("finish"), {}, E); // no finishReason → "stop", no usage
push(ev("finish", { finishReason: "length" }), {}, E);
push(ev("finish", { totalUsage: { inputTokens: 10, outputTokens: 5, totalTokens: 20, inputTokenDetails: { cacheReadTokens: 2, cacheWriteTokens: 1 } } }), {}, E);
push(ev("finish", { totalUsage: { inputTokens: 10 } }), {}, E); // total = in+out
push(ev("finish", { totalUsage: { inputTokens: "x", outputTokens: "y" } }), {}, E); // n() → 0
push(ev("finish"), { responseId: "r", created: 1, model: "m", usage: { inputTokens: 1, outputTokens: 2 } }, E); // state.usage
push(ev("finish", { totalUsage: { inputTokens: 9 }, finishReason: "tool_use" }), { responseId: "r", created: 1, model: "m", finishReason: "stop" }, E); // state.finishReason wins
push(ev("finish", { finishReason: { weird: true } }), {}, E); // passthrough object finish
push(ev("finish", { finishReason: 5 }), {}, E);
push(ev("finish", { totalUsage: null }), { responseId: "r", usage: { inputTokens: 7, outputTokens: 8 } }, E);
push(ev("finish", { totalUsage: { inputTokens: 1, outputTokens: 1, totalTokens: "notnum" } }), {}, E);
// usage on non-object raw
push(ev("finish", { totalUsage: "str" }), {}, E);
push(ev("finish", { totalUsage: [1, 2] }), {}, E); // array is object → extract → zeros
push(ev("finish", { totalUsage: { inputTokenDetails: { cacheReadTokens: 4 } } }), {}, E);

// ── error ──
push(ev("error", { error: "boom" }), {}, E);
push(ev("error", { error: { code: 1, msg: "x" } }), {}, E);
push(ev("error", { message: "msg-only" }), {}, E);
push(ev("error"), {}, E); // → "unknown"
push(ev("error", { error: null, message: "via-msg" }), {}, E);
push(ev("error", { error: 42 }), {}, E);
push(ev("error", { error: [1] }), {}, E);
push(ev("error", { error: { a: undefined } }), {}, E);

// ── sequences via state (single-call contract: state in/out) ──
// simulate post-text-delta state then reasoning-delta
push(ev("reasoning-delta", { text: "r" }), { responseId: "r", created: 1, model: "m", chunkIndex: 1, openText: true }, E);
// tool-input-start then tool-input-delta state
push(ev("tool-input-delta", { id: "t9", delta: "more" }), { responseId: "r", created: 1, model: "m", chunkIndex: 1, toolIndex: 1, toolIndexById: { "$map": [["t9", 0]] }, openTools: { "$set": ["t9"] } }, E);
// finish after finish-step state
push(ev("finish", { finishReason: "ignored" }), { responseId: "r", created: 1, model: "m", finishReason: "tool_calls", usage: { inputTokens: 3, outputTokens: 4, totalTokens: 7 } }, E);
// weird states
push(ev("text-delta", { text: "x" }), { responseId: 0 }, E); // falsy responseId → re-ensure (overwrites!)
push(ev("text-delta", { text: "x" }), { responseId: "r", chunkIndex: {}, toolIndex: {} }, E); // ToNumber({})→NaN
push(ev("text-delta", { text: "x" }), { responseId: "r", model: 5 }, E); // model truthy non-string
push(ev("start"), { responseId: "r", created: 1, model: "m" }, E); // ignored type, full state → null, state unchanged

writeFileSync(new URL("./inputs.jsonl", import.meta.url), cases.map((c) => JSON.stringify(c)).join("\n") + "\n");
console.log(cases.length, "cases");
