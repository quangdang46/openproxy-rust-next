// Deterministic oracle for openai-to-antigravity.js — register() pulls the
// whole translator registry, so record/diff run against this staged copy.
// Contract: (chunk, state, entropy) -> { response, state }.
// `entropy.now` replaces Date.now(); state mutations are returned, not relied on.
import { extractReasoningText } from "../../js/9router/open-sse/translator/concerns/reasoning.js";

const GEMINI_ROLE_MODEL = "model";
const OPENAI_FINISH_STOP = "stop";
const OPENAI_FINISH_LENGTH = "length";
const OPENAI_FINISH_TOOL_CALLS = "tool_calls";
const OPENAI_FINISH_CONTENT_FILTER = "content_filter";
const GEMINI_FINISH_STOP = "STOP";
const GEMINI_FINISH_MAX_TOKENS = "MAX_TOKENS";
const GEMINI_FINISH_SAFETY = "SAFETY";

function inner(chunk, state, now) {
  if (!chunk) return null;

  const choice = chunk.choices?.[0];
  if (!choice) {
    if (chunk.usage) {
      state._usage = chunk.usage;
    }
    return null;
  }

  const delta = choice.delta || {};
  const finishReason = choice.finish_reason;

  // Init state
  if (!state._toolCallAccum) state._toolCallAccum = {};
  if (!state._responseId) state._responseId = chunk.id || `resp_${now}`;
  if (!state._modelVersion) state._modelVersion = chunk.model || "";

  const parts = [];

  const reasoningText = extractReasoningText(delta);
  if (reasoningText) {
    parts.push({ thought: true, text: reasoningText });
  }

  if (delta.content) {
    parts.push({ text: delta.content });
  }

  if (delta.tool_calls) {
    for (const tc of delta.tool_calls) {
      const idx = tc.index ?? 0;
      if (!state._toolCallAccum[idx]) {
        state._toolCallAccum[idx] = { id: "", name: "", arguments: "" };
      }
      const accum = state._toolCallAccum[idx];
      if (tc.id) accum.id = tc.id;
      if (tc.function?.name) accum.name += tc.function.name;
      if (tc.function?.arguments) accum.arguments += tc.function.arguments;
    }
    if (parts.length === 0 && !finishReason) return null;
  }

  if (finishReason) {
    const indices = Object.keys(state._toolCallAccum);
    for (const idx of indices) {
      const accum = state._toolCallAccum[idx];
      let args = {};
      try { args = JSON.parse(accum.arguments); } catch { /* empty */ }
      const originalName = state.toolNameMap?.get(accum.name) || accum.name;
      parts.push({
        functionCall: {
          name: originalName,
          args
        }
      });
    }
  }

  if (parts.length === 0 && !finishReason) return null;

  if (parts.length === 0 && finishReason) {
    parts.push({ text: "" });
  }

  const candidate = { content: { role: GEMINI_ROLE_MODEL, parts } };

  if (finishReason) {
    const reasonMap = {
      [OPENAI_FINISH_STOP]: GEMINI_FINISH_STOP,
      [OPENAI_FINISH_LENGTH]: GEMINI_FINISH_MAX_TOKENS,
      [OPENAI_FINISH_TOOL_CALLS]: GEMINI_FINISH_STOP,
      [OPENAI_FINISH_CONTENT_FILTER]: GEMINI_FINISH_SAFETY
    };
    candidate.finishReason = reasonMap[finishReason] || GEMINI_FINISH_STOP;
  }

  const response = {
    candidates: [candidate],
    modelVersion: state._modelVersion,
    responseId: state._responseId
  };

  const usage = chunk.usage || state._usage;
  if (usage) {
    response.usageMetadata = {
      promptTokenCount: usage.prompt_tokens || 0,
      candidatesTokenCount: usage.completion_tokens || 0,
      totalTokenCount: usage.total_tokens || 0
    };
    if (usage.completion_tokens_details?.reasoning_tokens) {
      response.usageMetadata.thoughtsTokenCount = usage.completion_tokens_details.reasoning_tokens;
    }
    if (usage.prompt_tokens_details?.cached_tokens) {
      response.usageMetadata.cachedContentTokenCount = usage.prompt_tokens_details.cached_tokens;
    }
  }

  return { response };
}

export function openaiToAntigravityResponse(chunk, state, entropy) {
  return { response: inner(chunk, state, entropy.now), state };
}
