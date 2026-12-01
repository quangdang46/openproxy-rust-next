import { writeFileSync } from "node:fs";
const cases = [];
const push = (...args) => cases.push(args);
const E = { now: 1700000000000 };

// ollamaToOpenAIResponse(chunk, state, entropy)
// falsy / non-object chunks
for (const c of [null, 0, "", false, undefined, 5, "s", true, [], {}]) push(c, {}, E);
push({ model: "m" }, {}, E); // no done/message → state.ollama init then null
// done chunk variants
push({ done: true }, {}, E);
push({ done: true, done_reason: "stop", prompt_eval_count: 10, eval_count: 5, prompt_eval_cached_count: 3 }, {}, E);
push({ done: true, done_reason: "length" }, {}, E);
push({ done: true, done_reason: "tool_calls" }, {}, E);
push({ done: true, done_reason: "max_tokens" }, {}, E);
push({ done: true, done_reason: "weird" }, {}, E);
push({ done: true, model: "mm" }, { model: "state-model" }, E); // state.model fallback in ollama init
push({ done: true }, { ollama: { id: "pre", created: 1, model: "pm" }, hadToolCalls: true }, E); // pre-seeded state.ollama + hadToolCalls
push({ done: true, usage: { prompt_eval_count: 1 } }, {}, E); // done ignores message
// content/thinking/tool_calls chunks
push({ message: { role: "assistant", content: "hi" } }, {}, E);
push({ message: { content: "a", thinking: "t" } }, {}, E);
push({ message: { thinking: "only-think" } }, {}, E);
push({ message: {} }, {}, E); // empty message → null
push({ message: { content: 5, thinking: ["x"] } }, {}, E); // non-string content/thinking → ""
push({ message: { tool_calls: [{ function: { name: "f", arguments: { a: 1 } } }] } }, {}, E);
push({ message: { tool_calls: [{ id: "call_x", function: { index: 3, name: "g", arguments: '{"k":2}' } }] } }, {}, E);
push({ message: { tool_calls: [{ function: { name: "h", arguments: "raw-string" } }] } }, {}, E);
push({ message: { tool_calls: [{ function: { name: "", arguments: null } }] } }, {}, E); // arguments null → JSON.stringify({})
push({ message: { tool_calls: [{ function: { arguments: [1, "a", null, true] } }] } }, {}, E); // JSON.stringify array
push({ message: { tool_calls: [{ function: { arguments: "str-is-string" } }] } }, {}, E); // string args passthrough
push({ message: { tool_calls: "not-array" } }, {}, E); // tool_calls non-array → null
push({ message: { tool_calls: [] } }, {}, E); // empty array truthy? Array.isArray→[]→toolCalls=[]→falsy? [] is truthy! → hadToolCalls=true, delta.tool_calls=[]
push({ done: false, message: { content: "x" } }, { accumulatedContent: "prev-", accumulatedThinking: "pt-" }, E); // accumulation
push({ message: { content: "b" } }, { hadToolCalls: true, ollama: { id: "i", created: 2, model: "m" } }, E);
// multi-chunk state flow: content then done
push({ done: true, done_reason: "stop", prompt_eval_count: 7, eval_count: 2 },
     { ollama: { id: "chatcmpl-x", created: 111, model: "ollama" }, accumulatedContent: "hello", accumulatedThinking: "think", hadToolCalls: true }, E);
// state edge cases
push({ message: { content: "x" } }, null, E);
push({ message: { content: "x" } }, 5, E);
push({ message: { content: "x" } }, "s", E);
push({ message: { content: "x" } }, { ollama: 5 }, E); // truthy non-object state.ollama → destructure {} → id undefined...
push({ message: { content: "x" } }, { ollama: null }, E); // falsy → re-init
// chunk.message non-object
push({ message: 5 }, {}, E);
push({ message: "str" }, {}, E);
push({ message: null }, {}, E);
// tool_calls tc edge: tc null / non-object
push({ message: { tool_calls: [null] } }, {}, E);
push({ message: { tool_calls: [5] } }, {}, E);
push({ message: { tool_calls: ["s"] } }, {}, E);
// usage edge in done
push({ done: true, prompt_eval_count: "x", eval_count: null }, {}, E); // n() → 0
push({ done: true, prompt_eval_count: -3, eval_count: 2.5 }, {}, E);
push({ done: true, prompt_eval_cached_count: 100 }, {}, E);

// ollamaBodyToOpenAI(body, entropy)
for (const b of [null, 0, "", {}, [], "s", 5]) push("BODY", b, E);
push("BODY", { message: { content: "hi", thinking: "th", tool_calls: [{ function: { name: "f", arguments: { x: 1 } } }] }, done_reason: "stop", model: "m", prompt_eval_count: 3, eval_count: 4 }, E);
push("BODY", { message: { content: "only" }, done_reason: "length", model: "", prompt_eval_count: 0, eval_count: 0 }, E);
push("BODY", { message: { tool_calls: [{ function: { name: "f", arguments: "s" } }] }, done_reason: "tool_calls" }, E);
push("BODY", { message: {}, done_reason: "weird", model: "m2", prompt_eval_count: "x", eval_count: undefined }, E);
push("BODY", { message: { content: "", thinking: "" }, done_reason: "stop" }, E); // empty → content=""
push("BODY", { message: { content: 0 }, done_reason: "stop" }, E); // falsy content → content=""? 0||"" → ""
push("BODY", { message: { content: "x", tool_calls: [{ id: "pre", function: { name: "n", arguments: 42 } }] }, done_reason: "stop", prompt_eval_count: 1, eval_count: 1, prompt_eval_cached_count: 1 }, E);
push("BODY", null, E); // body null → body.message throws? original: body.message||{} → null.message TypeError
push("BODY", undefined, E);

// encode: ollamaToOpenAIResponse args [chunk,state,entropy]; body cases use marker "BODY" first arg → split
const respCases = cases.filter(c => c[0] !== "BODY").map(c => JSON.stringify(c));
const bodyCases = cases.filter(c => c[0] === "BODY").map(c => JSON.stringify([c[1], c[2]]));
writeFileSync(new URL("./inputs-response.jsonl", import.meta.url), respCases.join("\n") + "\n");
writeFileSync(new URL("./inputs-body.jsonl", import.meta.url), bodyCases.join("\n") + "\n");
writeFileSync(new URL("./inputs.jsonl", import.meta.url), [...respCases, ...bodyCases.map(l => JSON.stringify({ fn: "ollamaBodyToOpenAI", args: JSON.parse(l) }))].join("\n") + "\n");
console.log("wrote", respCases.length, "response +", bodyCases.length, "body cases");
