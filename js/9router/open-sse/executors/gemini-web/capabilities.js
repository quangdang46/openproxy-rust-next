// Request-contract guards for the Gemini Web executor.
//
// gemini-web is not an API client. It launches Playwright, types ONE flat
// prompt string into the gemini.google.com `.ql-editor` contenteditable,
// presses Enter, and captures the first `StreamGenerate` response off the page.
// There is no JSON request body on the wire, which makes two OpenAI controls
// structurally impossible to honor:
//
//   • `reasoning_effort` — no field exists to carry a thinking budget.
//   • forced `tool_choice` — the tools support gemini-web does have is the
//     prompt-emulation shim: it ASKS the model, in prose, to answer with
//     `<tool>{...}</tool>` and parses whatever comes back. That is best-effort
//     by construction. "required" / "any" / a named function is a GUARANTEE,
//     and a prompt cannot make one.
//
// Deliberately NOT rejected — these are already satisfied or already work:
//   • `reasoning_effort: "none" | "minimal"` — a non-thinking provider
//     trivially complies.
//   • `tool_choice: "auto" | "none"` and plain `tools[]` — the emulation path.

// Pure guards live in the `gemini-web-capabilities-rs` native crate.
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const native = require("../../../../../rust/gemini-web-capabilities/index.cjs");

/** `error.code` on every compatibility rejection raised here. */
export const GEMINI_WEB_UNSUPPORTED_CONTROL_CODE = "unsupported_control_for_provider";

/**
 * True when `tool_choice` demands a tool call. Covers the OpenAI strings
 * ("required"), the Anthropic-flavored ones the translators also emit ("any"),
 * and the object forms that name a function or force any tool. "auto" / "none"
 * and every unrecognized shape are treated as non-forcing — this guard only
 * blocks contracts it is certain gemini-web cannot keep.
 */
export function isForcingToolChoice(toolChoice) {
  return native.isForcingToolChoice(toolChoice);
}

/** True when `reasoning_effort` asks for MORE thinking than "none at all". */
export function requestsThinkingBudget(reasoningEffort) {
  return native.requestsThinkingBudget(reasoningEffort);
}

/**
 * Inspect an OpenAI-shaped request body for controls gemini-web cannot honor.
 * Returns the first violation found, or `null` when the request is servable.
 */
export function checkGeminiWebUnsupportedControls(body) {
  return native.checkGeminiWebUnsupportedControls(body);
}
