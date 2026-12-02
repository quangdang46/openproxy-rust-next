// Semantic inputs for openai-to-commandcode record/diff.
// args: [model, body, stream, credentials, entropy]
// entropy = { now: <ms epoch>, uuid: <string> } — replaces Date/randomUUID.

const E = { now: 1767225600000, uuid: "123e4567-e89b-42d3-a456-426614174000", cwd: "/work/repo", platform: "linux" }; // 2026-01-01T00:00:00Z
const E2 = { now: 951782400000, uuid: "ffffffff-ffff-4fff-8fff-ffffffffffff", cwd: "C:\repo dir", platform: "win32" }; // 2000-02-29T00:00:00Z

const cases = [];
const add = (...args) => cases.push(args);

// --- top-level / body edge cases ---
add("m", null, true, null, E);                       // body null -> throws
add("m", undefined, true, null, E);                  // body undefined -> throws
add("m", {}, true, null, E);                         // empty body -> defaults
add("m", { messages: null }, true, null, E);         // messages null -> for-of throws
add("m", { messages: "abc" }, true, null, E);        // messages string -> iterates chars -> m="a" truthy, role undefined -> user path? "a".role undefined -> user, content undefined -> [{text:""}]
add("m", { messages: 5 }, true, null, E);            // messages number -> for-of throws
add("m", { messages: {} }, true, null, E);           // messages object -> not iterable throws
add(123, { messages: [] }, true, null, E);           // non-string model
add(null, { messages: [] }, true, null, E);          // null model

// --- stream flag ---
add("m", { messages: [] }, false, null, E);
add("m", { messages: [] }, 0, null, E);              // stream !== false -> true
add("m", { messages: [] }, null, null, E);           // null -> true
add("m", { messages: [] }, "false", null, E);        // string -> true
add("m", { messages: [] }, undefined, null, E);      // undefined -> true

// --- system messages ---
add("m", { messages: [{ role: "system", content: "sys1" }, { role: "system", content: [{ type: "text", text: "sys2" }, { text: "sys3" }, "plain", 5, null] }, { role: "system", content: "" }, { role: "system", content: 42 }] }, true, null, E);
add("m", { messages: [{ role: "system", content: [{ text: "only-nonstring-typed" }] }] }, true, null, E); // text not string -> skipped -> flatten "" -> not pushed
add("m", { messages: [{ role: "system", content: [{ type: "text" }] }] }, true, null, E); // no text prop -> skipped

// --- user messages / content shapes ---
add("m", { messages: [{ role: "user", content: "hello" }] }, true, null, E);
add("m", { messages: [{ role: "user", content: [{ type: "text", text: "t1" }, "raw", { text: "t2" }, { type: "text", text: 5 }, 7, null, true] }] }, true, null, E);
add("m", { messages: [{ role: "user", content: [{ type: "text" }] }] }, true, null, E); // empty -> [{text:""}]
add("m", { messages: [{ role: "user", content: [] }] }, true, null, E);
add("m", { messages: [{ role: "user", content: 123 }] }, true, null, E);  // -> String(123)
add("m", { messages: [{ role: "user", content: { a: 1 } }] }, true, null, E); // object -> String -> "[object Object]"
add("m", { messages: [{ role: "user" }] }, true, null, E);               // content undefined -> [{text:""}]
add("m", { messages: [{ role: "developer", content: "dev->user" }, { role: "weird", content: "x" }] }, true, null, E);
add("m", { messages: [null, undefined, 0, "", false, NaN ? 0 : 0, {}, { role: "user", content: "after-nulls" }] }, true, null, E);

// --- images ---
add("m", { messages: [{ role: "user", content: [
  { type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } },
  { type: "image_url", image_url: "data:image/jpeg;base64,REVG" },
  { type: "image_url", image_url: { url: "https://x/y.png" } },          // not data uri -> dropped
  { type: "image_url" },                                                 // no url -> parseDataUri(undefined) -> null
  { type: "image", image: "data:image/gif;base64,R0lG" },
  { type: "image", image: "data:image/png;base64,QUJD", mimeType: "image/webp" }, // mimeType wins
  { type: "image", image: "not-a-data-uri", source: { type: "base64", data: "aGk=", media_type: "image/jpeg" } }, // source path
  { type: "image", source: { type: "url", data: "x" } },                 // source not base64 -> dropped (no text)
  { type: "image", image: "data:bad" , text: "fallback-text" },          // image fails, text fallback
] }] }, true, null, E);
add("m", { messages: [{ role: "user", content: [{ type: "image", image: "data:image/png;base64,QUJD" }] }] }, true, null, E); // parsed.mimeType used when mimeType absent
add("m", { messages: [{ role: "user", content: [{ type: "image", image: "data:image/png;base64,QUJD" , source: {type:"base64",data:"eA=="} }] }] }, true, null, E); // image data: wins over source

// --- assistant messages ---
add("m", { messages: [{ role: "assistant", content: "answer" }] }, true, null, E);
add("m", { messages: [{ role: "assistant", content: [{ type: "text", text: "part" }, "str", { text: "t2" }, 5] }] }, true, null, E);
add("m", { messages: [{ role: "assistant", reasoning_content: "think1", content: "a" }] }, true, null, E);
add("m", { messages: [{ role: "assistant", thought: "think2", reasoning_content: "rc-wins" }] }, true, null, E);
add("m", { messages: [{ role: "assistant", reasoning: "think3" }] }, true, null, E);
add("m", { messages: [{ role: "assistant", reasoning_content: "   " }] }, true, null, E); // trim empty -> no reasoning block -> empty content
add("m", { messages: [{ role: "assistant", reasoning_content: 42 }] }, true, null, E);     // non-string rc -> skipped
add("m", { messages: [{ role: "assistant", content: "" }] }, true, null, E);               // empty -> [{text:""}]
add("m", { messages: [{ role: "assistant", content: [{ text: "x" }] }] }, true, null, E); // flattenText array path

// --- assistant tool_calls ---
add("m", { messages: [{ role: "assistant", content: "", tool_calls: [
  { id: "call_1", type: "function", function: { name: "fn1", arguments: "{\"a\":1}" } },
  { id: "call_2", function: { name: "fn2", arguments: { already: "object" } } },
  { id: "call_3", function: { name: "fn3", arguments: "not json{{{" } },
  { id: "call_4", function: { name: "fn4", arguments: "[1,2]" } },
  { id: "call_5", function: { name: "fn5", arguments: "\"str\"" } },
  { id: "call_6", function: { name: "fn6", arguments: "" } },
  { id: "call_7", function: { name: "fn7", arguments: "   " } },
  { id: "call_8", function: { name: "fn8" } },                                          // arguments undefined -> tc.input undefined -> safeParseJson(undefined) -> {}
  { id: "call_9", name: "flat-name", input: { k: 1 } },                                // no function -> fn={} -> name from tc.name, input from tc.input
  { id: "call_10", function: null, name: "n", input: "raw" },                           // tc.function null -> fn={} -> input "raw" non-string? "raw" is string -> parsed
  null, 5, "x",
] }] }, true, null, E);
add("m", { messages: [{ role: "assistant", tool_calls: "not-array" }] }, true, null, E); // non-array -> skipped
add("m", { messages: [{ role: "assistant", tool_calls: [] }] }, true, null, E);

// --- tool role messages ---
add("m", { messages: [
  { role: "assistant", tool_calls: [{ id: "c1", function: { name: "lookup" } }, { id: "c2", name: "flat" }] },
  { role: "tool", tool_call_id: "c1", content: "result text" },
  { role: "tool", tool_call_id: "c2", content: [{ type: "text", text: "r2" }, "s", { text: "t" }] },
  { role: "tool", tool_call_id: "cX", content: "unknown id", name: "explicit-name" },
  { role: "tool", tool_call_id: "cX", content: "no name -> map miss -> unknown" },
  { role: "tool", content: "no id no name" },
  { role: "tool", tool_call_id: "c1", content: "err", is_error: true },
  { role: "tool", tool_call_id: "c1", content: "err2", status: "error" },
  { role: "tool", tool_call_id: "c1", content: "err3", is_error: 1, status: "ok" },
  { role: "tool", tool_call_id: 0, content: "falsy id", name: "n0" },
  { role: "tool", name: "", tool_call_id: "c1", content: "empty name falls to map" },
] }, true, null, E);
add("m", { messages: [{ role: "tool", tool_call_id: { toString: () => "obj" }, content: "x" }] }, true, null, E); // map.get(object) miss; toolCallId raw object
add("m", { messages: [{ role: "tool", name: 0, tool_call_id: "zz", content: "x" }] }, true, null, E);              // name 0 falsy -> map/unknown

// --- params: max_tokens / temperature / top_p / effort ---
add("m", { messages: [], max_tokens: 100 }, true, null, E);
add("m", { messages: [], max_output_tokens: 200 }, true, null, E);
add("m", { messages: [], max_tokens: null, max_output_tokens: 50 }, true, null, E);
add("m", { messages: [], max_tokens: 0 }, true, null, E);                            // ?? keeps 0
add("m", { messages: [], max_tokens: "4096" }, true, null, E);
add("m", { messages: [], temperature: 0 }, true, null, E);                          // ?? keeps 0
add("m", { messages: [], temperature: null }, true, null, E);                       // null -> 0.3
add("m", { messages: [], temperature: "hot" }, true, null, E);
add("m", { messages: [], top_p: 0.9 }, true, null, E);
add("m", { messages: [], top_p: null }, true, null, E);                             // != null fails -> omitted
add("m", { messages: [], top_p: 0 }, true, null, E);
add("m", { messages: [], reasoning_effort: "high" }, true, null, E);
add("m", { messages: [], reasoning_effort: "", output_config: { effort: "low" } }, true, null, E); // "" ?? keeps "" -> falsy -> no param? effort="" -> `effort &&` fails -> omitted; output_config NOT consulted (?? only nullish)
add("m", { messages: [], reasoning_effort: null, output_config: { effort: "medium" } }, true, null, E);
add("m", { messages: [], reasoning_effort: null, output_config: null, reasoning: { effort: "minimal" } }, true, null, E);
add("m", { messages: [], reasoning_effort: null, output_config: { effort: null }, reasoning: "not-object" }, true, null, E); // reasoning string -> effort null
add("m", { messages: [], reasoning_effort: 5, output_config: { effort: "x" } }, true, null, E);   // 5 truthy non-string -> `effort && typeof === string` fails -> omitted
add("m", { messages: [], reasoning: null }, true, null, E);                          // typeof null === "object" -> reasoning?.effort -> undefined->null... wait: `typeof body.reasoning === "object"` true for null -> body.reasoning?.effort -> undefined -> ?? chain -> effort=null? Actually `??` : reasoning_effort ?? output_config?.effort ?? (cond ? ...?.effort : null) -> null
add("m", { messages: [], reasoning_effort: "  " }, true, null, E);                   // whitespace string truthy -> emitted as-is

// --- tools ---
add("m", { messages: [], tools: [
  { type: "function", function: { name: "f1", description: "d1", parameters: { type: "object", properties: {} } } },
  { type: "function", function: { name: "f2" } },                                   // parameters undefined -> {type:"object"}
  { type: "function", function: { name: "f3", parameters: null } },                 // null || -> {type:"object"}
  { type: "function" },                                                             // no .function -> skip (t.function falsy)
  { type: "function", function: null },
  { name: "plain", description: "pd", input_schema: { type: "object" } },
  { name: "plain2", parameters: { type: "array" } },                                // input_schema absent -> parameters
  { name: "plain3", input_schema: null, parameters: { p: 1 } },                     // input_schema null falsy -> parameters
  { name: "plain4" },                                                               // no schema -> skipped
  { description: "no name" },
  null, false, 0,
] }, true, null, E);
add("m", { messages: [], tools: [] }, true, null, E);                               // empty -> undefined -> omitted
add("m", { messages: [], tools: "nope" }, true, null, E);                           // non-array -> undefined
add("m", { messages: [], tools: [{ type: "function", function: { name: "only" } }] }, true, null, E);
add("m", { messages: [], tools: [null, { name: "x", input_schema: {} }] }, true, null, E);

// --- credentials / session uuid ---
add("m", { messages: [] }, true, { _clientSessionId: "sess-123" }, E);               // sha256 path
add("m", { messages: [] }, true, { _clientSessionId: "" }, E);                      // falsy -> uuid
add("m", { messages: [] }, true, { _clientSessionId: 0 }, E2);                      // falsy -> uuid
add("m", { messages: [] }, true, { _clientSessionId: 42 }, E);                      // truthy number -> String(42) sha256
add("m", { messages: [] }, true, { _clientSessionId: { toString: () => "obj-s" } }, E); // object -> String -> "[object Object]"? toString custom -> "obj-s"
add("m", { messages: [] }, true, null, E);                                          // credentials null -> uuid
add("m", { messages: [] }, true, undefined, E);
add("m", { messages: [] }, true, "str-cred", E);                                    // primitive -> ?._clientSessionId -> undefined -> uuid
add("m", { messages: [] }, true, { other: 1 }, E);

// --- entropy edges ---
add("m", { messages: [] }, true, null, { now: 0, uuid: "u", cwd: "/x", platform: "linux" });                       // epoch -> 1970-01-01
add("m", { messages: [] }, true, null, { now: -62167219200000, uuid: "u", cwd: "/x", platform: "linux" });         // year 0
add("m", { messages: [] }, true, null, { now: 253402300800000, uuid: "u", cwd: "/x", platform: "linux" });         // year 10000 -> toISOString throws? +010000-... actually valid -> slice(0,10) = "+010000-01"? edge
add("m", { messages: [] }, true, null, { now: NaN, uuid: "u", cwd: "/x", platform: "linux" });                     // Invalid Date -> toISOString RangeError
add("m", { messages: [] }, true, { _clientSessionId: "s" }, { now: 1767225600000, cwd: "/x", platform: "linux" }); // uuid undefined but sessionId truthy -> sha path doesn't need uuid

// --- combined kitchen sink ---
add("claude-sonnet", {
  messages: [
    { role: "system", content: "You are helpful." },
    { role: "user", content: [{ type: "text", text: "hi" }, { type: "image_url", image_url: { url: "data:image/png;base64,iVBOR" } }] },
    { role: "assistant", content: "Let me check.", reasoning_content: "need tool", tool_calls: [{ id: "t1", type: "function", function: { name: "get_weather", arguments: "{\"city\":\"Hanoi\"}" } }] },
    { role: "tool", tool_call_id: "t1", content: "sunny 30C" },
    { role: "assistant", content: [{ type: "text", text: "It's sunny." }] },
  ],
  tools: [{ type: "function", function: { name: "get_weather", description: "weather", parameters: { type: "object" } } }],
  max_tokens: 8192, temperature: 0.7, top_p: 0.95, reasoning_effort: "high",
}, false, { _clientSessionId: "conversation-42" }, E2);

// write args jsonl: {"fn":"openaiToCommandCodeRequest","args":[...]}
import { writeFileSync } from "node:fs";
const lines = cases.map((a) => JSON.stringify({ fn: "openaiToCommandCodeRequest", args: a }));
writeFileSync(new URL("./gen-cases.jsonl", import.meta.url), lines.join("\n") + "\n");
console.log(cases.length, "cases");
