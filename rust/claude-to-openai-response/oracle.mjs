// Deterministic oracle for response/claude-to-openai.js — register() pulls
// the whole translator registry, so record/diff run against this staged copy.
// Contract:
//   claudeToOpenAIResponse(chunk, state, entropy) -> { response, state }
// `entropy.now` replaces every Date.now() (msg_ fallback id + created
// seconds inside createChunk — the original calls Date.now() per chunk).
// `state` mutations round-trip (messageId/model/toolCallIndex/usage/
// toolCalls Map entries/finishReason*/serverToolBlockIndex/textBlockStarted).
// Inlined deps: buildChunk, reasoningDelta, toOpenAIUsage (claude branch),
// toOpenAIFinish (claude branch), ROLE/OPENAI_BLOCK/CLAUDE_BLOCK/OPENAI_FINISH.

const ROLE_ASSISTANT = "assistant";
const OPENAI_BLOCK_FUNCTION = "function";
const CLAUDE_BLOCK_TEXT = "text";
const CLAUDE_BLOCK_TOOL_USE = "tool_use";
const OPENAI_FINISH = {
  STOP: "stop",
  LENGTH: "length",
  TOOL_CALLS: "tool_calls",
  CONTENT_FILTER: "content_filter",
};
const CLAUDE_STOP = {
  END_TURN: "end_turn",
  MAX_TOKENS: "max_tokens",
  TOOL_USE: "tool_use",
  STOP_SEQUENCE: "stop_sequence",
  REFUSAL: "refusal",
};

// concerns/chunk.js buildChunk — {id,created,model} supplied by caller.
function buildChunk({ id, created, model }, delta, finishReason = null) {
  return {
    id,
    object: "chat.completion.chunk",
    created,
    model,
    choices: [{ index: 0, delta, finish_reason: finishReason }],
  };
}

// concerns/reasoning.js reasoningDelta(text, withRole = false)
function reasoningDelta(text, withRole = false) {
  return withRole
    ? { role: ROLE_ASSISTANT, reasoning_content: text }
    : { reasoning_content: text };
}

// concerns/usage.js buildUsage + toOpenAIUsage — claude extractor only.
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
function toOpenAIUsage(raw, kind) {
  if (!raw || typeof raw !== "object") return null;
  if (kind === "claude") {
    const input = n(raw.input_tokens), output = n(raw.output_tokens);
    const cacheRead = n(raw.cache_read_input_tokens), cacheCreate = n(raw.cache_creation_input_tokens);
    const prompt = input + cacheRead + cacheCreate;
    return buildUsage({ promptTokens: prompt, completionTokens: output, totalTokens: prompt + output, cachedTokens: cacheRead, cacheCreationTokens: cacheCreate });
  }
  return null;
}

// concerns/finishReason.js toOpenAIFinish — claude branch.
function toOpenAIFinish(reason, format) {
  if (format === "claude") {
    switch (reason) {
      case CLAUDE_STOP.END_TURN: return OPENAI_FINISH.STOP;
      case CLAUDE_STOP.MAX_TOKENS: return OPENAI_FINISH.LENGTH;
      case CLAUDE_STOP.TOOL_USE: return OPENAI_FINISH.TOOL_CALLS;
      case CLAUDE_STOP.STOP_SEQUENCE: return OPENAI_FINISH.STOP;
      case CLAUDE_STOP.REFUSAL: return OPENAI_FINISH.CONTENT_FILTER;
      default: return OPENAI_FINISH.STOP;
    }
  }
  return reason || OPENAI_FINISH.STOP;
}

const convertStopReason = (reason) => toOpenAIFinish(reason, "claude");

function inner(chunk, state, now) {
  if (!chunk) return null;

  const results = [];
  const event = chunk.type;

  // Create OpenAI chunk helper (Date.now -> now)
  const createChunk = (delta, finishReason = null) =>
    buildChunk(
      { id: `chatcmpl-${state.messageId}`, created: Math.floor(now / 1000), model: state.model },
      delta,
      finishReason
    );

  switch (event) {
    case "message_start": {
      state.messageId = chunk.message?.id || `msg_${now}`;
      state.model = chunk.message?.model;
      state.toolCallIndex = 0;
      const startUsage = chunk.message?.usage;
      if (startUsage && typeof startUsage === "object") {
        const inputTokens = typeof startUsage.input_tokens === "number" ? startUsage.input_tokens : 0;
        const cacheReadTokens = typeof startUsage.cache_read_input_tokens === "number" ? startUsage.cache_read_input_tokens : 0;
        const cacheCreationTokens = typeof startUsage.cache_creation_input_tokens === "number" ? startUsage.cache_creation_input_tokens : 0;
        const promptTokens = inputTokens + cacheReadTokens + cacheCreationTokens;
        state.usage = {
          prompt_tokens: promptTokens,
          completion_tokens: 0,
          total_tokens: promptTokens,
          input_tokens: inputTokens,
          output_tokens: 0
        };
        if (cacheReadTokens > 0) state.usage.cache_read_input_tokens = cacheReadTokens;
        if (cacheCreationTokens > 0) state.usage.cache_creation_input_tokens = cacheCreationTokens;
      }
      results.push(createChunk({ role: ROLE_ASSISTANT }));
      break;
    }

    case "content_block_start": {
      const block = chunk.content_block;
      if (block?.type === "server_tool_use") {
        state.serverToolBlockIndex = chunk.index;
        break;
      }
      if (block?.type === CLAUDE_BLOCK_TEXT) {
        state.textBlockStarted = true;
      } else if (block?.type === CLAUDE_BLOCK_TOOL_USE) {
        const toolCallIndex = state.toolCallIndex++;
        const toolName = state.toolNameMap?.get(block.name) || block.name;
        const toolCall = {
          index: toolCallIndex,
          id: block.id,
          type: OPENAI_BLOCK_FUNCTION,
          function: {
            name: toolName,
            arguments: ""
          }
        };
        state.toolCalls.set(chunk.index, toolCall);
        results.push(createChunk({ tool_calls: [toolCall] }));
      }
      break;
    }

    case "content_block_delta": {
      if (chunk.index === state.serverToolBlockIndex) break;
      const delta = chunk.delta;
      if (delta?.type === "text_delta" && delta.text) {
        results.push(createChunk({ content: delta.text }));
      } else if (delta?.type === "thinking_delta" && delta.thinking) {
        results.push(createChunk(reasoningDelta(delta.thinking)));
      } else if (delta?.type === "input_json_delta" && delta.partial_json) {
        const toolCall = state.toolCalls.get(chunk.index);
        if (toolCall) {
          toolCall.function.arguments += delta.partial_json;
          results.push(createChunk({
            tool_calls: [{
              index: toolCall.index,
              id: toolCall.id,
              function: { arguments: delta.partial_json }
            }]
          }));
        }
      }
      break;
    }

    case "content_block_stop": {
      if (chunk.index === state.serverToolBlockIndex) {
        state.serverToolBlockIndex = -1;
        break;
      }
      state.textBlockStarted = false;
      state.thinkingBlockStarted = false;
      break;
    }

    case "message_delta": {
      if (chunk.usage && typeof chunk.usage === "object") {
        const prev = state.usage || {};
        const inputTokens = typeof chunk.usage.input_tokens === "number" ? chunk.usage.input_tokens : (prev.input_tokens || 0);
        const outputTokens = typeof chunk.usage.output_tokens === "number" ? chunk.usage.output_tokens : 0;
        const cacheReadTokens = typeof chunk.usage.cache_read_input_tokens === "number" ? chunk.usage.cache_read_input_tokens : (prev.cache_read_input_tokens || 0);
        const cacheCreationTokens = typeof chunk.usage.cache_creation_input_tokens === "number" ? chunk.usage.cache_creation_input_tokens : (prev.cache_creation_input_tokens || 0);

        const promptTokens = inputTokens + cacheReadTokens + cacheCreationTokens;

        state.usage = {
          prompt_tokens: promptTokens,
          completion_tokens: outputTokens,
          total_tokens: promptTokens + outputTokens,
          input_tokens: inputTokens,
          output_tokens: outputTokens
        };

        if (cacheReadTokens > 0) state.usage.cache_read_input_tokens = cacheReadTokens;
        if (cacheCreationTokens > 0) state.usage.cache_creation_input_tokens = cacheCreationTokens;
      }

      if (chunk.delta?.stop_reason) {
        state.finishReason = convertStopReason(chunk.delta.stop_reason);
        const refusalNote = chunk.delta.stop_reason === "refusal" && chunk.delta.stop_details?.explanation;
        if (refusalNote) {
          results.push(createChunk({ content: refusalNote }));
        }
        const finalChunk = createChunk({}, state.finishReason);

        if (state.usage) {
          finalChunk.usage = toOpenAIUsage({
            input_tokens: state.usage.input_tokens || 0,
            output_tokens: state.usage.output_tokens || 0,
            cache_read_input_tokens: state.usage.cache_read_input_tokens,
            cache_creation_input_tokens: state.usage.cache_creation_input_tokens
          }, "claude");
        }

        results.push(finalChunk);
        state.finishReasonSent = true;
      }
      break;
    }

    case "message_stop": {
      if (!state.finishReasonSent) {
        const finishReason = state.finishReason || (state.toolCalls?.size > 0 ? OPENAI_FINISH.TOOL_CALLS : OPENAI_FINISH.STOP);
        const usageObj = (state.usage && typeof state.usage === 'object') ? {
          usage: {
            prompt_tokens: state.usage.input_tokens || 0,
            completion_tokens: state.usage.output_tokens || 0,
            total_tokens: (state.usage.input_tokens || 0) + (state.usage.output_tokens || 0)
          }
        } : {};
        results.push({ ...createChunk({}, finishReason), ...usageObj });
        state.finishReasonSent = true;
      }
      break;
    }
  }

  return results.length > 0 ? results : null;
}

export function claudeToOpenAIResponse(chunk, state, entropy) {
  const response = inner(chunk, state, entropy.now);
  return { response, state };
}
