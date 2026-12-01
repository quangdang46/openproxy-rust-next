// Deterministic oracle for ollama-to-openai.js — register() pulls the whole
// translator registry, so record/diff run against this staged copy.
// Contract:
//   ollamaToOpenAIResponse(chunk, state, entropy) -> { response, state }
//   ollamaBodyToOpenAI(body, entropy) -> response
// `entropy.now` replaces every Date.now() (state.ollama.id/created,
// chatcmpl- ids, fallbackToolCallId's call_${i}_${now}).

const ROLE_ASSISTANT = "assistant";
const OPENAI_BLOCK_FUNCTION = "function";
const OPENAI_FINISH_TOOL_CALLS = "tool_calls";
const OPENAI_FINISH_LENGTH = "length";
const OPENAI_FINISH_STOP = "stop";

const n = (v) => (typeof v === "number" ? v : 0);

function buildUsage({ promptTokens, completionTokens, totalTokens, cachedTokens = 0, cacheCreationTokens = 0, reasoningTokens = 0 }) {
  const usage = { prompt_tokens: promptTokens, completion_tokens: completionTokens, total_tokens: totalTokens };
  if (cachedTokens > 0 || cacheCreationTokens > 0) {
    usage.prompt_tokens_details = {};
    if (cachedTokens > 0) usage.prompt_tokens_details.cached_tokens = cachedTokens;
    if (cacheCreationTokens > 0) usage.prompt_tokens_details.cache_creation_tokens = cacheCreationTokens;
  }
  if (reasoningTokens > 0) {
    usage.completion_tokens_details = { reasoning_tokens: reasoningTokens };
  }
  return usage;
}

function toOpenAIUsage(raw, kind, _now) {
  // original guard: no extractor / falsy / non-object raw -> null
  if (!raw || typeof raw !== "object") return null;
  // only "ollama" needed here
  const input = n(raw.prompt_eval_count),
    output = n(raw.eval_count),
    cached = n(raw.prompt_eval_cached_count);
  return buildUsage({ promptTokens: input, completionTokens: output, totalTokens: input + output, cachedTokens: cached });
}

function toOpenAIFinish(reason, format) {
  // only "ollama"/"kiro" shared case needed: tool_calls/tool_use→tool_calls,
  // length/max_tokens→length, default→stop. `reason || STOP` is NOT applied
  // for kiro/ollama (default branch returns STOP unconditionally).
  switch (reason) {
    case "tool_calls":
    case "tool_use": return OPENAI_FINISH_TOOL_CALLS;
    case "length":
    case "max_tokens": return OPENAI_FINISH_LENGTH;
    default: return OPENAI_FINISH_STOP;
  }
}

function fallbackToolCallId(index, now) {
  return index === undefined ? `call_${now}` : `call_${index}_${now}`;
}

function buildChunk({ id, created, model }, delta, finishReason = null) {
  return {
    id,
    object: "chat.completion.chunk",
    created,
    model,
    choices: [{ index: 0, delta, finish_reason: finishReason }],
  };
}

function extractUsage(ollamaChunk, now) {
  return toOpenAIUsage(ollamaChunk, "ollama", now);
}

function convertToolCalls(toolCalls, now) {
  return toolCalls.map((tc, i) => ({
    index: tc.function?.index ?? i,
    id: tc.id || fallbackToolCallId(i, now),
    type: OPENAI_BLOCK_FUNCTION,
    function: {
      name: tc.function?.name || "",
      arguments: typeof tc.function?.arguments === "string"
        ? tc.function.arguments
        : JSON.stringify(tc.function?.arguments || {})
    }
  }));
}

function innerResponse(chunk, state, now) {
  if (!chunk || typeof chunk !== "object") return null;

  if (!state.ollama) {
    state.ollama = {
      id: `chatcmpl-${now}`,
      created: Math.floor(now / 1000),
      model: chunk.model || state.model
    };
  }

  const { id, created, model } = state.ollama;

  if (chunk.done) {
    const usage = extractUsage(chunk, now);
    let finishReason = toOpenAIFinish(chunk.done_reason, "ollama");
    if (chunk.done_reason === OPENAI_FINISH_TOOL_CALLS || state.hadToolCalls) {
      finishReason = OPENAI_FINISH_TOOL_CALLS;
    }
    const doneChunk = buildChunk({ id, created, model }, {}, finishReason);
    doneChunk.usage = usage;
    return doneChunk;
  }

  const message = chunk.message;
  if (!message) return null;

  const content = typeof message.content === "string" ? message.content : "";
  const thinking = typeof message.thinking === "string" ? message.thinking : "";
  const toolCalls = Array.isArray(message.tool_calls) ? message.tool_calls : null;

  if (!content && !thinking && !toolCalls) return null;

  if (content) {
    state.accumulatedContent = (state.accumulatedContent || "") + content;
  }
  if (thinking) {
    state.accumulatedThinking = (state.accumulatedThinking || "") + thinking;
  }

  const delta = {};
  if (content) delta.content = content;
  if (thinking) delta.reasoning_content = thinking;

  if (toolCalls) {
    state.hadToolCalls = true;
    delta.tool_calls = convertToolCalls(toolCalls, now);
  }

  return buildChunk({ id, created, model }, delta, null);
}

export function ollamaToOpenAIResponse(chunk, state, entropy) {
  return { response: innerResponse(chunk, state, entropy.now), state };
}

function innerBody(body, now) {
  const msg = body.message || {};
  const content = msg.content || "";
  const thinking = msg.thinking || "";
  const toolCalls = Array.isArray(msg.tool_calls) ? msg.tool_calls : [];

  const message = { role: ROLE_ASSISTANT };
  if (content) message.content = content;
  if (thinking) message.reasoning_content = thinking;
  if (toolCalls.length > 0) message.tool_calls = convertToolCalls(toolCalls, now);
  if (!message.content && !message.tool_calls) message.content = "";

  let finishReason = toOpenAIFinish(body.done_reason, "ollama");
  if (toolCalls.length > 0) finishReason = OPENAI_FINISH_TOOL_CALLS;

  return {
    id: `chatcmpl-${now}`,
    object: "chat.completion",
    created: Math.floor(now / 1000),
    model: body.model || "ollama",
    choices: [{ index: 0, message, finish_reason: finishReason }],
    usage: extractUsage(body, now)
  };
}

export function ollamaBodyToOpenAI(body, entropy) {
  return innerBody(body, entropy.now);
}
