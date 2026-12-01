// Semantic inputs for openai-to-ollama.
// Format: {"fn": "openaiToOllamaRequest", "args": [model, body, stream]}
const cases = [];
const add = (...args) => cases.push({ fn: "openaiToOllamaRequest", args });
const msg = (o) => ({ role: "user", content: "hi", ...o });
const body = (o) => ({ messages: [], ...o });

// body shapes
for (const b of [null, undefined, 5, "s", [], {}, { messages: null }, { messages: "x" }, { messages: 5 }, { messages: {} }]) {
  add("m", b, true);
}
add("m", {}, true); add(5, { messages: [] }, "s");

// messages passthrough (non-array)
add("m", body({ messages: "keepme" }), true);
add("m", body({ messages: 42 }), false);
add("m", body({ messages: null }), true);
add("m", body({ messages: { a: 1 } }), true);
add("m", body({ messages: [] }), true);

// normal messages
add("m", body({ messages: [msg({ role: "user", content: "hello" })] }), true);
add("m", body({ messages: [msg({ role: "system", content: "sys" })] }), true);
add("m", body({ messages: [msg({ role: "developer", content: "dev" })] }), true);
add("m", body({ messages: [msg({ role: "user", content: "" })] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: "" })] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: "" , tool_calls: [] })] }), true);
add("m", body({ messages: [null, 5, "s", {}] }), true);

// normalizeContent: string / array / other
add("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a" }, { type: "text", text: "b" }] })] }), true);
add("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: "a" }, { type: "image", text: "x" }, { type: "text" }, { type: "text", text: "" }, null, 5, { type: "text", text: 5 }] })] }), true);
add("m", body({ messages: [msg({ role: "user", content: [{ type: "text", text: true }, { type: "text", text: [1, 2] }, { type: "text", text: {} }] })] }), true);
add("m", body({ messages: [msg({ role: "user", content: 5 }), msg({ role: "user", content: null }), msg({ role: "user", content: [{ type: "image" }] })] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: [{ type: "image" }] })] }), true);

// images
add("m", body({ messages: [msg({ role: "user", content: "txt", images: undefined })] }), true);
add("m", body({ messages: [msg({ role: "user", content: [
  { type: "text", text: "look" },
  { type: "image_url", image_url: { url: "data:image/png;base64,QQ==" } },
  { type: "image_url", image_url: "data:image/jpeg;base64,RA==" },
  { type: "image_url", image_url: { url: "http://x/y.png" } },
  { type: "image_url", image_url: { url: "data:;base64,x" } },
  { type: "image_url", image_url: { url: "data:a;base64," } },
  { type: "image_url", image_url: { url: "data:a;base64,x\ny" } },
  { type: "image_url" },
  { type: "image_url", image_url: 5 },
  { type: "image_url", image_url: { url: 5 } },
  { type: "image_url", image_url: "" },
  null, 5, "s",
] })] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: [{ type: "image_url", image_url: { url: "data:image/png;base64,QQ==" } }] })] }), true);

// tool messages + toolCallMap
add("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [{ id: "c1", function: { name: "fn" } }] }),
  msg({ role: "tool", tool_call_id: "c1", content: "result" }),
  msg({ role: "tool", tool_call_id: "c2", name: "fallback", content: "r2" }),
  msg({ role: "tool", tool_call_id: "c3", content: "" }),
  msg({ role: "tool", content: "no id no name" }),
] }), true);
add("m", body({ messages: [
  msg({ role: "tool", tool_call_id: "early", content: "r" }),
  msg({ role: "assistant", content: "", tool_calls: [{ id: "early", function: { name: "late" } }] }),
] }), true);
add("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [
    { id: "dup", function: { name: "first" } },
    { id: "dup", function: { name: "second" } },
  ] }),
  msg({ role: "tool", tool_call_id: "dup", content: "r" }),
] }), true);
add("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [{ id: 5, function: { name: "numid" } }, { id: "", function: { name: "empty" } }, { id: "x", function: {} }] }),
  msg({ role: "tool", tool_call_id: 5, content: "r" }),
] }), true);

// assistant tool_calls branch
add("m", body({ messages: [
  msg({ role: "assistant", content: "calling", tool_calls: [
    { id: "c1", index: 2, function: { name: "fn", arguments: '{"a":1}' } },
    { id: "c2", function: { name: "g", arguments: "bad json{" } },
    { id: "c3", function: { name: "h", arguments: "" } },
    { id: "c4", function: { name: "i", arguments: 5 } },
    { id: "c5", function: { name: "j", arguments: { already: "obj" } } },
    { id: "c6", function: { name: "k", arguments: "null" } },
    { id: "c7", function: { name: "l", arguments: "1e999" } },
    { id: "c8", function: { name: "m", arguments: '"str"' } },
    { id: "c9" },
    { function: { name: "noname" } },
    null, 5, "s", {},
  ] }),
] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: "yes" })] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: 5 })] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: {} })] }), true);
add("m", body({ messages: [msg({ role: "assistant", content: [{ type: "text", text: "arr" }], tool_calls: [{ id: "x", function: { name: "f" } }] })] }), true);

// options/tools/tool_choice
add("m", body({ messages: [], temperature: 0.5, max_tokens: 100, top_p: 0.9 }), true);
add("m", body({ messages: [], temperature: null, max_tokens: undefined, top_p: 0 }), true);
add("m", body({ messages: [], tools: [{ type: "function" }], tool_choice: "auto" }), true);
add("m", body({ messages: [], tools: "notarray", tool_choice: "" }), true);
add("m", body({ messages: [], temperature: 0.1 }), false);
add("m", { messages: [], custom: { deep: [1, { x: "y" }] }, another: null }, true, );

console.log(cases.map((c) => JSON.stringify(c)).join("\n"));
