// Deterministic oracle for commandcode-to-openai.js — register() pulls the
// whole translator registry, so record/diff run against this staged copy.
// Contract:
//   commandCodeToOpenAIResponse(chunk, state, entropy) -> { response, state }
// `entropy.now` replaces every Date.now(): ensureState's chatcmpl id +
// created seconds, and fallbackToolCallId's timestamp. State mutations
// (responseId/created/model/chunkIndex/toolIndex/toolIndexById/openTools/
// openText/finishReason/usage) round-trip through the returned `state`.

const ROLE_ASSISTANT = "assistant";
const OPENAI_BLOCK_FUNCTION = "function";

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

// Port of concerns/usage.js toOpenAIUsage — commandcode extractor only.
function toOpenAIUsage(raw, kind) {
  if (!raw || typeof raw !== "object") return null;
  if (kind === "commandcode") {
    const input = n(raw.inputTokens);
    const output = n(raw.outputTokens);
    const total = typeof raw.totalTokens === "number" ? raw.totalTokens : input + output;
    const details = raw.inputTokenDetails;
    const cached = n(details && details.cacheReadTokens);
    const cacheCreate = n(details && details.cacheWriteTokens);
    return buildUsage({
      promptTokens: input,
      completionTokens: output,
      totalTokens: total,
      cachedTokens: cached,
      cacheCreationTokens: cacheCreate,
    });
  }
  return null;
}

// Port of concerns/finishReason.js toOpenAIFinish — commandcode + default.
function toOpenAIFinish(reason, format) {
  if (format === "commandcode") {
    switch (reason) {
      case "stop": return "stop";
      case "length": return "length";
      case "tool-calls":
      case "tool_use": return "tool_calls";
      case "content-filter": return "content_filter";
      case "error": return "stop";
      default: return reason ? reason : "stop";
    }
  }
  return reason ? reason : "stop";
}

// Port of concerns/reasoning.js reasoningDelta.
function reasoningDelta(text, withRole = false) {
  return withRole
    ? { role: ROLE_ASSISTANT, reasoning_content: text }
    : { reasoning_content: text };
}

// Port of concerns/chunk.js buildChunk.
function buildChunk({ id, created, model }, delta, finishReason = null) {
  return {
    id,
    object: "chat.completion.chunk",
    created,
    model,
    choices: [{ index: 0, delta, finish_reason: finishReason }],
  };
}

// Port of concerns/toolCall.js fallbackToolCallId with injected now.
function fallbackToolCallId(index, now) {
  return index === undefined ? `call_${now}` : `call_${index}_${now}`;
}

function ensureState(state, model, now) {
  if (!state.responseId) {
    state.responseId = `chatcmpl-${now}`;
    state.created = Math.floor(now / 1000);
    state.model = state.model || model || "commandcode";
    state.chunkIndex = 0;
    state.toolIndex = 0;
    state.toolIndexById = new Map();
    state.openTools = new Set();
    state.openText = false;
    state.finishReason = null;
    state.usage = null;
  }
}

function makeChunk(state, delta, finishReason = null) {
  return buildChunk(
    { id: state.responseId, created: state.created, model: state.model },
    delta,
    finishReason
  );
}

const mapFinishReason = (reason) => toOpenAIFinish(reason, "commandcode");

function inner(chunk, state, now) {
  if (!chunk) return null;

  // Already-OpenAI chunk: pass through
  if (chunk && typeof chunk === "object" && chunk.object === "chat.completion.chunk") {
    return chunk;
  }

  // Parse string lines coming out of upstream
  let event = chunk;
  if (typeof chunk === "string") {
    const line = chunk.trim();
    if (!line) return null;
    // Tolerate raw "data: {...}" framing if the upstream wrapper inserts it
    const json = line.startsWith("data:") ? line.slice(5).trim() : line;
    if (!json || json === "[DONE]") return null;
    try {
      event = JSON.parse(json);
    } catch {
      return null;
    }
  }

  if (!event || typeof event !== "object" || !event.type) return null;

  ensureState(state, event.model, now);
  const out = [];

  switch (event.type) {
    case "text-delta": {
      const text = event.text || event.delta || "";
      if (!text) break;
      const delta = state.chunkIndex === 0 ? { role: ROLE_ASSISTANT, content: text } : { content: text };
      state.chunkIndex++;
      state.openText = true;
      out.push(makeChunk(state, delta));
      break;
    }
    case "reasoning-delta": {
      const text = event.text || "";
      if (!text) break;
      // Map reasoning to OpenAI "reasoning_content" field (used by deepseek-reasoner-style clients).
      const delta = reasoningDelta(text, state.chunkIndex === 0);
      state.chunkIndex++;
      out.push(makeChunk(state, delta));
      break;
    }
    case "tool-input-start": {
      const id = event.id || event.toolCallId || fallbackToolCallId(state.toolIndex, now);
      let idx = state.toolIndexById.get(id);
      if (idx == null) {
        idx = state.toolIndex++;
        state.toolIndexById.set(id, idx);
      }
      state.openTools.add(id);
      const delta = {
        ...(state.chunkIndex === 0 ? { role: ROLE_ASSISTANT } : {}),
        tool_calls: [{
          index: idx,
          id,
          type: OPENAI_BLOCK_FUNCTION,
          function: { name: event.toolName || "", arguments: "" },
        }],
      };
      state.chunkIndex++;
      out.push(makeChunk(state, delta));
      break;
    }
    case "tool-input-delta": {
      const id = event.id || event.toolCallId;
      const idx = state.toolIndexById.get(id);
      if (idx == null) break;
      const delta = {
        tool_calls: [{
          index: idx,
          function: { arguments: event.delta || event.inputTextDelta || "" },
        }],
      };
      out.push(makeChunk(state, delta));
      break;
    }
    case "tool-call": {
      // Final consolidated tool call — only emit if we never saw tool-input-* deltas.
      const id = event.toolCallId;
      if (state.toolIndexById.has(id)) break;
      const idx = state.toolIndex++;
      state.toolIndexById.set(id, idx);
      const argsStr = typeof event.input === "string" ? event.input : JSON.stringify(event.input ?? {});
      const delta = {
        ...(state.chunkIndex === 0 ? { role: ROLE_ASSISTANT } : {}),
        tool_calls: [{
          index: idx,
          id,
          type: OPENAI_BLOCK_FUNCTION,
          function: { name: event.toolName || "", arguments: argsStr },
        }],
      };
      state.chunkIndex++;
      out.push(makeChunk(state, delta));
      break;
    }
    case "finish-step": {
      state.finishReason = mapFinishReason(event.finishReason);
      if (event.usage) state.usage = event.usage;
      break;
    }
    case "finish": {
      const finishReason = state.finishReason || mapFinishReason(event.finishReason || "stop");
      const finalChunk = makeChunk(state, {}, finishReason);
      const totalUsage = event.totalUsage || state.usage;
      const usage = toOpenAIUsage(totalUsage, "commandcode");
      if (usage) finalChunk.usage = usage;
      out.push(finalChunk);
      break;
    }
    case "error": {
      const errVal = event.error ?? event.message ?? "unknown";
      const errStr = typeof errVal === "string" ? errVal : JSON.stringify(errVal);
      // Mid-stream error: throw rather than emitting as fake content with finish_reason: "stop"
      // This ensures the downstream stream handler marks the stream as errored/aborted.
      throw new Error(`[CommandCode error: ${errStr}]`);
    }
    // Silently ignore: start, start-step, reasoning-start, reasoning-end, text-start, text-end,
    // provider-metadata, message-metadata, etc. They carry no client-visible content.
    default:
      break;
  }

  return out.length ? out : null;
}

export function commandCodeToOpenAIResponse(chunk, state, entropy) {
  const response = inner(chunk, state, entropy.now);
  return { response, state };
}
