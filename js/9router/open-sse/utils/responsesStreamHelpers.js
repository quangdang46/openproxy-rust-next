// Helpers for OpenAI Responses API streaming termination + event framing
import { FORMATS } from "../translator/formats.js";
import { formatSSE } from "./streamHelpers.js";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustHelpers = require("../../../../rust/responses-stream-helpers/index.cjs");

// Ported to Rust: rust/responses-stream-helpers (pure event-name/status logic;
// the terminal-event set lives in the Rust port).
export function getOpenAIResponsesEventName(eventName, chunk) {
  return rustHelpers.getOpenAIResponsesEventName(eventName, chunk);
}

export function isOpenAIResponsesTerminalEvent(eventName, chunk) {
  return rustHelpers.isOpenAIResponsesTerminalEvent(eventName, chunk);
}

const sharedEncoder = new TextEncoder();

// Encoded response.failed + [DONE] payload for aborted/stalled Responses passthrough streams
export function buildAbortedResponsesTerminalBytes() {
  return sharedEncoder.encode(`${formatIncompleteOpenAIResponsesStreamFailure()}data: [DONE]\n\n`);
}

// Synthesize a response.failed event for streams that close without a terminal event
export function formatIncompleteOpenAIResponsesStreamFailure() {
  return formatSSE({
    event: "response.failed",
    data: {
      type: "response.failed",
      response: {
        id: `resp_${Date.now()}`,
        status: "failed",
        error: {
          type: "stream_error",
          code: "stream_disconnected",
          message: "stream closed before response.completed"
        }
      }
    }
  }, FORMATS.OPENAI_RESPONSES);
}
