// Semantic inputs for openai-to-kiro-request record/diff.
// args: [model, body, stream, credentials, entropy]
// entropy = { now: <ms epoch>, uuid: <string> } — replaces Date()/uuidv4().
//
// NONDETERMINISM GUARD: every case MUST resolve a deterministic session id —
// credentials.rawHeaders["x-session-id"] (unique per case), or a body field
// (session_id / conversation_id / prompt_cache_key / request.sessionId /
// metadata.user_id claude form). Anything else falls through to
// binary_style_id() which is random and CANNOT be recorded.

const E1 = { now: 1767225600000, uuid: "123e4567-e89b-42d3-a456-426614174000" }; // 2026-01-01T00:00:00Z
const E2 = { now: 951782400000, uuid: "ffffffff-ffff-4fff-8fff-ffffffffffff" };  // 2000-02-29T00:00:00Z
const E3 = { now: 0, uuid: "u3" };

let n = 0;
const cases = [];
// cred(i, psd) — deterministic session via x-session-id + connectionId.
const cred = (i, psd, extra = {}) => ({
  rawHeaders: { "x-session-id": `sess-${i}` },
  connectionId: `conn-${i}`,
  ...(psd !== undefined ? { providerSpecificData: psd } : {}),
  ...extra,
});
const add = (model, body, stream, credentials, entropy = E1) => {
  n += 1;
  // auto-inject deterministic session when credentials lack one and body
  // carries no session field — keeps every case recordable.
  let c = credentials;
  const bodyHasSession = body && typeof body === "object" &&
    (body.session_id || body.conversation_id || body.prompt_cache_key ||
     body.request?.sessionId || body.requestId ||
     (typeof body.metadata?.user_id === "string" && body.metadata.user_id));
  if ((c === null || c === undefined || (typeof c === "object" && !c.rawHeaders && !bodyHasSession)) ) {
    if (c == null) c = cred(n);
    else if (typeof c === "object" && !Array.isArray(c) && c.rawHeaders === undefined && !bodyHasSession) {
      c = { rawHeaders: { "x-session-id": `sess-${n}` }, connectionId: `conn-${n}`, ...c };
    }
  }
  cases.push([model, body, stream, c, entropy]);
};
const body = (o) => ({ messages: [{ role: "user", content: "hi" }], ...o });
const U = (content, extra = {}) => ({ role: "user", content, ...extra });
const A = (content, extra = {}) => ({ role: "assistant", content, ...extra });
const S = (content) => ({ role: "system", content });
const T = (content, extra = {}) => ({ role: "tool", content, ...extra });

// --- body / top-level edges ---
add("m", null, true, null, E1);                    // body null -> TypeError on .messages
add("m", undefined, true, null, E1);
add("m", 5, true, null, E1);                       // number -> .messages undefined -> []
add("m", "str", true, null, E1);
add("m", true, true, null, E1);
add("m", [], true, null, E1);                      // array body -> .messages undefined -> []
add("m", {}, true, null, E1);                      // empty -> default payload
add("m", { messages: null }, true, null, E1);      // || -> []
add("m", { messages: undefined }, true, null, E1);
add("m", { messages: 0 }, true, null, E1);         // falsy -> []
add("m", { messages: "" }, true, null, E1);        // falsy -> []
add("m", { messages: "ab" }, true, null, E1);      // string -> length 2, chars -> role undefined
add("m", { messages: 5 }, true, null, E1);         // .length undefined -> loop skipped
add("m", { messages: {} }, true, null, E1);
add("m", { messages: [null] }, true, null, E1);    // msg null -> msg.role TypeError
add("m", { messages: [undefined] }, true, null, E1);
add("m", { messages: [5, true, "x", {}] }, true, null, E1); // primitives -> role undefined
add("m", { messages: [{}] }, true, null, E1);      // no role/content
add(5, body(), true, null, E1);                    // non-string model
add(null, body(), true, null, E1);
add(undefined, body(), true, null, E1);

// --- stream flag (unused by source but part of contract) ---
add("m", body(), false, null, E1);
add("m", body(), 0, null, E1);
add("m", body(), "x", null, E1);

// --- basic user messages / content shapes ---
add("m", body({ messages: [U("hello")] }), true, null, E1);
add("m", body({ messages: [U("")] }), true, null, E1);          // empty -> "continue"
add("m", body({ messages: [U(null)] }), true, null, E1);
add("m", body({ messages: [U(5)] }), true, null, E1);            // content number -> "" -> continue
add("m", body({ messages: [U({})] }), true, null, E1);
add("m", body({ messages: [U([])] }), true, null, E1);           // empty array -> "" -> continue
add("m", body({ messages: [U([{ type: "text", text: "a" }, { type: "text", text: "b" }])] }), true, null, E1);
add("m", body({ messages: [U([{ text: "no-type" }, { type: "text" }, { type: "text", text: 5 }, { type: "text", text: true }, "raw", 7, null, { text: { nested: 1 } }])] }), true, null, E1);
add("m", body({ messages: [U([null])] }), true, null, E1);       // c null -> c.type TypeError
add("m", body({ messages: [U([5, "s"])] }), true, null, E1);      // primitive parts -> c.type on number? (5).type undefined ok; "s".type undefined; c.text? "s".text undefined -> neither branch -> skipped

// --- images ---
add("m", body({ messages: [U([{ type: "image_url", image_url: { url: "data:image/png;base64,QUJD" } }])] }), true, null, E1);
add("m", body({ messages: [U([
  { type: "image_url", image_url: { url: "data:image/jpeg;base64,REVG" } },
  { type: "image_url", image_url: "data:image/gif;base64,R0w=" },   // image_url string -> ?.url undefined -> "" -> parse fail, not http -> dropped
  { type: "image_url", image_url: { url: "https://x/y.png" } },       // -> [Image: url] text
  { type: "image_url", image_url: { url: "http://x/y.png" } },
  { type: "image_url", image_url: { url: "data:bad" } },
  { type: "image_url" },                                             // no image_url -> url ""
  { type: "image_url", image_url: { url: "data:image/svg+xml;base64,PHN2Zz4=" } }, // mime image/svg+xml -> format "svg+xml"
  { type: "image_url", image_url: { url: "data:png;base64,QQ==" } }, // no slash -> split[1] undef -> mimeType "png"
])] }), true, null, E1);
add("m", body({ messages: [U([{ type: "image", source: { type: "base64", data: "aGk=", media_type: "image/jpeg" } }])] }), true, null, E1);
add("m", body({ messages: [U([{ type: "image", source: { type: "base64", data: "aGk=" } }])] }), true, null, E1); // default mime png
add("m", body({ messages: [U([{ type: "image", source: { type: "base64", data: "aGk=", media_type: "image" } }])] }), true, null, E1); // no slash -> format "image"
add("m", body({ messages: [U([{ type: "image", source: { type: "base64", media_type: "image/png" } }])] }), true, null, E1); // no data -> skipped
add("m", body({ messages: [U([{ type: "image", source: { type: "url", data: "x" } }])] }), true, null, E1);
add("m", body({ messages: [U([{ type: "image", source: { type: "base64", data: "aGk=", media_type: 5 } }])] }), true, null, E1); // media_type number -> .split TypeError
add("m", body({ messages: [U([{ type: "image", source: null }])] }), true, null, E1);
add("m", body({ messages: [U([{ type: "image", image: "data:image/png;base64,QQ==" }])] }), true, null, E1); // type image but no source -> skipped (only CLAUDE_BLOCK.IMAGE handled via source)

// --- claude tool_result blocks inside user content array ---
add("m", body({ messages: [U([
  { type: "text", text: "see result" },
  { type: "tool_result", tool_use_id: "tu1", content: "plain result" },
  { type: "tool_result", tool_use_id: "tu2", is_error: true, content: [{ type: "text", text: "r1" }, { text: "r2" }, "s", 5, null] },
  { type: "tool_result", tool_use_id: "tu3", content: [{ text: "only" }] },
  { type: "tool_result", content: 42 },
  { type: "tool_result", tool_use_id: "tu4", content: [{ text: "x" }, null] }, // null part -> c.text TypeError
])] }), true, null, E1);
add("m", body({ messages: [U([{ type: "tool_result", tool_use_id: "tu9", content: [{ text: "x" }, null] }])] }), true, null, E2);

// --- system / tool role normalization ---
add("m", body({ messages: [S("sys prompt"), U("user q")] }), true, null, E1);       // system -> <instructions>
add("m", body({ messages: [S("s1"), S("s2"), U("u")] }), true, null, E1);          // consecutive systems merge
add("m", body({ messages: [S([{ type: "text", text: "arr sys" }])] }), true, null, E1); // system array content -> textParts
add("m", body({ messages: [S("")] }), true, null, E1);                             // empty system -> content "" falsy -> not pushed -> "continue"
add("m", body({ messages: [T("tool out", { tool_call_id: "c1" })] }), true, null, E1); // tool role alone
add("m", body({ messages: [T([{ type: "text", text: "x" }], { tool_call_id: "c2", is_error: true })] }), true, null, E1); // tool content array -> toolContent "" (not string)
add("m", body({ messages: [T("err", { tool_call_id: "c3", status: "error" })] }), true, null, E1);
add("m", body({ messages: [T("e2", { tool_call_id: "c4", is_error: 1, status: "ok" })] }), true, null, E1);
add("m", body({ messages: [T("e3", { status: "error" })] }), true, null, E1);       // no tool_call_id -> undefined
add("m", body({ messages: [A("a1"), T("toolres", { tool_call_id: "x" }), A("a2"), U("u")] }), true, null, E1);
add("m", body({ messages: [{ role: "developer", content: "dev" }, U("u")] }), true, null, E1); // unknown role -> currentRole="developer", content dropped
add("m", body({ messages: [{ role: "function", content: "f" }, U("u")] }), true, null, E1);
add("m", body({ messages: [{ content: "norole" }, U("u")] }), true, null, E1);      // role undefined

// --- assistant messages ---
add("m", body({ messages: [A("answer")] }), true, null, E1);                        // only assistant -> default currentMessage
add("m", body({ messages: [A("")] }), true, null, E1);
add("m", body({ messages: [A("  padded  ")] }), true, null, E1);
add("m", body({ messages: [A([{ type: "text", text: "p1" }, { type: "text", text: "p2" }, { text: "p3" }, "raw", 5, null])] }), true, null, E1); // null -> filter c.type throws
add("m", body({ messages: [A([{ type: "text", text: "p1" }])] }), true, null, E1);
add("m", body({ messages: [A([{ type: "tool_use", id: "tu1", name: "fn", input: { a: 1 } }])] }), true, null, E1); // claude tool_use block
add("m", body({ messages: [A([{ type: "text", text: "calling" }, { type: "tool_use", id: "tu1", name: "fn", input: {} }, { type: "tool_use", name: "noid", input: null }])] }), true, null, E1); // tool_use without id -> id undefined (NOT uuid — claude blocks pass through raw)

// --- assistant tool_calls ---
add("m", body({ messages: [
  U("do it"),
  A("calling", { tool_calls: [
    { id: "call_1", type: "function", function: { name: "fn1", arguments: "{\"a\":1}" } },
    { id: "call_2", function: { name: "fn2", arguments: { already: "obj" } } },
    { id: "call_3", function: { name: "fn3", arguments: "not json{{{" } },
    { id: "call_4", function: { name: "fn4", arguments: "[1,2]" } },
    { id: "call_5", function: { name: "fn5" } },                                // arguments undefined -> ?? fallback {}
    { function: { name: "fn6", arguments: "{}" } },                             // no id -> uuid #1
    { function: { name: "fn7", arguments: "{}" } },                             // no id -> uuid #2
    { name: "flat", input: { k: 1 } },                                          // flat form -> uuid #3
    { id: "call_8", function: null, name: "n8", input: "raw8" },                // tc.function falsy -> flat branch? `if (tc.function)` null -> else -> name tc.name input tc.input
    null, 5,
  ] }),
  T("result1", { tool_call_id: "call_1" }),
  U("done?"),
] }), true, null, E1);
add("m", body({ messages: [
  A("x", { tool_calls: [
    { function: { name: "a", arguments: "{}" } },
    { function: { name: "b", arguments: "{}" } },
    { function: { name: "c", arguments: "{}" } },
    { function: { name: "d", arguments: "{}" } },
  ] }),
] }), true, null, E2);                                                            // 4 uuid calls -> uuid, uuid-2, uuid-3, uuid-4
add("m", body({ messages: [A("x", { tool_calls: "not-array" })] }), true, null, E1); // truthy non-array -> .length undefined -> skip? "not-array".length=9 >0 truthy -> toolUses="not-array" -> .map throws? toolUses.length>0 -> map on string -> TypeError
add("m", body({ messages: [A("x", { tool_calls: 5 })] }), true, null, E1);         // 5.length undefined -> falsy -> skip
add("m", body({ messages: [A("x", { tool_calls: [] })] }), true, null, E1);
add("m", body({ messages: [A([{ type: "text", text: "t" }], { tool_calls: [{ id: "tc1", function: { name: "over", arguments: "{}" } }] })] }), true, null, E1); // tool_calls wins over content tool_use
add("m", body({ messages: [A("pre", { tool_calls: [{ function: { name: "f", arguments: "{}" } }] }), T("res", { tool_call_id: undefined })] }), true, null, E1);

// --- merging / history cleanup ---
add("m", body({ messages: [U("u1"), U("u2"), A("a1"), A("a2"), U("u3")] }), true, null, E1);
add("m", body({ messages: [S("sys"), U("u1"), U("u2")] }), true, null, E1);
add("m", body({ messages: [U("u1"), A("a1"), U("u2"), T("tr", { tool_call_id: "z" }), U("u3")] }), true, null, E1); // user+tool merge contexts
add("m", body({ messages: [A("only-a")] }), true, null, E1);
add("m", body({ messages: [A("a"), A("b"), A("c")] }), true, null, E1);

// --- tools normalization (via normalizeKiroToolSpecs) ---
add("m", body({ tools: [
  { type: "function", function: { name: "get_weather", description: "weather", parameters: { type: "object", properties: { city: { type: "string" } } } } },
  { type: "function", function: { name: "mcp__a__b__tool", description: "d", parameters: {} } },   // sanitized name -> _toolNameMap
  { type: "function", function: { name: "dup name!", parameters: { type: "object" } } },
  { type: "function", function: { name: "dup name!", parameters: { type: "object" } } },            // dup raw name -> skipped by nameMap.has
  { name: "plain_tool", description: "pd", input_schema: { type: "object" } },
  { name: "  ", description: "blank" },                                                            // blank name -> skipped
  { type: "function" }, { function: { name: "x" } }, null, 5, "s",
] }), true, null, E1);
add("m", body({ tools: [] }), true, null, E1);
add("m", body({ tools: "nope" }), true, null, E1);                        // non-array -> []
add("m", body({ tools: 5 }), true, null, E1);
add("m", body({ tools: [{ type: "function", function: { name: "only" } }] }), true, null, E1);

// --- inference params ---
add("m", body({ temperature: 0.7, top_p: 0.9 }), true, null, E1);
add("m", body({ temperature: null, top_p: null }), true, null, E1);       // null !== undefined -> included as null
add("m", body({ temperature: 0, top_p: 0 }), true, null, E1);
add("m", body({ temperature: "hot", top_p: "x" }), true, null, E1);
add("m", body({ max_tokens: 5, max_output_tokens: 9 }), true, null, E1);  // ignored — maxTokens fixed 32000

// --- models: suffixes + normalization ---
for (const m of [
  "claude-sonnet-4.5", "claude-sonnet-4-5-20250929", "claude-sonnet-4.5-20250929",
  "claude-opus-4.7", "claude-opus-4-5", "claude-haiku-4.5", "claude-fable-5",
  "gpt-5.6", "gpt-5.6-sol", "gpt-5.6-terra", "gpt-5.6-luna", "gpt-4o",
  "auto", "deepseek-v3.2", "glm-4.6", "minimax-m2.5", "minimax-m2.1", "qwen3-coder",
  "kimi-k2", "foo-bar", "sonnet", "opus", "haiku", "CLAUDE-SONNET-4-5",
]) add(m, body(), true, null, E1);
for (const m of [
  "claude-sonnet-4.5-agentic", "claude-sonnet-4.5-thinking", "claude-sonnet-4.5-thinking-agentic",
  "claude-sonnet-4.5-agentic-thinking", "gpt-5.6-agentic",
  "claude-sonnet-4.5(high)", "claude-sonnet-4.5(2000)", "claude-sonnet-4.5(none)",
  "claude-sonnet-4.5(auto)", "claude-sonnet-4.5(ultra)", "claude-sonnet-4.5(bogus)",
  "claude-sonnet-4.5(low)", "claude-sonnet-4.5(XHIGH)", "claude-sonnet-4.5(  high  )",
  "model(12345)", "model(-5)", "model()", "model(high)(low)",
]) add(m, body(), true, null, E1);

// --- thinking triggers ---
add("claude-sonnet-4.5", body({ output_config: { effort: "high" } }), true, null, E1);
add("claude-sonnet-4.5", body({ output_config: { effort: "xhigh" } }), true, null, E1);   // 4.5 lacks xhigh -> high
add("claude-sonnet-4.7", body({ output_config: { effort: "xhigh" } }), true, null, E1);
add("claude-sonnet-4.7", body({ output_config: { effort: "max" } }), true, null, E1);
add("claude-sonnet-4.7", body({ output_config: { effort: "none" } }), true, null, E1);
add("claude-sonnet-4.7", body({ reasoning_effort: "medium" }), true, null, E1);
add("claude-sonnet-4.7", body({ reasoning_effort: null, output_config: { effort: "low" } }), true, null, E1);
add("claude-sonnet-4.7", body({ reasoning: { effort: "high" } }), true, null, E1);
add("claude-sonnet-4.7", body({ reasoning: "str", reasoning_effort: "low" }), true, null, E1);
add("claude-sonnet-4.7", body({ thinking: { type: "enabled", budget_tokens: 5000 } }), true, null, E1);
add("claude-sonnet-4.7", body({ thinking: { type: "enabled" } }), true, null, E1);
add("claude-sonnet-4.7", body({ thinking: { type: "disabled", budget_tokens: 5000 } }), true, null, E1);
add("claude-sonnet-4.7", body({ enable_thinking: true, thinking_budget: 3000 }), true, null, E1);
add("claude-sonnet-4.7", body({ enable_thinking: false }), true, null, E1);
add("claude-sonnet-4.7", body({ enable_thinking: true }), true, null, E1);
add("gpt-5.6", body({ reasoning_effort: "high" }), true, null, E1);                    // native gpt effort path
add("gpt-5.6", body({ reasoning_effort: "max" }), true, null, E1);                     // -> xhigh
add("gpt-5.6", body({ reasoning_effort: "none" }), true, null, E1);                    // -> null -> no fields
add("gpt-5.6", body({ output_config: { effort: "low" } }), true, null, E1);
add("claude-sonnet-thinking", body(), true, null, E1);                                 // model name hint
add("claude-sonnet-4.5-reason", body(), true, null, E1);                               // -reason hint
add("claude-sonnet-4.5", body({ system: "<thinking_mode>enabled</thinking_mode>" }), true, null, E1); // body.system tag — wait: openai path has no body.system read in thinkingBudget? containsThinkingModeTag checks body.system — yes it does
add("claude-sonnet-4.5", body({ messages: [S("<thinking_mode>interleaved</thinking_mode>")] }), true, null, E1);
add("claude-sonnet-4.5", body({ messages: [U([{ type: "text", text: "<thinking_mode>enabled</thinking_mode> go" }])] }), true, null, E1);
add("claude-sonnet-4.5", body({ messages: [U("<thinking_mode>other</thinking_mode>")] }), true, null, E1); // tag without enabled/interleaved -> no
add("claude-sonnet-4.5", body({ messages: [A("<thinking_mode>enabled</thinking_mode>")] }), true, null, E1); // assistant role skipped
// anthropic-beta header
add("claude-sonnet-4.5", body(), true, cred(n + 1, undefined, { rawHeaders: { "x-session-id": `sess-h${n}`, "anthropic-beta": "interleaved-thinking-2025-05-14" } }), E1);
add("claude-sonnet-4.5", body(), true, cred(n + 1, undefined, { rawHeaders: { "x-session-id": `sess-h${n}`, "Anthropic-Beta": "foo,INTERLEAVED-THINKING-x" } }), E1); // case-insensitive key + value
add("claude-sonnet-4.5", body(), true, cred(n + 1, undefined, { rawHeaders: { "x-session-id": `sess-h${n}`, "anthropic-beta": "other" } }), E1);
add("claude-sonnet-4.5", body({ output_config: { effort: "low" } }), true, cred(n + 1, undefined, { rawHeaders: { "x-session-id": `sess-h${n}`, "anthropic-beta": "interleaved-thinking" } }), E1); // cfg wins over header

// --- suffix override interactions (model(level) -> applyKiroThinkingOverride) ---
add("claude-sonnet-4.7(high)", body({ reasoning_effort: "low" }), true, null, E1);   // override wins -> output_config.effort=high
add("claude-sonnet-4.7(2000)", body(), true, null, E1);                            // budget override -> thinking.budget_tokens
add("claude-sonnet-4.7(none)", body({ reasoning_effort: "high" }), true, null, E1); // none override -> output_config.effort="none"? mode none -> effort=override.mode="none"
add("claude-sonnet-4.7(auto)", body(), true, null, E1);
add("gpt-5.6(high)", body(), true, null, E1);
add("claude-sonnet-4.5-agentic(high)", body(), true, null, E1);                    // agentic + level override
add("claude-sonnet-4.5(high)-agentic", body(), true, null, E1);                    // suffix order: endsWith -agentic -> strip -> "...(high)" no thinking suffix -> upstream keeps (high)? resolveKiroModel doesn't parse (level) — parseSuffix already consumed it in resolveKiroModelIntent BEFORE resolveKiroModel? order: parseSuffix(model) -> cleanModel "claude-sonnet-4.5(high)-agentic"-> wait parseSuffix regex on whole model...

// --- credentials / profileArn ---
add("m", body(), true, cred(n + 1, { authMethod: "api_key" }), E1);                  // account-bound, no profileArn -> "" -> profileArn omitted? `if (profileArn)` "" falsy -> omitted
add("m", body(), true, cred(n + 1, { authMethod: "api_key", profileArn: "arn:aws:custom" }), E1);
add("m", body(), true, cred(n + 1, { authMethod: "idc", profileArn: "arn:idc" }), E1);
add("m", body(), true, cred(n + 1, { authMethod: "external_idp" }), E1);
add("m", body(), true, cred(n + 1, { authMethod: "google" }), E1);                  // social default ARN
add("m", body(), true, cred(n + 1, { authMethod: "github", profileArn: "arn:gh" }), E1);
add("m", body(), true, cred(n + 1, { authMethod: "oauth" }), E1);                   // non-social -> builder-id default
add("m", body(), true, cred(n + 1, { authMethod: "builder-id", profileArn: "arn:b" }), E1);
add("m", body(), true, cred(n + 1, {}), E1);                                        // empty psd -> authMethod undefined -> builder-id default
add("m", body(), true, cred(n + 1, { profileArn: "arn:only" }), E1);                 // profileArn without authMethod -> used
add("m", body(), true, cred(n + 1, { authMethod: 5 }), E1);                         // non-string authMethod -> builder-id
add("m", body(), true, cred(n + 1, { authMethod: "API_KEY" }), E1);                 // case-sensitive -> not account-bound -> default ARN

// --- session identity variants (all deterministic) ---
add("m", body({ session_id: "body-sess-1" }), true, { providerSpecificData: { authMethod: "oauth" } }, E1); // no rawHeaders -> body.session_id
add("m", body({ conversation_id: "conv-1" }), true, { providerSpecificData: {} }, E1);
add("m", body({ prompt_cache_key: "pck-1" }), true, { providerSpecificData: {} }, E1);
add("m", body({ session_id: "s1", prompt_cache_key: "pck-wins?" }), true, { providerSpecificData: {} }, E1); // priority order
add("m", body({ metadata: { user_id: "user_abc_session_01234567-89ab-cdef-0123-456789abcdef" } }), true, { providerSpecificData: {} }, E1); // claude code suffix
add("m", body({ metadata: { user_id: "{\"session_id\":\"json-sess\"}" } }), true, { providerSpecificData: {} }, E1);
add("m", body({ metadata: { user_id: "plain-user" }, session_id: "fallback-sess" }), true, { providerSpecificData: {} }, E1); // user_id no match -> session_id fallback
add("m", body({ request: { sessionId: "ag-sess" } }), true, { providerSpecificData: {} }, E1);    // antigravity session
add("m", body({ requestId: "agent/01234567-89ab-cdef-0123-456789abcdef/rest" }), true, { providerSpecificData: {} }, E1); // antigravity requestId pattern
add("m", body(), true, cred(n + 1, undefined, { rawHeaders: { "session-id": "sess-alt" } }), E1);   // alternate header key
add("m", body(), true, cred(n + 1, undefined, { rawHeaders: { "x-claude-code-session-id": "cc-sess" } }), E1);
add("m", body({ session_id: "empty-hdr-fallback" }), true, cred(n + 1, undefined, { rawHeaders: { "x-session-id": "" } }), E1); // empty header -> body.session_id
add("m", body({ session_id: "num-hdr-fallback" }), true, cred(n + 1, undefined, { rawHeaders: { "x-session-id": 42 } }), E1);     // non-string header -> body.session_id

// --- entropy variants ---
add("m", body(), true, null, { now: 0, uuid: "u3" });
add("m", body(), true, null, { now: -62167219200000, uuid: "u4" });   // year 0 -> toISOString "0000-..."
add("m", body(), true, null, { now: 253402300800000, uuid: "u5" });   // year 10000 -> "+010000-..." slice? toISOString full -> "[Context: Current time is +010000-01-01T...]"
add("m", body(), true, null, { now: null, uuid: "u6" });              // new Date(null) -> epoch
add("m", body(), true, null, { now: "1767225600000", uuid: "u7" });   // string -> Date parse? new Date("1767...") -> Invalid? actually numeric string -> Invalid Date -> RangeError
add("m", body({ messages: [A("x", { tool_calls: [{ function: { name: "f", arguments: "{}" } }] })] }), true, null, { now: E1.now, uuid: 42 }); // numeric uuid -> toolUseId 42
add("m", body(), true, null, { now: E1.now, uuid: null });            // uuid null (unused unless tool id missing)

// --- canonical-invalid attempts (may return null + console.error) ---
add("m", body({
  messages: [
    U("hi"),
    A("calling unknown", { tool_calls: [{ id: "k1", function: { name: "not_in_specs", arguments: "{}" } }] }),
    T("res", { tool_call_id: "k1" }),
  ],
  tools: [{ type: "function", function: { name: "other_tool", parameters: {} } }],
}), true, null, E1);
add("m", body({
  messages: [
    A("a", { tool_calls: [{ id: "dup", function: { name: "f1", arguments: "{}" } }, { id: "dup", function: { name: "f1", arguments: "{}" } }] }),
    T("r1", { tool_call_id: "dup" }), T("r2", { tool_call_id: "dup" }),
  ],
  tools: [{ type: "function", function: { name: "f1", parameters: {} } }],
}), true, null, E1);

// --- kitchen sink ---
add("claude-sonnet-4.5-agentic(high)", {
  messages: [
    S("You are a coding assistant."),
    U([{ type: "text", text: "fix the bug" }, { type: "image_url", image_url: { url: "data:image/png;base64,iVBOR" } }]),
    A("Let me look.", { tool_calls: [
      { id: "t1", type: "function", function: { name: "read_file", arguments: "{\"path\":\"a.rs\"}" } },
      { function: { name: "list_dir", arguments: "{}" } },
    ] }),
    T("file contents...", { tool_call_id: "t1" }),
    T("dir listing", {}),
    U([{ type: "tool_result", tool_use_id: "t2", content: [{ type: "text", text: "claude-style result" }] }]),
    A([{ type: "text", text: "Found it." }, { type: "tool_use", id: "tu9", name: "apply_fix", input: { x: 1 } }]),
    T("ok", { tool_call_id: "tu9" }),
    U("thanks"),
  ],
  tools: [
    { type: "function", function: { name: "read_file", description: "read", parameters: { type: "object", properties: { path: { type: "string" } } } } },
    { type: "function", function: { name: "list_dir", description: "ls", parameters: { type: "object" } } },
    { type: "function", function: { name: "apply_fix", description: "fix", parameters: { type: "object" } } },
  ],
  temperature: 0.2, top_p: 0.8, reasoning_effort: "medium",
}, true, cred(n + 1, { authMethod: "google", profileArn: "arn:aws:codewhisperer:us-east-1:699475941385:profile/EHGA3GRVQMUK" }), E2);

import { writeFileSync } from "node:fs";
const lines = cases.map((a) => JSON.stringify({ fn: "openaiToKiroRequest", args: a }));
writeFileSync(new URL("./gen-cases.jsonl", import.meta.url), lines.join("\n") + "\n");
console.log(cases.length, "cases");
