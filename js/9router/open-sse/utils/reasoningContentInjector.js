// Some thinking-mode providers (DeepSeek, Kimi, MiniMax, ...) require reasoning_content
// to be echoed back on assistant messages. Clients in OpenAI format don't send it,
// so we inject a non-empty placeholder to satisfy upstream validation.
//
// MIGRATED: business logic lives in Rust — rust/reasoning-content-injector
// (unit `open-sse/utils/reasoningContentInjector.js`, export `injectReasoningContent`).
// This module is now only the N-API adapter; Rust errors surface as errors.
import { injectReasoningContent } from "../../../../rust/reasoning-content-injector/index.cjs";

export { injectReasoningContent };
