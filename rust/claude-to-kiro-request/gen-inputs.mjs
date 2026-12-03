// Semantic inputs for claude-to-kiro.js record/diff.
// args: [model, body, stream, credentials, entropy]
// entropy = { now: <ms epoch> } — replaces the single new Date().toISOString().
//
// DETERMINISM: scope "kiro" falls back to a random binary-style session id when
// no client session source exists, so EVERY case carries a deterministic
// session source: "x-session-id" in credentials.rawHeaders (primary), or a
// body session field (session_id / prompt_cache_key / conversation_id /
// claude-code metadata.user_id) as a secondary. Distinct sid per case keeps
// the kiro-session-replay store uncoupled.

const E = { now: 1767225600000 };  // 2026-01-01T00:00:00.000Z
const E2 = { now: 951782400000 };  // 2000-02-29T00:00:00.000Z

const cases = [];
let seq = 0;
const add = (model, body, stream, credentials, entropy = E) =>
  cases.push({ fn: "claudeToKiroRequest", args: [model, body, stream, credentials, entropy] });

// credentials helpers — always a deterministic session id.
const cred = (sid, psd = {}, headers = {}, extra = {}) => ({
  rawHeaders: { "x-session-id": sid, ...headers },
  providerSpecificData: psd,
  connectionId: "conn-" + sid,
  ...extra,
});
const C = (n, psd, headers, extra) => cred(`sid-${n}`, psd || {}, headers || {}, extra || {});
const U = undefined;

const UMSG = (content, extra = {}) => ({ role: "user", content, ...extra });
const AMSG = (content, extra = {}) => ({ role: "assistant", content, ...extra });
const TEXT = (text) => ({ type: "text", text });
const IMG = (media_type, data = "aGk=", type = "base64") => ({
  type: "image",
  source: { type, media_type, data },
});
const TR = (tool_use_id, content, extra = {}) => ({
  type: "tool_result",
  tool_use_id,
  content,
  ...extra,
});
const TU = (id, name, input) => ({ type: "tool_use", id, name, input });

// ================= body / messages edge cases =================
add("claude-sonnet-4.5", null, true, C(1));
add("claude-sonnet-4.5", undefined, true, C(2));
add("claude-sonnet-4.5", "str-body", true, C(3));
add("claude-sonnet-4.5", 42, true, C(4));
add("claude-sonnet-4.5", {}, true, C(5));                                  // no messages
add("claude-sonnet-4.5", { messages: null }, true, C(6));
add("claude-sonnet-4.5", { messages: "abc" }, true, C(7));
add("claude-sonnet-4.5", { messages: 5 }, true, C(8));
add("claude-sonnet-4.5", { messages: [] }, true, C(9));                   // empty -> fallback current
add("claude-sonnet-4.5", { messages: [null, 5, "x", true] }, true, C(10)); // non-object msgs
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, false, C(11), E2);
add("claude-sonnet-4.5", { messages: [UMSG("hi")], stream: true }, true, C(12));

// credentials variants
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true, undefined, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true, null, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true, {}, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true, cred("h1", {}, { "Session-Id": "sess-9" }), E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true,
  { providerSpecificData: { authMethod: "api_key" }, connectionId: "c-api" }, E); // no rawHeaders -> random session! avoid: add body session
// redo with deterministic body session instead
cases.pop();
add("claude-sonnet-4.5", { messages: [UMSG("hi")], session_id: "body-sess-1" }, true,
  { providerSpecificData: { authMethod: "api_key", profileArn: "arn:custom" }, connectionId: "c-api" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")], prompt_cache_key: "pck-1" }, true,
  { providerSpecificData: { authMethod: "idc" }, rawHeaders: {}, connectionId: "c-idc" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")], conversation_id: "conv-1" }, true,
  { providerSpecificData: { authMethod: "external_idp" }, connectionId: "c-eid" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")], session_id: "bs2" }, true,
  { providerSpecificData: { authMethod: "google" }, rawHeaders: { "x-client-request-id": "ignored-for-kiro" }, connectionId: "c-g" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true,
  { rawHeaders: { "x-claude-code-session-id": "cc-sess-1" }, connectionId: "c-cc" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")], metadata: { user_id: "user_x_session_abc123-def" } }, true,
  { connectionId: "c-meta" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")], metadata: { user_id: '{"session_id":"json-sess-1","x":1}' } }, true,
  { connectionId: "c-meta2" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true,
  { rawHeaders: { "x-amp-thread-id": "amp-1", "x-session-id": "  padded  " }, connectionId: "c-amp" }, E);
// rawHeaders non-object / headers.get branch unreachable over wire but try odd shapes
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true,
  { rawHeaders: "not-an-object", connectionId: "c-h" , session_id: undefined }, E);
// NOTE: rawHeaders string -> no session headers; body has no session field -> RANDOM.
// Replace with deterministic variant:
cases.pop();
add("claude-sonnet-4.5", { messages: [UMSG("hi")], session_id: "hs-1" }, true,
  { rawHeaders: "not-an-object", connectionId: "c-h" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true,
  { rawHeaders: ["x-session-id", "arr-sess"], connectionId: "c-ha", session_id: "arr-body-sess" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true,
  { rawHeaders: { "x-session-id": 42, "session-id": "second-try" }, connectionId: "c-hn" }, E);
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true,
  { rawHeaders: { "X-SESSION-ID": "upper-1" }, connectionId: "c-hu" }, E); // case-sensitive miss -> random!
// fix: add body session too? No — test the miss path is impossible; give session_id instead
cases.pop();
add("claude-sonnet-4.5", { messages: [UMSG("hi")], session_id: "upper-fallback" }, true,
  { rawHeaders: { "X-SESSION-ID": "upper-1" }, connectionId: "c-hu" }, E);

// ================= message content shapes =================
// user string / array / mixed / weird
add("claude-sonnet-4.5", { messages: [UMSG([TEXT("a"), TEXT("b"), { type: "thinking", thinking: "t" }, { type: "document" }])] }, true, C(20));
add("claude-sonnet-4.5", { messages: [UMSG([TEXT("x"), IMG("image/png", "QUJD"), IMG("image/jpeg"), IMG("", "RA=="), IMG("image/", "RUE=")])] }, true, C(21));
add("claude-sonnet-4.5", { messages: [UMSG([IMG("image/png", "QQ==", "url"), { type: "image", source: { type: "base64" } }, { type: "image", source: null }, { type: "image" }])] }, true, C(22));
add("claude-sonnet-4.5", { messages: [UMSG([TEXT("t"), { type: "image", source: { type: "base64", media_type: 5, data: "WA==" } }])] }, true, C(23)); // media_type non-string -> split throws?
add("claude-sonnet-4.5", { messages: [UMSG("")] }, true, C(24));                  // empty string content
add("claude-sonnet-4.5", { messages: [UMSG(0)] }, true, C(25));
add("claude-sonnet-4.5", { messages: [UMSG(null)] }, true, C(26));
add("claude-sonnet-4.5", { messages: [UMSG([null, 5, "raw", { type: "text" }, { type: "text", text: 7 }, { type: "text", text: null }])] }, true, C(27));
add("claude-sonnet-4.5", { messages: [UMSG({ not: "array" })] }, true, C(28));
add("claude-sonnet-4.5", { messages: [{ role: "user" }] }, true, C(29));          // no content
add("claude-sonnet-4.5", { messages: [{ role: "system", content: "sys-in-msg" }, UMSG("after")] }, true, C(30));
add("claude-sonnet-4.5", { messages: [{ content: "no-role" }, UMSG("real")] }, true, C(31));
add("claude-sonnet-4.5", { messages: [UMSG("a"), UMSG("b"), UMSG([TEXT("c")])] }, true, C(32)); // consecutive user merge
add("claude-sonnet-4.5", { messages: [AMSG("a1"), AMSG("a2"), UMSG("u")] }, true, C(33));       // consecutive assistant merge
add("claude-sonnet-4.5", { messages: [AMSG("lead"), UMSG("u")] }, true, C(34));                 // leading assistant -> "continue" user
add("claude-sonnet-4.5", { messages: [UMSG("u"), AMSG("trail")] }, true, C(35));                // trailing assistant pop
add("claude-sonnet-4.5", { messages: [AMSG("only")] }, true, C(36));
add("claude-sonnet-4.5", { messages: [UMSG("u1"), AMSG("a1"), UMSG("u2"), AMSG("a2"), UMSG("u3")] }, true, C(37));

// assistant content shapes
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TEXT("t1"), TEXT("t2"), { type: "tool_use", id: "tu1", name: "fn", input: { a: 1 } }])] }, true, C(38));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("tu1", "fn", null), TU("tu2", "fn2", "str-input"), TU("tu3", "fn3", 0)])] }, true, C(39));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TEXT("txt"), TU("tu1", "fn", { x: 1 })])] }, true, C(40));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("tu1", "fn", {})]), UMSG([TR("tu1", "res")])] }, true, C(41));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("tu1", "fn", {})]), UMSG("no-result")] }, true, C(42)); // missing tool result
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("tu1", "fn", {})]), UMSG([TR("WRONG", "res")])] }, true, C(43)); // orphan result
add("claude-sonnet-4.5", { messages: [UMSG([TR("orphan0", "first-turn-result")])] }, true, C(44)); // orphan at index 0
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG("plain"), UMSG([TR("x", "orphan-mid")])] }, true, C(45));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("tu1", "fn", {}), TU("tu1", "fn", {})]), UMSG([TR("tu1", "r1"), TR("tu1", "r2")])] }, true, C(46)); // dup ids
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG(5), UMSG("u")] }, true, C(47));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([null, 5, "raw", { type: "text", text: "T" }, TU("t", "n", {})])] }, true, C(48));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), AMSG([TU("t2", "n2", {})]), UMSG([TR("t", "r"), TR("t2", "r2")])] }, true, C(49));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", { bad: undefined })]), UMSG([TR("t", "r")])] }, true, C(50));

// tool_result content variants
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", "plain string")])] }, true, C(51));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", [TEXT("p1"), TEXT("p2")])] )] }, true, C(52));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", [IMG("image/png", "U0hPVA=="), TEXT("cap"), { type: "text", text: "t2" }, null])] )] }, true, C(53));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", [IMG("image/png", "QQ==")])] )] }, true, C(54)); // image-only tool result
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", { obj: 1 })])] }, true, C(55));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", 42, { is_error: true })])] }, true, C(56));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", null), TR("t2", undefined)])] }, true, C(57));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", [null, { type: "text", text: "ok" }])] )] }, true, C(58)); // null in filter -> throw?
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", [{ type: "image", source: { type: "url", url: "x" } }, TEXT("txt")])] )] }, true, C(59));

// ================= tools =================
add("claude-sonnet-4.5", { messages: [UMSG("hi")], tools: [
  { name: "get_weather", description: "d", input_schema: { type: "object", properties: { a: {} } } },
  { type: "function", function: { name: "chat_fn", description: "fd", parameters: { type: "object" } } },
] }, true, C(60));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], tools: "not-array" }, true, C(61));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], tools: [null, 5, "x", {}, { name: "" }, { name: "   " }] }, true, C(62));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], tools: [
  { name: "mcp__server__tool", description: "d" },
  { name: "mcp__server__tool", description: "dup" },          // dup raw name -> skipped
  { name: "has space!", description: "d2" },
  { name: "unicode-", description: "d3" },
] }, true, C(63));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("mcp__server__tool", "mcp__server__tool", { a: 1 })]), UMSG([TR("mcp__server__tool", "res")])] },
  true, C(64), ); // toolUseId mismatch likely
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("call_1", "has space!", {})]), UMSG([TR("call_1", "r")])] },
  true, C(65)); // nameMap restore path

// ================= system / inference =================
add("claude-sonnet-4.5", { messages: [UMSG("hi")], system: "You are helpful." }, true, C(70));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], system: [{ type: "text", text: "s1" }, "s2", { text: "s3" }, { nope: 1 }, null] }, true, C(71));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], system: "" }, true, C(72));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], system: 0 }, true, C(73));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], system: { text: "obj-sys" } }, true, C(74)); // object -> ""
add("claude-sonnet-4.5", { messages: [UMSG("hi")], max_tokens: 100, temperature: 0.5, top_p: 0.9 }, true, C(75));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], max_tokens: 0 }, true, C(76));   // 0 || 32000
add("claude-sonnet-4.5", { messages: [UMSG("hi")], max_tokens: "abc", temperature: null, top_p: 0 }, true, C(77));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], temperature: 0 }, true, C(78));  // 0 !== undefined -> included
add("claude-sonnet-4.5", { messages: [UMSG("hi")] }, true, C(79));

// ================= model variants =================
const MODELS = [
  "claude-sonnet-4.5", "claude-sonnet-4-5-20250929", "claude-sonnet-4.5-agentic",
  "claude-sonnet-4.5-thinking", "claude-opus-4.5", "claude-opus-4-7", "claude-haiku-4.5",
  "claude-fable-5", "gpt-5.6-sol", "gpt-5.6-terra", "gpt-5.6-luna", "auto",
  "deepseek-v3", "glm-5", "minimax-m2", "qwen3-coder", "kimi-k2", "unknown-model",
  "CLAUDE-SONNET-4-5", "claude-sonnet-5.5", "claude-opus-5.5", "claude-haiku-5.5",
  "claude-sonnet-4.6", "claude-opus-4.6", "claude-opus-4.8", "model(high)", "model(8192)",
  "model(none)", "model(auto)", "model(ultra)", "model(low)", "model(bogus)", "",
  42, null, undefined,
];
MODELS.forEach((m, i) => add(m, { messages: [UMSG(`m${i}`)] }, true, C(100 + i)));
// model + agentic/thinking combos and suffix-stripping order
add("claude-sonnet-4.5-thinking-agentic", { messages: [UMSG("combo")] }, true, C(145));
add("claude-sonnet-4.5-agentic-thinking", { messages: [UMSG("combo2")] }, true, C(146));
add("gpt-5.6-sol-agentic", { messages: [UMSG("gpt-agentic")] }, true, C(147));

// ================= thinking triggers =================
const THINK_BODIES = [
  { output_config: { effort: "high" } },
  { output_config: { effort: "xhigh" } },
  { output_config: { effort: "max" } },
  { output_config: { effort: "low" } },
  { output_config: { effort: "none" } },
  { output_config: { effort: "medium" } },
  { reasoning_effort: "high" },
  { reasoning: { effort: "low" } },
  { reasoning: "not-object" },
  { thinking: { type: "enabled", budget_tokens: 5000 } },
  { thinking: { type: "enabled" } },
  { thinking: { type: "disabled" } },
  { thinking: { type: "adaptive" } },
  { thinking: { type: "enabled", budget_tokens: -5 } },
  { thinking: { type: "enabled", budget_tokens: 0 } },
  { enable_thinking: true, thinking_budget: 4000 },
  { enable_thinking: false },
  { thinkingConfig: { thinkingBudget: 2000 } },
  { thinkingConfig: { thinkingLevel: "HIGH" } },
  { generationConfig: { thinkingConfig: { thinkingBudget: 0 } } },
];
THINK_BODIES.forEach((t, i) => add("claude-sonnet-4.5", { messages: [UMSG("t")], ...t }, true, C(150 + i)));
// thinking on gpt-5.6 (reasoning effort path) and claude version ladder
THINK_BODIES.forEach((t, i) => add("gpt-5.6-sol", { messages: [UMSG("t")], ...t }, true, C(180 + i)));
THINK_BODIES.forEach((t, i) => add("claude-opus-4.7", { messages: [UMSG("t")], ...t }, true, C(210 + i)));
THINK_BODIES.forEach((t, i) => add("claude-opus-4.5", { messages: [UMSG("t")], ...t }, true, C(240 + i)));
// anthropic-beta header trigger
add("claude-sonnet-4.5", { messages: [UMSG("h")] }, true,
  C(270, {}, { "anthropic-beta": "interleaved-thinking-2025-05-14" }), E);
add("claude-sonnet-4.5", { messages: [UMSG("h")] }, true,
  C(271, {}, { "Anthropic-Beta": "foo,INTERLEAVED-THINKING" }), E); // case-insensitive value
add("claude-sonnet-4.5", { messages: [UMSG("h")] }, true,
  C(272, {}, { "anthropic-beta": "other-beta" }), E);
// <thinking_mode> tags in system/messages
add("claude-sonnet-4.5", { messages: [UMSG("h")], system: "<thinking_mode>enabled</thinking_mode>" }, true, C(273));
add("claude-sonnet-4.5", { messages: [UMSG("<thinking_mode>interleaved</thinking_mode> do it")], system: "s" }, true, C(274));
add("claude-sonnet-4.5", { messages: [UMSG([TEXT("pre <thinking_mode>enabled</thinking_mode> post")])], system: [{ text: "<thinking_mode>interleaved</thinking_mode>" }] }, true, C(275));
add("claude-sonnet-4.5", { messages: [UMSG("h")], system: "<thinking_mode>disabled</thinking_mode>" }, true, C(276));
add("claude-sonnet-4.5", { messages: [UMSG("h")], system: "<thinking_mode>" }, true, C(277));
// model-name thinking triggers (cleanModel retains -thinking/-agentic)
add("claude-x-thinking", { messages: [UMSG("mt")] }, true, C(278));
add("foo-reason-bar", { messages: [UMSG("mt")] }, true, C(279));
add("claude-x-thinking-agentic", { messages: [UMSG("mt")] }, true, C(280));
// thinking + agentic + system + tools combined
add("claude-sonnet-4.5-thinking-agentic", {
  messages: [UMSG("q"), AMSG([TU("t1", "fn a", { p: 1 })]), UMSG([TR("t1", "done")]), UMSG("final")],
  system: "sys text",
  tools: [{ name: "fn a", input_schema: { type: "object" } }],
  max_tokens: 2048, temperature: 0.2,
  output_config: { effort: "high" },
}, true, C(281));

// ================= replay / session coupling =================
// same session id, two sequential calls -> replay hit on 2nd
add("claude-sonnet-4.5", { messages: [UMSG("first"), UMSG("second")] }, true, cred("replay-1"), E);
add("claude-sonnet-4.5", { messages: [UMSG("first"), UMSG("second"), UMSG("third")] }, true, cred("replay-1"), E2);
add("claude-sonnet-4.5", { messages: [UMSG("first"), UMSG("second"), UMSG("third")] }, true, cred("replay-1"), E);
// same session, different model -> replay miss
add("claude-opus-4.5", { messages: [UMSG("first"), UMSG("second"), UMSG("third")] }, true, cred("replay-1"), E);
// systemPrompt change busts replay
add("claude-sonnet-4.5", { messages: [UMSG("first"), UMSG("second"), UMSG("third")] , system: "different sys" }, true, cred("replay-1"), E);

// ================= odd value shapes =================
add("claude-sonnet-4.5", { messages: [UMSG("hi")], max_tokens: { $num: "NaN" } }, true, C(290)); // marker passthrough? (recorded args are plain JSON; markers only via special files)
add("claude-sonnet-4.5", { messages: [UMSG("hi")], temperature: "hot" }, true, C(291));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], top_p: "high" }, true, C(292));
add("claude-sonnet-4.5", { messages: [UMSG("hi")], extra_field: { nested: [1, 2] } }, true, C(293));
add("claude-sonnet-4.5", { messages: [UMSG("héllo wörld ✓"), AMSG("répłÿ")] }, true, C(294));
add("claude-sonnet-4.5", { messages: [UMSG("emoji 🎉🚀")] }, true, C(295));
add("claude-sonnet-4.5", { messages: [UMSG("line\nbreak\ttab")] }, true, C(296));
add("claude-sonnet-4.5", { messages: [UMSG("  padded  ")] }, true, C(297));
add("claude-sonnet-4.5", { messages: [UMSG("   ")] }, true, C(298)); // whitespace-only -> placeholder?
add("claude-sonnet-4.5", { messages: [UMSG([TEXT("   ")])] }, true, C(299));
// messages with role variants
add("claude-sonnet-4.5", { messages: [
  { role: "user", content: "u1" },
  { role: "tool", content: "tool-role-msg" },
  { role: "developer", content: "dev-msg" },
  { role: 42, content: "num-role" },
  { role: "assistant", content: "a1" },
  { role: "user", content: "u2" },
] }, true, C(300));
// image media_type edge: missing slash, trailing slash, uppercase
add("claude-sonnet-4.5", { messages: [UMSG([IMG("image/png;base64", "QQ=="), IMG("PNG", "Qg=="), IMG("a/b/c", "Qw==")])] }, true, C(301));
// tool_result is_error variants
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", {})]), UMSG([TR("t", "bad", { is_error: 1 }), TR("t2", "ok2", { is_error: 0 })])] }, true, C(302));
// deep nesting / large-ish
add("claude-sonnet-4.5", { messages: [UMSG({ deep: { deeper: [{ x: 1 }] } })] }, true, C(303));
add("claude-sonnet-4.5", { messages: [UMSG("q"), AMSG([TU("t", "n", { nested: { arr: [1, { b: 2 }] } })]), UMSG([TR("t", "r")])] }, true, C(304));

// stream flag variants (unused but recorded)
add("claude-sonnet-4.5", { messages: [UMSG("s")] }, false, C(305));
add("claude-sonnet-4.5", { messages: [UMSG("s")] }, null, C(306));
add("claude-sonnet-4.5", { messages: [UMSG("s")] }, 0, C(307));

// entropy variants
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(308), { now: 0 });
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(309), { now: -62167219200000 }); // year 0
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(310), { now: 253402300799999 });  // 9999-12-31
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(311), { now: 8.64e15 + 1 });      // invalid -> RangeError
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(312), { now: "2026-01-01T00:00:00.000Z" }); // string now -> Date parse
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(313), { now: null });
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(314), {});
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(315), null);
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(316), undefined);
add("claude-sonnet-4.5", { messages: [UMSG("e")] }, true, C(317), { now: 1767225600000.9 }); // fractional ms

// canonicalize stress: tool pairs across merged user turns
add("claude-sonnet-4.5", { messages: [
  UMSG("q1"), AMSG([TU("a", "toolA", {})]), UMSG([TR("a", "r1")]),
  UMSG("extra user text"), AMSG("mid"), UMSG("q2"),
] }, true, C(320));
add("claude-sonnet-4.5", { messages: [
  UMSG("q"), AMSG([TU("a", "toolA", {}), TU("b", "toolB", {})]),
  UMSG([TR("a", "ra"), TR("b", "rb"), TEXT("notes")]),
] }, true, C(321));
add("claude-sonnet-4.5", { messages: [
  UMSG("q"), AMSG([TU("a", "toolA", {})]), UMSG([TR("a", "ra")]), UMSG([TR("a", "ra2")]),
] }, true, C(322)); // duplicate result for same id
add("claude-sonnet-4.5", { messages: [
  UMSG("q"), AMSG([TU("a", "toolA", {})]), UMSG([TR("a", "ra")]), AMSG("reply"), UMSG("done"),
] }, true, C(323));
// tools + effort + agentic all together on gpt
add("gpt-5.6-sol", {
  messages: [UMSG("q"), AMSG([TU("t", "fn", {})]), UMSG([TR("t", "r")])],
  tools: [{ name: "fn", input_schema: { type: "object", properties: {} } }],
  reasoning_effort: "xhigh",
  system: "sys",
}, true, C(324));

import { writeFileSync } from "node:fs";
console.log(JSON.stringify(cases.length));
writeFileSync(
  new URL("./inputs.jsonl", import.meta.url),
  cases.map((c) => JSON.stringify(c)).join("\n") + "\n"
);
