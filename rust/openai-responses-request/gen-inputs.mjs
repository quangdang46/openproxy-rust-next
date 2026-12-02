// Semantic inputs for openai-responses.js record/diff.
// args: [model, body, stream, credentials, entropy]
// entropy = { now: <ms epoch> } — replaces Date.now() inside
// clampResponsesCallId's wrapper (only used by the chat→responses direction).

const E = { now: 1767225600000 }; // 2026-01-01T00:00:00Z
const E2 = { now: 951782400000 }; // 2000-02-29T00:00:00Z

const cases = [];
const add = (fn, ...args) => cases.push({ fn, args: [...args, E] });
const A = "openaiResponsesToOpenAIRequest";
const B = "openaiToOpenAIResponsesRequest";

// ============ A: Responses API -> Chat Completions ============

// body edge cases
add(A, "m", null, true, null);
add(A, "m", undefined, true, null);
add(A, "m", {}, true, null);                       // no input -> return body
add(A, "m", { input: null }, true, null);          // falsy input -> return body
add(A, "m", { input: "" }, true, null);            // empty string -> falsy -> return body
add(A, "m", { input: 0 }, true, null);
add(A, "m", { input: "plain string input" }, true, null);
add(A, "m", { input: [] }, true, null);
add(A, "m", { input: {} }, true, null);            // normalizeResponsesInput may return null -> return body
add(A, "m", { input: [null, undefined, 0, "", false] }, true, null);
add(A, "m", { input: "x", instructions: "sys prompt" }, true, null);
add(A, "m", { input: "x", instructions: 42 }, true, null);
add(A, "m", { input: "x", instructions: "" }, true, null);

// message items — content mapping
add(A, "m", { input: [
  { type: "message", role: "user", content: [
    { type: "input_text", text: "hello" },
    { type: "output_text", text: "world" },
    { type: "input_image", image_url: "data:image/png;base64,AA==", detail: "high" },
    { type: "input_image", file_id: "file-123" },
    { type: "input_image" },
    { type: "mystery", keep: 1 },
    "raw-string-part",
    null,
  ]},
] }, true, null);
add(A, "m", { input: [
  { type: "message", role: "assistant", content: "plain string content" },
  { type: "message", role: "user", content: "user str" },
  { type: "message", role: "assistant", content: [{ type: "output_text", text: "a1" }] },
  { role: "user", content: "no-type role fallback" },   // itemType via item.role
  { type: "message", content: "no role" },              // role undefined -> msg.role undefined
  { type: "message", role: 42, content: "numeric role" },
] }, true, null);
add(A, "m", { input: [
  { type: "message", role: "assistant", content: null },
  { type: "message", role: "user", content: undefined },
] }, true, null);

// function_call / custom_tool_call
add(A, "m", { input: [
  { type: "function_call", call_id: "call_1", name: "get_weather", arguments: '{"city":"HCM"}' },
  { type: "function_call", call_id: "call_2", name: "  ", arguments: "{}" },   // blank name -> skip (after assistant msg created!)
  { type: "function_call", name: "no_call_id" },                                // name ok, call_id undefined
  { type: "custom_tool_call", call_id: "c9", name: "my_custom", input: "raw input string" },
  { type: "custom_tool_call", call_id: "c10", name: "obj_input", input: { a: 1 } },
  { type: "custom_tool_call", call_id: "c11", name: "nil_input", input: null },
  { type: "function_call", call_id: "c12", name: "obj_args", arguments: { x: 1 } },
  { type: "function_call", call_id: "c13", name: "nil_args", arguments: null },
] }, true, null);
add(A, "m", { input: [
  { type: "reasoning", summary: [{ type: "summary_text", text: "thinking about it" }] },
  { type: "function_call", call_id: "r1", name: "toolA", arguments: "{}" },
  { type: "reasoning", content: [{ text: "c1" }, { text: "c2" }], encrypted_content: "ENC1" },
  { type: "message", role: "assistant", content: "after reasoning" },
  { type: "reasoning", encrypted_content: "ENC2" },
  { type: "message", role: "user", content: "clears pending" },
] }, true, null);

// function_call_output / custom_tool_call_output
add(A, "m", { input: [
  { type: "function_call", call_id: "f1", name: "t", arguments: "{}" },
  { type: "function_call_output", call_id: "f1", output: "result text" },
  { type: "function_call_output", call_id: "f2", output: { nested: true } },
  { type: "function_call_output", call_id: "f3", output: 42 },
  { type: "custom_tool_call_output", call_id: "f4", output: [1, 2] },
] }, true, null);

// additional_tools
add(A, "m", { input: [
  { type: "additional_tools", tools: [{ type: "function", name: "extra1" }, { type: "custom", name: "extra2" }] },
  { type: "additional_tools", tools: "not-array" },
  { type: "additional_tools" },
] }, true, null);

// reasoning edge shapes
add(A, "m", { input: [
  { type: "reasoning", summary: "not-array" },
  { type: "reasoning", summary: [null, { text: "s1" }, { text: 5 }, "raw"] },
  { type: "reasoning", content: "not-array" },
  { type: "reasoning", encrypted_content: 123 },          // non-string -> ignored
  { type: "reasoning", encrypted_content: "" },           // empty -> ignored
  { type: "function_call", call_id: "z", name: "n", arguments: "{}" },
] }, true, null);

// tools conversion
add(A, "m", { input: [], tools: [
  { type: "function", function: { name: "already_chat", description: "d", parameters: { type: "object" }, strict: true } },
  { type: "function", name: "resp_fn", description: "rd", parameters: { type: "object", properties: { a: {} } }, strict: false },
  { type: "custom", name: "cust", description: "cd", format: { syntax: "python", definition: "def f()" } },
  { type: "custom", name: "cust2" },
  { type: "function" },                                                     // no name -> null
  { type: "function", name: "" },                                          // empty name -> null
  { type: "function", name: "   " },                                       // blank -> null
  { name: "hosted_no_type" },                                               // no type but name? -> treated as resp fn? tool.type check
  { type: "web_search_preview" },                                          // hosted, no name -> null
] }, true, null);
add(A, "m", { input: [], tools: "not-array" }, true, null);
add(A, "m", { input: [], tools: [null, 5, "x"] }, true, null);

// max_output_tokens / reasoning / cleanup fields
add(A, "m", { input: "x", max_output_tokens: 100 }, true, null);
add(A, "m", { input: "x", max_output_tokens: 100, max_tokens: 50 }, true, null);
add(A, "m", { input: "x", reasoning: { effort: "high" } }, true, null);
add(A, "m", { input: "x", reasoning: { effort: 5 } }, true, null);
add(A, "m", { input: "x", reasoning: "str" }, true, null);
add(A, "m", { input: "x", include: ["a"], prompt_cache_key: "pk", store: false, client_metadata: { k: 1 } }, true, null);
add(A, "m", { input: "x", extra_field: "kept?" }, true, null);   // result = {...body} keeps unknown fields

// stream/credentials irrelevant but pass variety
add(A, "m", { input: "x" }, false, null);
add(A, "m", { input: "x" }, "yes", { rawHeaders: {} });
add(A, 123, { input: "x" }, true, null);
add(A, null, { input: "x" }, true, null);
add(A, {}, { input: "x" }, true, null);
add(A, "m", { input: [{ type: "message", role: "assistant", content: [{ type: "output_text", text: "t" }] }], tools: [{ type: "custom", name: "c1" }] }, true, null);

// ============ B: Chat Completions -> Responses API ============

// body.input passthrough branch
add(B, "m", { input: [{ type: "message", role: "user", content: "already responses" }] }, true, null);
add(B, "m", { input: "string-input", messages: [{ role: "user", content: "ignored?" }] }, true, null);
add(B, "m", { input: [], max_tokens: 10, max_completion_tokens: 20, max_output_tokens: 30 }, true, null);
add(B, "m", { input: [], max_tokens: 10 }, true, null);
add(B, "m", { input: [], max_completion_tokens: 20 }, true, null);
add(B, "m", { input: [], max_output_tokens: 5, max_tokens: 10 }, true, null); // max_output_tokens wins

// system/developer -> instructions
add(B, "m", { messages: [
  { role: "system", content: "sys string" },
  { role: "developer", content: [{ text: "d1" }, { content: "d2" }, { text: 5 }, "raw", null] },
  { role: "system", content: "second sys ignored" },
  { role: "user", content: "hi" },
] }, true, null);
add(B, "m", { messages: [
  { role: "system", content: [{ type: "text", text: "t1" }, { content: "c1" }] },
  { role: "assistant", content: "a" },
] }, true, null);
add(B, "m", { messages: [] }, true, null);                 // no system -> instructions ""
add(B, "m", {}, true, null);                               // messages undefined -> []
add(B, "m", { messages: null }, true, null);               // messages null -> []
add(B, "m", { messages: "abc" }, true, null);              // string -> for-of chars
add(B, "m", { messages: 5 }, true, null);                  // throws

// user/assistant content shapes
add(B, "m", { messages: [
  { role: "user", content: "plain" },
  { role: "assistant", content: [
    { type: "text", text: "a-text" },
    { type: "image_url", image_url: { url: "https://x/i.png", detail: "low" } },
    { type: "image_url", image_url: "https://x/j.png" },
    { type: "image_url", image_url: { url: "u" } },        // detail undefined -> "auto"
    { type: "input_image", image_url: "keep-me", detail: "x" },  // already responses shape -> passthrough c
    { type: "mystery", text: "has text" },
    { type: "mystery2", content: "has content" },
    { type: "mystery3" },                                  // no text/content -> JSON.stringify
    "raw-part",
    null,
  ]},
  { role: "assistant", content: null },                     // content null -> [] -> skipped
  { role: "assistant", tool_calls: [{ id: "call_abc", type: "function", function: { name: "do_thing", arguments: '{"a":1}' } }] },
  { role: "assistant", tool_calls: [
    { id: "c1", function: { name: "  padded  ", arguments: "args" } },
    { id: "c2", function: { name: "", arguments: "skip me" } },       // blank -> skip
    { id: "c3", function: { arguments: "no name" } },                  // missing name -> skip
    { id: "c4", function: { name: 42, arguments: "numeric name" } },   // non-string name -> skip
    { function: { name: "no id", arguments: {} } },                    // id undefined -> clamp
  ]},
  { role: "tool", tool_call_id: "call_abc", content: "tool output" },
  { role: "tool", tool_call_id: "t2", content: { complex: [1, 2] } },
  { role: "tool", content: "no tool_call_id" },
] }, true, null);
add(B, "m", { messages: [
  { role: "assistant", reasoning_content: "chain of thought", content: "answer" },
  { role: "assistant", encrypted_content: "ENC_blob", content: "a2" },
  { role: "assistant", reasoning_encrypted_content: "ENC2", content: "a3" },
  { role: "assistant", reasoning: { encrypted_content: "ENC3" }, content: "a4" },
  { role: "assistant", reasoning_details: [{ text: "d1" }, { content: "d2" }, {}], content: "a5" },
  { role: "assistant", reasoning: "plain reasoning string", content: "a6" },
  { role: "assistant", content: "no reasoning at all" },
] }, true, null);
add(B, "m", { messages: [
  { role: "assistant", reasoning_content: "   ", encrypted_content: "", content: "ws-only" },  // blank+empty -> no item
  { role: "assistant", reasoning_content: "", content: "empty rc" },                              // "" falsy trim -> check
] }, true, null);

// tools conversion (chat -> responses)
add(B, "m", { messages: [{ role: "user", content: "hi" }], tools: [
  { type: "function", function: { name: "fn1", description: "d", parameters: { type: "object" }, strict: true } },
  { type: "function", function: { name: "  fn2  ", description: 5, parameters: null } },
  { type: "function", function: { name: "", description: "skip" } },
  { type: "function", function: { name: "x".repeat(200), parameters: { type: "object" } } },   // slice 128
  { type: "function" },                                                                        // no function -> crash? tool.function?.name safe -> name "" -> null
  { type: "custom", name: "passthrough" },                                                     // non-function type -> returned as-is
  "bare-string-tool",
  null,
] }, true, null);
add(B, "m", { messages: [], tools: "not-array" }, true, null);
add(B, "m", { messages: [], tools: [] }, true, null);

// field passthrough
add(B, "m", { messages: [{ role: "user", content: "hi" }], temperature: 0.5, top_p: 0.9, reasoning: { effort: "low" }, reasoning_effort: "high", service_tier: "auto", prompt_cache_key: "pk" }, true, null);
add(B, "m", { messages: [{ role: "user", content: "hi" }], temperature: undefined, max_tokens: undefined }, true, null);

// model variety + stream/credentials
add(B, "gpt-5", { messages: [{ role: "user", content: "hi" }] }, true, null);
add(B, "m", { messages: [{ role: "user", content: "hi" }] }, false, null);
add(B, null, { messages: [] }, true, null);
add(B, 42, null, true, null);                                  // body null -> body.messages throws? body null -> body.input throws first
add(B, "m", null, true, null);                                 // body null -> throws

// entropy sensitivity: clampResponsesCallId uses now for missing/invalid ids
add(B, "m", { messages: [{ role: "assistant", tool_calls: [{ id: null, function: { name: "t", arguments: "{}" } }] }, { role: "tool", tool_call_id: undefined, content: "x" }] }, true, null);

console.log(cases.map((c) => JSON.stringify(c)).join("\n"));
