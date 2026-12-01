// Deterministic oracle for gemini-to-openai.js — register() pulls the whole
// translator registry, so record/diff run against this staged copy.
// Contract:
//   geminiToOpenAIResponse(chunk, state, entropy) -> { response, state, effects }
// `entropy.now` replaces every Date.now() (chunkMeta created, msg_ id,
// functionCall id). `effects` collects storeGeminiThoughtSignature calls:
// [{ callId, signature, sessionId, model }] in emission order (the JS
// original calls the store fire-and-forget inside emitFunctionCall).

const ROLE_ASSISTANT = "assistant";
const OPENAI_BLOCK_FUNCTION = "function";
const OPENAI_BLOCK_IMAGE_URL = "image_url";
const OPENAI_FINISH_TOOL_CALLS = "tool_calls";
const OPENAI_FINISH_STOP = "stop";
const DEFAULT_IMAGE_MIME = "image/png";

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
  if (kind === "gemini") {
    const cached = n(raw.cachedContentTokenCount);
    const prompt = n(raw.promptTokenCount);
    const thoughts = n(raw.thoughtsTokenCount);
    const total = n(raw.totalTokenCount);
    let candidates = n(raw.candidatesTokenCount);
    if (candidates === 0 && total > 0) {
      candidates = total - prompt - thoughts;
      if (candidates < 0) candidates = 0;
    }
    return buildUsage({
      promptTokens: prompt,
      completionTokens: candidates + thoughts,
      totalTokens: total,
      cachedTokens: cached,
      reasoningTokens: thoughts,
    });
  }
  return null;
}

function toOpenAIFinishGemini(reason) {
  const up = String(reason).toUpperCase();
  switch (up) {
    case "STOP": return "stop";
    case "MAX_TOKENS": return "length";
    case "SAFETY": case "RECITATION": case "BLOCKLIST": case "PROHIBITED_CONTENT": return "content_filter";
    default: return "stop";
  }
}

function reasoningDelta(text) {
  return { reasoning_content: text };
}

function encodeDataUri(mime, b64) {
  return `data:${mime};base64,${b64}`;
}

function chunkMeta(state, now) {
  return { id: `chatcmpl-${state.messageId}`, created: Math.floor(now / 1000), model: state.model };
}

function emitFunctionCall(functionCall, state, signature, now, effects) {
  const rawName = functionCall.name;
  const fcName = state.toolNameMap?.get(rawName) || rawName;
  const fcArgs = functionCall.args || {};
  const toolCallIndex = state.functionIndex++;
  const callId = functionCall.id || `${fcName}-${now}-${toolCallIndex}`;
  if (signature) {
    effects.push({ callId, signature, sessionId: state.sessionId ?? null, model: state.model ?? null });
  }
  const toolCall = {
    id: callId,
    index: toolCallIndex,
    type: OPENAI_BLOCK_FUNCTION,
    function: { name: fcName, arguments: JSON.stringify(fcArgs) },
  };
  state.geminiToolCallCount = (state.geminiToolCallCount || 0) + 1;
  return buildChunk(chunkMeta(state, now), { tool_calls: [toolCall] }, null);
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

function inner(chunk, state, now, effects) {
  if (!chunk) return null;
  const response = chunk.response || chunk;
  if (!response || !response.candidates?.[0]) return null;

  const results = [];
  const candidate = response.candidates[0];
  const content = candidate.content;

  if (!state.messageId) {
    state.messageId = response.responseId || `msg_${now}`;
    state.model = response.modelVersion || state.model || "gemini";
    state.functionIndex = 0;
    state.geminiToolCallCount = 0;
    results.push(buildChunk(chunkMeta(state, now), { role: ROLE_ASSISTANT }, null));
  }

  if (content?.parts) {
    for (const part of content.parts) {
      const hasThoughtSig = part.thoughtSignature || part.thought_signature;
      if (hasThoughtSig && typeof hasThoughtSig === "string") {
        state.pendingThoughtSignature = hasThoughtSig;
      }
      const isThought = part.thought === true;

      if (hasThoughtSig) {
        const hasTextContent = part.text !== undefined && part.text !== "";
        const hasFunctionCall = !!part.functionCall;
        if (!hasTextContent && !hasFunctionCall) continue;
        if (hasTextContent) {
          results.push(buildChunk(
            chunkMeta(state, now),
            isThought ? reasoningDelta(part.text) : { content: part.text },
            null
          ));
        }
        if (hasFunctionCall) {
          results.push(emitFunctionCall(part.functionCall, state, hasThoughtSig, now, effects));
          state.pendingThoughtSignature = null;
        }
        continue;
      }

      if (part.text !== undefined && part.text !== "") {
        results.push(buildChunk(
          chunkMeta(state, now),
          isThought ? reasoningDelta(part.text) : { content: part.text },
          null
        ));
      }

      if (part.functionCall) {
        const sig = state.pendingThoughtSignature || null;
        results.push(emitFunctionCall(part.functionCall, state, sig, now, effects));
        state.pendingThoughtSignature = null;
      }

      const inlineData = part.inlineData || part.inline_data;
      if (inlineData?.data) {
        const mimeType = inlineData.mimeType || inlineData.mime_type || DEFAULT_IMAGE_MIME;
        results.push(buildChunk(
          chunkMeta(state, now),
          {
            images: [{
              type: OPENAI_BLOCK_IMAGE_URL,
              image_url: { url: encodeDataUri(mimeType, inlineData.data) }
            }]
          },
          null
        ));
      }
    }
  }

  const usageMeta = response.usageMetadata || chunk.usageMetadata;
  const geminiUsage = toOpenAIUsage(usageMeta, "gemini");
  if (geminiUsage) state.usage = geminiUsage;

  if (candidate.finishReason) {
    let finishReason = toOpenAIFinishGemini(candidate.finishReason);
    if (finishReason === OPENAI_FINISH_STOP && state.geminiToolCallCount > 0) {
      finishReason = OPENAI_FINISH_TOOL_CALLS;
    }
    const finalChunk = buildChunk(chunkMeta(state, now), {}, finishReason);
    if (state.usage) finalChunk.usage = state.usage;
    results.push(finalChunk);
    state.finishReason = finishReason;
  }

  return results.length > 0 ? results : null;
}

export function geminiToOpenAIResponse(chunk, state, entropy) {
  const effects = [];
  const response = inner(chunk, state, entropy.now, effects);
  return { response, state, effects };
}
