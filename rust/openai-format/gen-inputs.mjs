// Input generator for openai-format — covers filterToOpenAIFormat.
import { writeFileSync } from "node:fs";
const out = [];
const add = (fn, args) => out.push({ fn, args });

const U = () => ({ $undefined: true });
const S = (arr) => ({ $utf16: arr });
const N = (s) => ({ $num: s });
const B = (s) => ({ $bigint: s });
const D = (s) => ({ $date: s });
const BY = (a) => ({ $bytes: a });
const BF = (a) => ({ $buffer: a });
const M = (a) => ({ $map: a });
const ST = (a) => ({ $set: a });

const F = "filterToOpenAIFormat";

// ── early return: no/invalid messages ──
const early = [
  {}, { messages: null }, { messages: undefined }, { messages: 0 },
  { messages: "" }, { messages: "x" }, { messages: {} }, { messages: true },
  { messages: [{ role: "user" }], extra: 1 },
  null, undefined, "str", 5, [], true,
  { messages: [] }, // empty array IS truthy → proceeds
];
for (const b of early) add(F, [b]);
add(F, [null, null]); // null body + null opts — body.messages throws first
add(F, [undefined, {}]);
add(F, [{ messages: "notarray" }, { preserveCacheControl: true }]);

// ── role handling ──
const roleCases = [
  [{ role: "developer", content: "dev" }],
  [{ role: "developer", content: [{ type: "text", text: "t", signature: "s", cache_control: { type: "ephemeral" } }] }],
  [{ role: "system", content: "sys" }],
  [{ role: "user", content: "hi" }],
  [{ role: "user", content: "" }],
  [{ role: "user", content: "   " }],
  [{ role: "user", content: " \t\n " }],
  [{ role: "assistant", content: "ok", tool_calls: [{ id: "1" }] }],
  [{ role: "assistant", content: "ok", tool_calls: [] }], // [] truthy → kept
  [{ role: "assistant", content: "ok", tool_calls: null }],
  [{ role: "assistant", content: "" }], // dropped
  [{ role: "tool", content: "" }], // tool always kept
  [{ role: "tool", tool_calls: null }],
  [{ role: "unknown", content: "x" }],
  [{ content: "no-role" }],
  [{}],
  [null],
  [undefined],
  ["string-msg"],
  [5],
];
for (const msgs of roleCases) add(F, [{ messages: msgs }]);

// ── content block filtering ──
const blockMsgs = [
  [{ role: "user", content: [
    { type: "text", text: "a", signature: "sig", cache_control: { type: "ephemeral" } },
    { type: "thinking", thinking: "hmm", signature: "s" },
    { type: "redacted_thinking", data: "x" },
    { type: "image_url", image_url: { url: "u" } },
    { type: "image", source: {} },
    { type: "input_audio", input_audio: {} },
    { type: "audio_url", audio_url: {} },
    { type: "file", file: {} },
    { type: "tool_use", id: "t", name: "n" },
    { type: "tool_result", tool_use_id: "t", content: "r" },
    { type: "mystery", x: 1 },
    { type: "text" }, // no text field
  ] }],
  [{ role: "user", content: [{ type: "thinking" }] }], // all filtered → {text:""}
  [{ role: "user", content: [] }], // empty → {text:""}
  [{ role: "user", content: [null] }], // throws on null.type
  [{ role: "user", content: [undefined] }],
  [{ role: "user", content: ["str-block"] }],
  [{ role: "user", content: [5] }],
  [{ role: "user", content: [{ type: "text", text: "", signature: 1 }] }],
  [{ role: "user", content: [{ type: "TEXT", text: "case" }] }], // case-sensitive
  [{ role: "assistant", content: [{ type: "text", text: "a" }], tool_calls: [{ id: 1 }] }],
];
for (const msgs of blockMsgs) add(F, [{ messages: msgs }]);

// ── preserveCacheControl ──
const ccBody = { messages: [{ role: "user", content: [
  { type: "text", text: "a", cache_control: { type: "ephemeral" }, signature: "s" },
] }] };
add(F, [ccBody]);
add(F, [ccBody, {}]);
add(F, [ccBody, { preserveCacheControl: true }]);
add(F, [ccBody, { preserveCacheControl: 1 }]);
add(F, [ccBody, { preserveCacheControl: "" }]);
add(F, [ccBody, { preserveCacheControl: null }]);
add(F, [ccBody, null]); // throws
add(F, [ccBody, "str"]);
add(F, [ccBody, 5]);
add(F, [ccBody, true]);
add(F, [ccBody, U()]);
add(F, [ccBody, { preserveCacheControl: { $num: "NaN" } }]);
add(F, [ccBody, M([["preserveCacheControl", true]])]); // Map → no string props

// ── tools ──
const toolBodies = [
  { messages: [{ role: "user", content: "hi" }], tools: [] }, // deleted
  { messages: [{ role: "user", content: "hi" }], tools: null },
  { messages: [{ role: "user", content: "hi" }], tools: "x" },
  { messages: [{ role: "user", content: "hi" }], tools: {} },
  { messages: [{ role: "user", content: "hi" }], tools: [
    { type: "function", function: { name: "f", parameters: {} } },
    { type: "function" }, // no function → falls through
    { name: "mytool", description: "does x", input_schema: { type: "object" } },
    { name: "desc-only", description: "d" }, // no schema → but description truthy → converts!
    { name: "schema-only", input_schema: { properties: {} } },
    { name: "", description: "d", input_schema: {} }, // falsy name → next check
    { name: "both", description: "d", input_schema: {}, functionDeclarations: [{ name: "fd" }] }, // name wins
    { functionDeclarations: [
      { name: "fd1", description: "d1", parameters: { type: "object" } },
      { name: "fd2" },
      { description: "no-name" },
    ] },
    { functionDeclarations: [] }, // empty array truthy → maps to nothing → dropped
    { functionDeclarations: "notarray" },
    { type: "other", function: null, name: null },
    null, // throws on .type
    "strtool",
    42,
  ] },
  { messages: [{ role: "user", content: "hi" }], tools: [
    { name: "n", description: 5, input_schema: { a: 1 } }, // String(5)
    { name: "n2", description: { x: 1 }, input_schema: true }, // String({}) → "[object Object]"
    { name: "n3", description: null, input_schema: { a: 1 } }, // null||"" → ""
    { name: "n4", description: U(), input_schema: { a: 1 } }, // String(undefined) → "undefined"
    { name: "n5", description: N("NaN"), input_schema: { a: 1 } }, // String(NaN)
    { name: "n6", description: B("123"), input_schema: { a: 1 } }, // String(123n)
    // $date description omitted: String(Date) embeds the host TZ name —
    // the recording is machine-specific and can't be reproduced portably
    // (port approximates UTC, same as responsesapi-rs; spec UNKNOWN).
    { name: "n8", description: BY([1, 2]), input_schema: { a: 1 } },
    { name: "n9", description: BF([1]), input_schema: { a: 1 } },
    { name: "n10", description: M([]), input_schema: { a: 1 } },
    { name: "n11", description: ST([]), input_schema: { a: 1 } },
    { name: "n12", description: [1, "a"], input_schema: { a: 1 } }, // String(array)
    { name: "n13", description: "ok", input_schema: 0 }, // falsy schema → but description truthy → converts w/ default params
    { name: "n14", description: "", input_schema: {} }, // both falsy → falls to fdecls check → passthrough
  ] },
];
for (const b of toolBodies) add(F, [b]);

// ── tool_choice ──
const tcBodies = [
  { messages: [{ role: "user", content: "hi" }], tool_choice: "auto" },
  { messages: [{ role: "user", content: "hi" }], tool_choice: "none" },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "auto" } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "any" } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "tool", name: "f" } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "tool" } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "tool", name: "" } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "function", function: { name: "f" } } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "AUTO" } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: null },
  { messages: [{ role: "user", content: "hi" }], tool_choice: 0 },
  { messages: [{ role: "user", content: "hi" }], tool_choice: "" },
  { messages: [{ role: "user", content: "hi" }], tool_choice: [] },
  { messages: [{ role: "user", content: "hi" }], tool_choice: ["auto"] },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "any", extra: 1 } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: 5 } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: U() },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "tool", name: 5 } },
  { messages: [{ role: "user", content: "hi" }], tool_choice: { type: "tool", name: { x: 1 } } },
];
for (const b of tcBodies) add(F, [b]);

// ── keep-filter edge: array content after pass 1 ──
const keepBodies = [
  { messages: [{ role: "user", content: [
    { type: "text", text: "   " }, // whitespace → doesn't count
    { type: "image_url", url: "u" }, // non-text → counts
  ] }] },
  { messages: [{ role: "user", content: [
    { type: "text", text: "  " },
    { type: "text", text: "ok" },
  ] }] },
  { messages: [{ role: "user", content: [
    { type: "text", text: "  " },
    { type: "text", text: "   " },
  ] }] }, // all whitespace text → dropped
  { messages: [{ role: "user", content: [
    { type: "text", text: null },
  ] }] }, // text null → ?. → falsy → dropped
  { messages: [{ role: "user", content: [
    { type: "text", text: 5 },
  ] }] }, // .trim not a function → throws
  { messages: [{ role: "user", content: [
    { type: "text" }, // text undefined → falsy
    { type: "text", text: "x" },
  ] }] },
  { messages: [{ role: "user", content: [
    { type: "text", text: S([0x20, 0x20, 0x61]) }, // "  a" utf16 → kept
  ] }] },
  { messages: [{ role: "user", content: [
    { type: "text", text: "\u00A0" }, // nbsp only → trim → empty → dropped
  ] }] },
  { messages: [{ role: "assistant", content: [
    { type: "text", text: "" },
  ], tool_calls: null }] }, // no tool_calls → evaluated → dropped
];
for (const b of keepBodies) add(F, [b]);

// ── exotic bodies/msgs ──
add(F, [{ messages: [{ role: "user", content: "x" }], tools: [{ name: "t", description: "d", input_schema: {} }], tool_choice: { type: "any" } }]);
add(F, [{ messages: "notarray-but-truthy" }]);
add(F, [M([["messages", [{ role: "user", content: "x" }]]])]); // Map body → messages undefined → early return
add(F, [{ messages: [{ role: "user", content: [{ type: "text", text: "a" }] }] }, { preserveCacheControl: true }]);
add(F, [[{ role: "user", content: "arr-body" }]]); // body is array → .messages undefined → return as-is
add(F, [{ messages: [{ role: "user", content: [{ type: "text", text: "a", extra: { deep: [1, { y: 2 }] } }] }] }]);

writeFileSync(new URL("./inputs.jsonl", import.meta.url), out.map((c) => JSON.stringify(c)).join("\n") + "\n");
console.log(`${out.length} cases`);
