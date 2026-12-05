// Deterministic oracle for open-sse/executors/grok-web.js — staged copy of the
// pure module-scope helpers (the file exports only `GrokWebExecutor`; class
// and stream paths stay js_only). No external deps: all three helpers are
// self-contained.
//
// js_only (not in this oracle): randomString / generateStatsigId / randomHex
// (Math.random + crypto.getRandomValues — nondeterministic), MODEL_MAP
// (static lookup consumed only inside the class), readGrokNdjsonEvents /
// extractContent / buildStreamingResponse / buildNonStreamingResponse
// (stream IO), GrokWebExecutor class.

const GROK_VIDEO_RESOLUTION = "480p";

/** Grok Imagine video payload — captured from grok.com/imagine submit. */
function buildGrokVideoPayload({ prompt, size, duration }) {
  const aspectRatio = /^\d{1,2}:\d{1,2}$/.test(String(size || "")) ? String(size) : "16:9";
  return {
    modelName: "imagine-video-gen",
    message: `${prompt} --mode=custom`,
    enableImageStreaming: true,
    enableSideBySide: true,
    sendFinalMetadata: true,
    responseMetadata: { experiments: [], modelConfigOverride: { modelMap: {} } },
    mediaGenInput: {
      textToVideo: {
        prompt,
        aspectRatio,
        duration: Number.isFinite(Number(duration)) && Number(duration) > 0 ? Number(duration) : 6,
        resolutionName: GROK_VIDEO_RESOLUTION,
      },
    },
    kind: "CONVERSATION_KIND_IMAGINE",
  };
}

/**
 * Deep-scan the NDJSON reply for the finished video asset. The exact chunk
 * shape has not been pinned (varies by client build), so collect any mp4 URL
 * or relative path from nested JSON — including cardAttachment.jsonData-style
 * stringified payloads.
 */
function findGrokVideoUrl(text) {
  const found = [];
  const visit = (value) => {
    if (found.length > 8) return;
    if (typeof value === "string") {
      if (/\.mp4(\?|#|$)/i.test(value)) { found.push(value); return; }
      const trimmed = value.trim();
      if (trimmed.startsWith("{") || trimmed.startsWith("[")) {
        try { visit(JSON.parse(trimmed)); } catch { /* not JSON */ }
      }
      return;
    }
    if (Array.isArray(value)) { value.forEach(visit); return; }
    if (value && typeof value === "object") { Object.values(value).forEach(visit); }
  };
  for (const line of String(text).split("\n")) {
    const trimmed = line.trim();
    if (!trimmed.startsWith("{")) continue;
    try { visit(JSON.parse(trimmed)); } catch { /* skip partial lines */ }
  }
  return found[found.length - 1] || null;
}

function parseOpenAIMessages(messages) {
  const extracted = [];
  for (const msg of messages) {
    let role = String(msg.role || "user");
    if (role === "developer") role = "system";
    let content = "";
    if (typeof msg.content === "string") {
      content = msg.content;
    } else if (Array.isArray(msg.content)) {
      content = msg.content.filter((c) => c.type === "text").map((c) => String(c.text || "")).join(" ");
    }
    if (!content.trim()) continue;
    extracted.push({ role, text: content });
  }

  let lastUserIdx = -1;
  for (let i = extracted.length - 1; i >= 0; i--) {
    if (extracted[i].role === "user") { lastUserIdx = i; break; }
  }

  const parts = [];
  for (let i = 0; i < extracted.length; i++) {
    const { role, text } = extracted[i];
    parts.push(i === lastUserIdx ? text : `${role}: ${text}`);
  }
  return parts.join("\n\n");
}

export { buildGrokVideoPayload, findGrokVideoUrl, parseOpenAIMessages };
