// Semantic inputs for openai-to-cursor-request.
// Format: {"fn": "openaiToCursorRequest", "args": [model, body, stream, credentials]}
const cases = [];
const add = (...args) => cases.push({ fn: "openaiToCursorRequest", args });

const msg = (o) => ({ role: "user", content: "hi", ...o });
const body = (o) => ({ messages: [], ...o });

// body shapes
for (const b of [null, undefined, 5, "s", [], {}, { messages: null }, { messages: "x" }, { messages: 5 }]) {
  add("m", b, true, {});
}
add("m", {}, true, {});
add("m", { messages: [] }, true, {});
add("m", { messages: [null, 5, "s", {}] }, true, {});
add(5, { messages: [] }, "s", null);

// role branches
add("m", body({ messages: [msg({ role: "system", content: "sys" })] }), true, {});
add("m", body({ messages: [msg({ role: "system", content: [{ type: "text", text: "a" }, { type: "text", text: 5 }, { type: "image", text: "x" }, null, "s"] })] }), true, {});
add("m", body({ messages: [msg({ role: "system", content: [{ type: "text", text: "a" }] })] }), true, {});
add("m", body({ messages: [msg({ role: "developer", content: "dev" })] }), true, {});
add("m", body({ messages: [msg({ role: "user", content: "hello" })] }), true, {});
add("m", body({ messages: [msg({ role: "assistant", content: "ans" })] }), true, {});
add("m", body({ messages: [msg({ role: "assistant", content: "" })] }), true, {});
add("m", body({ messages: [msg({ role: "assistant", content: [{ type: "text", text: "part" }] })] }), true, {});
add("m", body({ messages: [msg({ role: "assistant", content: [{ type: "text", text: "part" }, { type: "image_url", image_url: {} }] })] }), true, {});

// tool role messages
add("m", body({ messages: [msg({ role: "tool", tool_call_id: "call_1", content: "result text" })] }), true, {});
add("m", body({ messages: [msg({ role: "tool", tool_call_id: "call_1\nextra", name: "mytool", content: [{ type: "text", text: "r" }] })] }), true, {});
add("m", body({ messages: [msg({ role: "tool", content: "no id" })] }), true, {});
add("m", body({ messages: [msg({ role: "tool", tool_call_id: 5, content: "x" })] }), true, {});

// assistant tool_calls
add("m", body({ messages: [
  msg({ role: "assistant", content: "calling", tool_calls: [
    { id: "call_1", type: "function", function: { name: "fn", arguments: "{}" } },
    { index: 0, id: "call_2", function: { name: "g" } },
    null,
    "s",
    { id: "a\nb", function: { name: "n" } },
  ] }),
  msg({ role: "tool", tool_call_id: "call_1", content: "out" }),
  msg({ role: "tool", tool_call_id: "a", content: "out2" }),
] }), true, {});

// assistant content array with tool_use blocks (Claude shape)
add("m", body({ messages: [
  msg({ role: "assistant", content: [
    { type: "text", text: "let me" },
    { type: "tool_use", id: "tu1", name: "search", input: { q: "x" } },
    { type: "tool_use", id: "tu2", name: "calc" },
    { type: "tool_use" },
    null,
    "s",
  ] }),
  msg({ role: "tool", tool_call_id: "tu1", content: "found" }),
] }), true, {});
add("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "tu9", name: "only" }] }),
] }), true, {});

// user content array: text + tool_result blocks
add("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "t1", name: "f" }] }),
  msg({ role: "user", content: [
    { type: "text", text: "check this" },
    { type: "tool_result", tool_use_id: "t1", content: "res" },
    { type: "tool_result", tool_use_id: "unknown", content: [{ type: "text", text: "nested" }] },
    { type: "image", text: "skip me" },
    null,
    5,
    { type: "text", text: 7 },
  ] }),
] }), true, {});
add("m", body({ messages: [
  msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "t1", content: "only result" }] }),
] }), true, {});
add("m", body({ messages: [
  msg({ role: "user", content: [{ type: "text", text: "" }, { type: "image" }] }),
] }), true, {});
add("m", body({ messages: [
  msg({ role: "user", content: "plain string stays? no - array only branch" }),
] }), true, {});

// extractContent edges
add("m", body({ messages: [msg({ role: "user", content: 5 }), msg({ role: "user", content: null }), msg({ role: "user", content: [{ type: "text", text: "x" }, { type: "text" }, { type: "text", text: null }] })] }), true, {});

// sanitize/escape edges: control chars, xml chars, tool name/id escaping
add("m", body({ messages: [
  msg({ role: "tool", tool_call_id: "id<&>", name: "n<&>", content: "abcd" }),
] }), true, {});
add("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "x<y", name: "a&b", input: { s: "<&>" } }] }),
  msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "x<y", content: "<&>result" }] }),
] }), true, {});

// rest-destructuring strip + extra keys pass through
add("m", body({
  messages: [msg({ role: "user", content: "hi" })],
  user: "strip-me", metadata: { a: 1 }, tool_choice: "auto", stream_options: {}, system: "sys",
  temperature: 0.7, top_p: 0.9, max_tokens: 100, custom: { nested: [1, 2] },
}), true, { ignored: true });
add("m", body({
  messages: [msg({ role: "user", content: "hi" })],
  user: undefined, metadata: undefined, tool_choice: undefined, stream_options: undefined, system: undefined,
}), false, null);

// tool_call_id normalization: newline split, non-string id
add("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [{ id: "call_1\nsecond\nthird", function: { name: "f" } }] }),
  msg({ role: "tool", tool_call_id: "call_1", content: "r" }),
  msg({ role: "tool", tool_call_id: "call_1\nsecond\nthird", content: "r2" }),
] }), true, {});
add("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "tool_use", id: "tu\nid", name: "f" }] }),
  msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "tu", content: "hit" }] }),
  msg({ role: "user", content: [{ type: "tool_result", tool_use_id: "tu\nid", content: "hit2" }] }),
] }), true, {});

// empty/missing tool name fallbacks
add("m", body({ messages: [
  msg({ role: "tool", tool_call_id: "x", name: "", content: "r" }),
  msg({ role: "tool", tool_call_id: "y", name: null, content: "r" }),
] }), true, {});

// JSON.stringify on tool input edge cases
add("m", body({ messages: [
  msg({ role: "assistant", content: [
    { type: "tool_use", id: "j1", name: "f", input: undefined },
    { type: "tool_use", id: "j2", name: "f", input: "str" },
    { type: "tool_use", id: "j3", name: "f", input: [1, "a", null] },
    { type: "tool_use", id: "j4", name: "f", input: { nested: { deep: [true, false] } } },
  ] }),
] }), true, {});

// messages not array but truthy object with length? (Array.isArray guards)
add("m", body({ messages: { length: 1, 0: msg({ role: "user", content: "x" }) } }), true, {});
add("m", body({ messages: "abc" }), true, {});

// assistant tool_calls non-array truthy
add("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: "yes" })] }), true, {});
add("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: [] })] }), true, {});
add("m", body({ messages: [msg({ role: "assistant", content: "c", tool_calls: [null, 5, "s", {}] })] }), true, {});

// meta-map: tool role msg BEFORE assistant declares the call (map built in first pass over ALL messages)
add("m", body({ messages: [
  msg({ role: "tool", tool_call_id: "early", content: "r" }),
  msg({ role: "assistant", content: [{ type: "tool_use", id: "early", name: "late-name" }] }),
] }), true, {});

// duplicate tool_call_ids — last set wins
add("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [
    { id: "dup", function: { name: "first" } },
    { id: "dup", function: { name: "second" } },
  ] }),
  msg({ role: "tool", tool_call_id: "dup", content: "r" }),
] }), true, {});

// normalized-id collision: "a\nb" normalizes to "a"
add("m", body({ messages: [
  msg({ role: "assistant", content: "", tool_calls: [
    { id: "a\nb", function: { name: "nl" } },
    { id: "a", function: { name: "plain" } },
  ] }),
  msg({ role: "tool", tool_call_id: "a", content: "r" }),
] }), true, {});

// content array on assistant with ONLY non-tool blocks + tool_calls present
add("m", body({ messages: [
  msg({ role: "assistant", content: [{ type: "text", text: "t" }], tool_calls: [{ id: "tc", function: { name: "f" } }] }),
] }), true, {});

console.log(cases.map((c) => JSON.stringify(c)).join("\n"));
