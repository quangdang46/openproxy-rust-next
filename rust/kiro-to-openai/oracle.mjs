// Deterministic oracle for kiro-to-openai.js — register() pulls the whole
// translator registry, so record/diff run against this staged copy.
// Contract:
//   kiroToOpenAIResponse(chunk, state, entropy) -> { response, state }
// `entropy.now` replaces every Date.now() (chatcmpl id, created seconds,
// fallbackToolCallId timestamp). `state` mutations round-trip; the JS
// original returns a single chunk object or null (NOT an array).

const ROLE = { ASSISTANT: "assistant" };
const ROLE_ASSISTANT = ROLE.ASSISTANT;
const OPENAI_BLOCK_FUNCTION = "function";

const n = (v) => (typeof v === "number" ? v : 0);
const truthyNum = (x) => x !== 0 && !Number.isNaN(x);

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

// concerns/usage.js toOpenAIUsage — kiro extractor only.
function toOpenAIUsage(raw, kind) {
  if (!raw || typeof raw !== "object") return null;
  if (kind === "kiro") {
    const input = n(raw.inputTokens);
    const output = n(raw.outputTokens);
    const pick = (xs) => {
      for (const x of xs) if (truthyNum(x)) return x;
      return xs[2];
    };
    const cached = pick([n(raw.cache_read_input_tokens), n(raw.cachedTokens), n(raw.cached_tokens)]);
    const cacheCreate = n(raw.cache_creation_input_tokens);
    const out = { promptTokens: input, completionTokens: output, totalTokens: input + output };
    if (cached > 0) out.cachedTokens = cached;
    if (cacheCreate > 0) out.cacheCreationTokens = cacheCreate;
    return buildUsage({
      promptTokens: out.promptTokens,
      completionTokens: out.completionTokens,
      totalTokens: out.totalTokens,
      cachedTokens: out.cachedTokens || 0,
      cacheCreationTokens: out.cacheCreationTokens || 0,
    });
  }
  return null;
}

// concerns/finishReason.js toOpenAIFinish — kiro + default branches.
function toOpenAIFinish(reason, format) {
  if (format === "kiro") {
    switch (reason) {
      case "tool_calls": case "tool_use": return "tool_calls";
      case "length": case "max_tokens": return "length";
      default: return "stop";
    }
  }
  return reason ? reason : "stop";
}

// concerns/reasoning.js reasoningDelta.
function reasoningDelta(text, withRole = false) {
  return withRole
    ? { role: ROLE_ASSISTANT, reasoning_content: text }
    : { reasoning_content: text };
}

// concerns/chunk.js buildChunk.
function buildChunk({ id, created, model }, delta, finishReason = null) {
  return {
    id,
    object: "chat.completion.chunk",
    created,
    model,
    choices: [{ index: 0, delta, finish_reason: finishReason }],
  };
}

// concerns/toolCall.js fallbackToolCallId with injected now (no index arg).
function fallbackToolCallId(now) {
  return `call_${now}`;
}

function chunkMeta(state) {
  return { id: state.responseId, created: state.created, model: state.model || "kiro" };
}

// Kiro only accepts sanitized tool names; the request translator leaves the
// reverse map on the stream state so calls come back under the client's names.
function restoreToolName(state, name) {
  const raw = name || "";
  const map = state?.toolNameMap;
  return map && typeof map.get === "function" && map.has(raw) ? map.get(raw) : raw;
}

function inner(chunk, state, now) {
  if (!chunk) return null;

  // If chunk is already in OpenAI format (from executor transform), return it
  // with the client's tool names restored.
  if (chunk.object === "chat.completion.chunk" && chunk.choices) {
    if (!state?.toolNameMap?.size) return chunk;
    return {
      ...chunk,
      choices: chunk.choices.map((choice) => {
        const calls = choice?.delta?.tool_calls;
        if (!Array.isArray(calls)) return choice;
        return {
          ...choice,
          delta: {
            ...choice.delta,
            tool_calls: calls.map((tc) => tc?.function?.name
              ? { ...tc, function: { ...tc.function, name: restoreToolName(state, tc.function.name) } }
              : tc),
          },
        };
      }),
    };
  }

  // Handle string chunk (raw SSE data)
  let data = chunk;
  if (typeof chunk === "string") {
    // Parse SSE format: event:xxx\ndata:xxx
    const lines = chunk.split("\n");
    let eventType = "";
    let eventData = "";

    for (const line of lines) {
      if (line.startsWith("event:")) {
        eventType = line.slice(6).trim();
      } else if (line.startsWith(":event-type:")) {
        eventType = line.slice(12).trim();
      } else if (line.startsWith("data:")) {
        eventData = line.slice(5).trim();
      } else if (line.startsWith(":content-type:")) {
        // Skip content-type header
      } else if (line.trim() && !line.startsWith(":")) {
        // Raw JSON data
        eventData = line.trim();
      }
    }

    if (!eventData) return null;

    try {
      data = JSON.parse(eventData);
      data._eventType = eventType;
    } catch {
      // Not JSON, might be raw text
      data = { text: eventData, _eventType: eventType };
    }
  }

  // Initialize state if needed
  if (!state.responseId) {
    state.responseId = `chatcmpl-${now}`;
    state.created = Math.floor(now / 1000);
    state.chunkIndex = 0;
  }

  const eventType = data._eventType || data.event || "";

  // Handle different Kiro event types
  if (eventType === "assistantResponseEvent" || data.assistantResponseEvent) {
    const content = data.assistantResponseEvent?.content || data.content || "";
    if (!content) return null;

    const openaiChunk = buildChunk(chunkMeta(state), {
      ...(state.chunkIndex === 0 ? { role: ROLE.ASSISTANT } : {}),
      content: content
    }, null);

    state.chunkIndex++;
    return openaiChunk;
  }

  // Handle reasoning/thinking events.
  if (eventType === "reasoningContentEvent" || data.reasoningContentEvent) {
    const reasoning = data.reasoningContentEvent || data;
    const content = (typeof reasoning === "string")
      ? reasoning
      : (reasoning.text || reasoning.content || data.content || "");
    if (!content) return null;

    const openaiChunk = buildChunk(chunkMeta(state), reasoningDelta(content, state.chunkIndex === 0), null);

    state.chunkIndex++;
    return openaiChunk;
  }

  // Handle tool use events
  if (eventType === "toolUseEvent" || data.toolUseEvent) {
    state.hadToolUse = true;
    const toolUse = data.toolUseEvent || data;
    const toolCallId = toolUse.toolUseId || fallbackToolCallId(now);
    const toolName = restoreToolName(state, toolUse.name);
    const toolInput = toolUse.input || {};

    const openaiChunk = buildChunk(chunkMeta(state), {
      ...(state.chunkIndex === 0 ? { role: ROLE.ASSISTANT } : {}),
      tool_calls: [{
        index: 0,
        id: toolCallId,
        type: OPENAI_BLOCK_FUNCTION,
        function: {
          name: toolName,
          arguments: JSON.stringify(toolInput)
        }
      }]
    }, null);

    state.chunkIndex++;
    return openaiChunk;
  }

  // Handle completion/done events
  if (eventType === "messageStopEvent" || eventType === "done" || data.messageStopEvent) {
    // tool_calls when a tool was used this turn, else stop (kiro upstream has no explicit reason)
    const finishReason = toOpenAIFinish(state.hadToolUse ? "tool_use" : "stop", "kiro");
    state.finishReason = finishReason; // Mark for usage injection in stream.js

    const openaiChunk = buildChunk(chunkMeta(state), {}, finishReason);

    // Include usage in final chunk if available
    if (state.usage && typeof state.usage === "object") {
      openaiChunk.usage = state.usage;
    }

    return openaiChunk;
  }

// Handle usage events
  if (eventType === "usageEvent" || data.usageEvent) {
    const usage = toOpenAIUsage(data.usageEvent || data, "kiro");
    if (usage) state.usage = usage;
    return null;
  }

  // Unknown event type - skip
  return null;
}

export function kiroToOpenAIResponse(chunk, state, entropy) {
  const response = inner(chunk, state, entropy.now);
  return { response, state };
}
