// Semantic inputs for claude-to-openai record/diff.
// args: [model, body, stream, credentials, opts]
// credentials unused; opts = {preserveCacheControl?} — sometimes omitted.

const cases = [];
const add = (...args) => cases.push(args);

// --- top-level / body edge cases ---
add("m", null, true, null);                 // body null -> throws
add("m", undefined, true, null);
add("m", {}, true, null);                   // empty body
add("m", { messages: null }, true, null);
add("m", { messages: "abc" }, true, null);  // messages string -> !Array.isArray -> skipped
add("m", { messages: 5 }, true, null);
add("m", { messages: [] }, true, null, {});
add("m", { messages: [] }, true, null, { preserveCacheControl: true });
add("m", { messages: [] }, true, null, { preserveCacheControl: 1 });
add("m", { messages: [] }, true, null, null);   // opts null -> opts.preserveCacheControl throws? null.preserveCacheControl -> TypeError
add("m", { messages: [] }, true, null, "s");    // opts string -> .preserveCacheControl -> undefined ok
add("m", { messages: [] }, true, null, 5);
add(123, { messages: [] }, "s", { cred: 1 });

// --- stream / max_tokens / temperature ---
for (const s of [true, false, undefined, 0, "false", null, {}]) add("m", { messages: [] }, s, null);
add("m", { max_tokens: 100, messages: [] }, true, null);
add("m", { max_tokens: 0, messages: [] }, true, null);            // falsy -> skipped
add("m", { max_tokens: "500", messages: [] }, true, null);        // truthy string -> adjustMaxTokens: "500"||64000 -> "500"; tools? no; thinking? no; "500">64000? relational string->num 500<64000 -> stays "500"?? maxTokens="500" returned as STRING
add("m", { max_tokens: 100, tools: [{ name: "t" }], messages: [] }, true, null);  // tools -> min 32000
add("m", { max_tokens: 100, tools: [], messages: [] }, true, null);               // empty tools -> no bump
add("m", { max_tokens: 100, tools: "x", messages: [] }, true, null);              // non-array tools -> no bump (but body.tools truthy && Array.isArray fails)
add("m", { max_tokens: 40000, thinking: { budget_tokens: 50000 }, messages: [] }, true, null); // budget > max -> +1024 then clamp 64000
add("m", { max_tokens: 70000, messages: [] }, true, null);         // clamp 64000
add("m", { max_tokens: 100, thinking: { budget_tokens: 0 }, messages: [] }, true, null); // budget falsy -> skip
add("m", { temperature: 0 }, { messages: [] }, true, null);
add("m", { temperature: null }, { messages: [] }, true, null);     // !== undefined -> copied null
add("m", { temperature: undefined }, { messages: [] }, true, null);// === undefined -> skipped
add("m", { temperature: "hot" }, { messages: [] }, true, null);

// --- system ---
add("m", { system: "plain system", messages: [] }, true, null);
add("m", { system: "", messages: [] }, true, null);                // falsy -> skipped
add("m", { system: 0, messages: [] }, true, null);
add("m", { system: 5, messages: [] }, true, null);                 // strip(non-string) -> "" -> falsy -> skipped
add("m", { system: ["a", { text: "b" }, { text: 5 }, {}, null], messages: [] }, true, null); // s.text||"" — null s -> s.text THROWS? s=null -> null.text TypeError!
add("m", { system: [{ text: "x-anthropic-billing-header: abc\nrest" }, { text: "keep" }], messages: [] }, true, null);
add("m", { system: [{ text: "X-ANTHROPIC-BILLING-HEADER: v\r\nnext" }], messages: [] }, true, null); // case-insensitive + \r\n
add("m", { system: "x-anthropic-billing-header:no-newline", messages: [] }, true, null);
add("m", { system: "prefix x-anthropic-billing-header: not-at-start", messages: [] }, true, null); // ^ anchor -> kept
add("m", { system: [{ text: "only-billing", cache_control: { type: "ephemeral" } }, { text: "real", cache_control: { type: "ephemeral" } }], messages: [] }, true, null, { preserveCacheControl: true });
add("m", { system: [{ text: "", cache_control: { c: 1 } }, { text: "real" }], messages: [] }, true, null, { preserveCacheControl: true }); // billing-only block -> cache_control moved to prev... systemParts empty -> elif needs length -> skipped? block.cache_control && systemParts.length -> length 0 -> skip
add("m", { system: [{ text: "a", cache_control: { c: 1 } }, { text: "", cache_control: { c: 2 } }], messages: [] }, true, null, { preserveCacheControl: true }); // second billing-only -> moves cc to last part
add("m", { system: [{ text: "a" }, { text: "b" }], messages: [] }, true, null, { preserveCacheControl: true }); // no cache_control anywhere -> some() false -> string join path
add("m", { system: [{ text: "a", cache_control: null }, { text: "" , cache_control: { c: 1 } }], messages: [] }, true, null, { preserveCacheControl: true }); // some() sees truthy cc on second -> parts path; first cc null -> no spread; second empty text + cc + len -> moves cc to parts[0]
add("m", { system: [{}, { text: "x" }], messages: [] }, true, null, { preserveCacheControl: true }); // {} -> s.cache_control undefined; text "" -> strip("") -> "" falsy -> elif cc undefined -> skip
add("m", { system: "str-not-array", messages: [] }, true, null, { preserveCacheControl: true }); // preserveCacheControl but system not array -> string path
add("m", { system: [{ text: "  " }], messages: [] }, true, null); // whitespace text -> strip -> "  " truthy? "  " is truthy string -> pushed? filter(Boolean) keeps "  " -> join -> "  " -> systemContent "  " truthy -> pushed

// --- messages: roles ---
add("m", { messages: [
  { role: "user", content: "hello" },
  { role: "assistant", content: "hi" },
  { role: "system", content: "mid-system" },
  { role: "tool", content: "tool-role-msg" },
  { role: "developer", content: "dev" },
  { role: 5, content: "numrole" },
  { content: "norole" },
  null, 5, "s", {},
] }, true, null);
add("m", { messages: [
  { role: "system", content: [{ type: "text", text: "part1" }, { type: "text", text: "part2" }, { type: "image", source: {} }, "raw", 5, null] },
  { role: "system", content: "plain sys" },
  { role: "system", content: [{ type: "text", text: "  " }] },   // trim empty -> null
  { role: "system", content: [{ type: "text" }] },               // c.text||"" -> "" -> filtered -> "" -> null
  { role: "system", content: 5 },                                // non-array non-string -> [""] -> "" -> null
  { role: "system", content: { type: "text", text: "bare-obj" } }, // object content -> normalized to [obj] BEFORE role check? NO — normalize runs first: content object non-array -> [content] -> systemReminderText array path -> text "bare-obj"
] }, true, null);
add("m", { messages: [{ role: "system", content: { type: "text", text: "bare" } }] }, true, null, { preserveCacheControl: true });

// --- content shapes ---
add("m", { messages: [{ role: "user", content: [{ type: "text", text: "t1" }, { type: "text", text: "t2" }] }] }, true, null);
add("m", { messages: [{ role: "user", content: [{ type: "text", text: "single" }] }] }, true, null); // collapseTextParts -> "single" string
add("m", { messages: [{ role: "user", content: [{ type: "text", text: "single", cache_control: { c: 1 } }] }] }, true, null, { preserveCacheControl: true }); // collapse returns parts array
add("m", { messages: [{ role: "user", content: [{ type: "text", text: "single", cache_control: { c: 1 } }] }] }, true, null); // no preserve -> collapse -> "single"
add("m", { messages: [{ role: "user", content: [] }] }, true, null);   // empty -> {role, content:""}
add("m", { messages: [{ role: "user", content: [{ type: "unknown" }] }] }, true, null); // unrecognized -> parts empty, len!=0 -> null -> skipped
add("m", { messages: [{ role: "user", content: 5 }] }, true, null);    // non-string non-array -> null
add("m", { messages: [{ role: "user", content: null }] }, true, null);
add("m", { messages: [{ role: "user", content: { type: "text", text: "bare-obj-content" } }] }, true, null); // normalized to array
add("m", { messages: [{ role: "user", content: [{}, 5, null, "str"] }] }, true, null); // block null -> block.type THROWS

// --- image blocks ---
add("m", { messages: [{ role: "user", content: [
  { type: "image", source: { type: "base64", media_type: "image/png", data: "QUJD" } },
  { type: "image", source: { type: "url", data: "x" } },
  { type: "image" },
  { type: "image", source: null },
  { type: "image", source: { type: "base64" } },          // data undefined -> encodeDataUri(mime, undefined) -> "data:undefined;base64,undefined"
  { type: "image", source: { type: "base64", media_type: 5, data: [1,2] } }, // ToString coercion
] }] }, true, null);

// --- tool_use / tool_result ---
add("m", { messages: [{ role: "assistant", content: [
  { type: "text", text: "calling" },
  { type: "tool_use", id: "tu1", name: "fn1", input: { a: 1 } },
  { type: "tool_use", id: "tu2", name: "fn2", input: "str-input" },
  { type: "tool_use", id: "tu3", name: "fn3" },                       // input undefined -> {}
  { type: "tool_use", id: "tu4", name: "fn4", input: null },          // null || {} -> {}
  { type: "tool_use", id: "tu5", name: "fn5", input: [1, "x", null] },// array input -> JSON.stringify
  { type: "tool_use", id: "tu6", name: "fn6", input: 1e999 },         // Infinity -> null in JSON
] }] }, true, null);
add("m", { messages: [{ role: "assistant", content: [
  { type: "tool_use", id: "t1", name: "f", input: { x: 1 } },
] }] }, true, null, { preserveCacheControl: true });
add("m", { messages: [{ role: "user", content: [
  { type: "tool_result", tool_use_id: "t1", content: "plain result" },
  { type: "tool_result", tool_use_id: "t2", content: [{ type: "text", text: "r1" }, { type: "text", text: "r2" }, { type: "image", source: { type: "base64", media_type: "image/png", data: "QUJD" } }, "str", 5, null] },
  { type: "tool_result", tool_use_id: "t3", content: [{ type: "text", text: "only-text" }] },
  { type: "tool_result", tool_use_id: "t4", content: [{ type: "unknown", x: 1 }] },   // no text, no images -> JSON.stringify(content)
  { type: "tool_result", tool_use_id: "t5", content: [{ type: "image", source: { type: "base64", media_type: "m", data: "eA==" } }] }, // images only -> textOnly join "" -> images? "" : stringify -> "" (images.length truthy -> "")
  { type: "tool_result", tool_use_id: "t6", content: { obj: 1 } },     // non-string non-array truthy -> JSON.stringify
  { type: "tool_result", tool_use_id: "t7", content: 0 },             // falsy -> resultContent ""
  { type: "tool_result", tool_use_id: "t8", content: null },
  { type: "tool_result", tool_use_id: "t9" },                          // content undefined -> falsy -> ""
  { type: "text", text: "extra user text" },                          // parts -> toolResults + user msg
] }] }, true, null);
add("m", { messages: [{ role: "user", content: [
  { type: "tool_result", tool_use_id: "solo", content: "only" },
] }] }, true, null); // toolResults only -> return toolResults (role tool msg from user role!)

// --- fixMissingToolResponsesOpenAI ---
add("m", { messages: [
  { role: "assistant", content: [{ type: "tool_use", id: "a1", name: "f", input: {} }, { type: "tool_use", id: "a2", name: "g", input: {} }] },
  { role: "user", content: [{ type: "tool_result", tool_use_id: "a1", content: "r1" }] },
] }, true, null); // a2 missing -> inserted after contiguous tool msgs
add("m", { messages: [
  { role: "assistant", content: [{ type: "tool_use", id: "b1", name: "f", input: {} }] },
  { role: "user", content: "interruption" },
  { role: "user", content: [{ type: "tool_result", tool_use_id: "b1", content: "late" }] },
] }, true, null); // tool result NOT immediately after -> insertPosition=i+1 before interruption
add("m", { messages: [
  { role: "assistant", content: [{ type: "tool_use", id: "c1", name: "f", input: {} }] },
  { role: "assistant", content: [{ type: "tool_use", id: "c2", name: "g", input: {} }] },
] }, true, null); // consecutive assistants w/ tool_calls
add("m", { messages: [
  { role: "assistant", content: "text only, no tool_calls" },
] }, true, null);
add("m", { messages: [
  { role: "assistant", content: [{ type: "tool_use", id: "d1", name: "f", input: {} }] },
  { role: "tool", tool_call_id: "d1", content: "already-openai-tool" },  // role tool -> user path? role TOOL -> ROLE.USER! content string -> {role:user}
] }, true, null);

// --- tools ---
add("m", { messages: [], tools: [
  { name: "t1", description: "d1", input_schema: { type: "object" } },
  { name: "t2" },
  { name: "t3", description: 5, input_schema: null },
  { description: "no-name" },
  null, 5,
] }, true, null);
add("m", { messages: [], tools: "x" }, true, null);
add("m", { messages: [], tools: [] }, true, null);   // empty array -> result.tools = [] (map of empty)
add("m", { messages: [{ role: "user", content: "x" }], tools: [{ name: "t" }] }, true, null);

// --- tool_choice ---
for (const tc of ["auto", "none", "required", "any", "tool", { type: "auto" }, { type: "any" }, { type: "tool", name: "fn" }, { type: "weird" }, 5, {}, { type: "tool" }]) {
  add("m", { messages: [], tool_choice: tc }, true, null);
}
add("m", { messages: [], tool_choice: null }, true, null);   // falsy -> skipped
add("m", { messages: [], tool_choice: "" }, true, null);     // falsy -> skipped
add("m", { messages: [], tool_choice: 0 }, true, null);

// --- reasoning fields ---
add("m", { messages: [], reasoning_effort: "high" }, true, null);
add("m", { messages: [], reasoning_effort: null }, true, null);          // !== undefined -> null copied!
add("m", { messages: [], reasoning_effort: undefined, output_config: { effort: "low" } }, true, null);
add("m", { messages: [], output_config: { effort: "med" } }, true, null);
add("m", { messages: [], output_config: null, reasoning: { effort: "min" } }, true, null);
add("m", { messages: [], reasoning: { effort: "max", other: 1 } }, true, null); // reasoning copied raw too
add("m", { messages: [], reasoning: null }, true, null);                // !== undefined -> null copied; ?.effort -> undefined
add("m", { messages: [], reasoning_effort: "h", output_config: { effort: "l" }, reasoning: { effort: "m" } }, true, null); // first wins

// --- kitchen sink ---
add("claude-opus", {
  max_tokens: 8192, temperature: 0.7,
  system: [{ type: "text", text: "You are helpful.", cache_control: { type: "ephemeral" } }],
  messages: [
    { role: "user", content: [{ type: "text", text: "weather?" }, { type: "image", source: { type: "base64", media_type: "image/png", data: "iVBOR" } }] },
    { role: "assistant", content: [{ type: "text", text: "Checking." }, { type: "tool_use", id: "w1", name: "get_weather", input: { city: "Hanoi" } }] },
    { role: "user", content: [{ type: "tool_result", tool_use_id: "w1", content: [{ type: "text", text: "sunny 30C" }] }, { type: "text", text: "thanks" }] },
    { role: "system", content: "btw be brief" },
  ],
  tools: [{ name: "get_weather", description: "weather", input_schema: { type: "object" } }],
  tool_choice: { type: "auto" },
  reasoning_effort: "high",
}, true, { session: 1 }, { preserveCacheControl: true });

import { writeFileSync } from "node:fs";
const lines = cases.map((a) => JSON.stringify({ fn: "claudeToOpenAIRequest", args: a }));
writeFileSync(new URL("./gen-cases.jsonl", import.meta.url), lines.join("\n") + "\n");
console.log(cases.length, "cases");
