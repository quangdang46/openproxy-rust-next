// Deterministic oracle for js/9router/open-sse/translator/request/openai-to-gemini.js
// Recorded by rust-anything; do not edit semantics — this IS the oracle.
//
// Contract: <fn>(model, body, stream, credentials, entropy) -> result for the
// THREE registered behaviors:
//   openaiToGeminiRequest          -> register(OPENAI, GEMINI)
//   openaiToGeminiCLIRequest       -> register(OPENAI, GEMINI_CLI) lambda:
//                                     wrapInCloudCodeEnvelope(model,
//                                       openaiToGeminiCLIRequest(m,b,s), credentials)
//                                     (inner call gets NO credentials ->
//                                     thoughtSig sessionId = null)
//   openaiToAntigravityRequest     -> register(OPENAI, ANTIGRAVITY)
//
// `entropy` = {
//   now:    number  — replaces Date.now() inside generateSessionId
//   uuids:  string[] — consumed in call order by nextUUID()
//                     (generateRequestId / generateUUID / generateProjectId /
//                     generateSessionId). Fallback: entropy.uuid, then real
//                     crypto.randomUUID() (unreached when uuids supplied).
//   rands:  number[] — consumed in call order by the two Math.random() picks
//                     inside generateProjectId (adjectives[nouns] indexes).
//   thoughtSigs: {id: signature} — PRE-SEEDS the real
//                     storeGeminiThoughtSignature (bare key, family=null) so
//                     getGeminiThoughtSignatureSync resolves them; mirrors the
//                     adapter's env.thoughtSigs injection on the Rust side.
//   maxOutput: unused here — openai-to-claude.js's own adapter resolves
//                     getCapabilitiesForModel(null, model).maxOutput itself.
// }
//
// Deps kept as REAL JS imports where plain-node-safe:
//   formats/gemini.js helpers (safeParseJSON inside routes to
//   rust/translator-concerns), .openai-to-claude.orig.js +
//   rust/openai-to-claude-request .node + revive.mjs + capabilities.js
//   (faithful replica of the openai-to-claude.js adapter — the real adapter
//   imports the translator registry ../index.js which pulls `@/lib`,
//   unresolvable under plain node), schema consts,
//   defaultThinkingSignature consts, sessionManager.js (Rust-backed;
//   deriveSessionId is random — gen-inputs ALWAYS pass a
//   credentials._clientSessionId that toNumericSessionId accepts so the
//   random path is never reached), capabilities.js (Rust-backed).
// services/thoughtSignatureStore.js is likewise `@/lib`-blocked, so its
// synchronous memory layer is copied verbatim below (kv persist is
// fire-and-forget and unreachable from the sync getters).
//
// generateRequestId/generateSessionId/generateProjectId live in
// formats/gemini.js and read raw entropy, so faithful local copies backed by
// `entropy` are used instead of the imports (documented deviation — the port
// implements the same copies).

import { createRequire } from "node:module";
import {
  openaiToClaudeRequestForAntigravity as origOpenaiToClaudeRequestForAntigravity,
} from "../../js/9router/open-sse/translator/request/.openai-to-claude.orig.js";
import { revive } from "../openai-to-claude-request/revive.mjs";
import {
  DEFAULT_SAFETY_SETTINGS,
  convertOpenAIContentToParts,
  extractTextContent,
  tryParseJSON,
  cleanJSONSchemaForAntigravity,
  normalizeGeminiContents,
} from "../../js/9router/open-sse/translator/formats/gemini.js";
import { deriveSessionId, toNumericSessionId } from "../../js/9router/open-sse/utils/sessionManager.js";
import { ROLE, GEMINI_ROLE, OPENAI_BLOCK, CLAUDE_BLOCK } from "../../js/9router/open-sse/translator/schema/index.js";
import { getCapabilitiesForModel, isGemini4Model } from "../../js/9router/open-sse/providers/capabilities.js";
import {
  DEFAULT_THINKING_AG_SIGNATURE,
  DEFAULT_THINKING_GEMINI_CLI_SIGNATURE,
} from "../../js/9router/open-sse/config/defaultThinkingSignature.js";

const require = createRequire(import.meta.url);
const rustClaude = require("../openai-to-claude-request/index.cjs");

// Faithful reproduction of request/openai-to-claude.js's
// openaiToClaudeRequestForAntigravity adapter (the real file also imports the
// translator registry ../index.js, which pulls `@/lib` — unresolvable under
// plain node, so record/diff cannot load it). wireSafe gate + rustEnv are
// copied verbatim; behavior is identical.
const wireSafe = (v, seen = new Set()) => {
  switch (typeof v) {
    case "undefined":
    case "boolean":
    case "number":
    case "string":
      return true;
    case "object": {
      if (v === null) return true;
      if (v instanceof Date) return true;
      if (ArrayBuffer.isView(v)) return true;
      if (seen.has(v)) return false;
      seen.add(v);
      let ok;
      if (v instanceof Map) {
        ok = [...v].every(([k, x]) => wireSafe(k, seen) && wireSafe(x, seen));
      } else if (v instanceof Set) {
        ok = [...v].every((x) => wireSafe(x, seen));
      } else if (Array.isArray(v)) {
        ok = v.every((x) => wireSafe(x, seen));
      } else {
        const p = Object.getPrototypeOf(v);
        ok =
          (p === Object.prototype || p === null) &&
          Object.keys(v).every((k) => wireSafe(v[k], seen));
      }
      seen.delete(v);
      return ok;
    }
    default:
      return false; // function, symbol, bigint
  }
};
function rustEnv(model) {
  return { maxOutput: getCapabilitiesForModel(null, model).maxOutput };
}
function openaiToClaudeRequestForAntigravity(model, body, stream) {
  if (!wireSafe(model) || !wireSafe(body) || !wireSafe(stream)) {
    return origOpenaiToClaudeRequestForAntigravity(model, body, stream);
  }
  return revive(
    rustClaude.openaiToClaudeRequestForAntigravity(model, body, stream, rustEnv(model))
  );
}

// Faithful copy of services/thoughtSignatureStore.js's SYNCHRONOUS memory
// layer (the real module imports makeKv -> db driver -> `@/lib` paths, which
// plain node cannot resolve). The async kv persist is fire-and-forget and
// unreachable from the two sync functions ported here, so omitting it changes
// no observable behavior. memorySignatures + prune + family logic verbatim.
const SIG_MAX_SIGNATURES = 2000;
const SIG_MEMORY_TTL_MS = 1000 * 60 * 60; // 1 hour
const memorySignatures = new Map();

function signatureFamily(model) {
  const m = typeof model === "string" ? model.toLowerCase() : "";
  if (!m) return null;
  if (m.includes("claude")) return "claude";
  if (m.includes("gemini")) return "gemini";
  return m;
}

function sigIsCompatible(entry, family) {
  return !entry.family || !family || entry.family === family;
}

function sigPruneMemoryExpired() {
  const now = Date.now();
  for (const [key, value] of memorySignatures.entries()) {
    if (value.expiresAt <= now) {
      memorySignatures.delete(key);
    }
  }

  while (memorySignatures.size > SIG_MAX_SIGNATURES) {
    const oldestKey = memorySignatures.keys().next().value;
    if (!oldestKey) break;
    memorySignatures.delete(oldestKey);
  }
}

function storeGeminiThoughtSignature(toolCallId, signature, sessionId = null, model = null) {
  if (typeof toolCallId !== "string" || !toolCallId) return;
  if (typeof signature !== "string" || !signature) return;

  const now = Date.now();
  const family = signatureFamily(model);
  sigPruneMemoryExpired();

  const keys = [];
  if (sessionId && typeof sessionId === "string") {
    keys.push(`${sessionId}:${toolCallId}`);
  }
  keys.push(toolCallId);

  for (const k of keys) {
    memorySignatures.set(k, {
      signature,
      family,
      expiresAt: now + SIG_MEMORY_TTL_MS,
    });
  }
}

function getGeminiThoughtSignatureSync(toolCallId, sessionId = null, model = null) {
  if (typeof toolCallId !== "string" || !toolCallId) return null;
  const family = signatureFamily(model);
  sigPruneMemoryExpired();

  if (sessionId && typeof sessionId === "string") {
    const sessionKey = `${sessionId}:${toolCallId}`;
    const sessionEntry = memorySignatures.get(sessionKey);
    if (sessionEntry && sessionEntry.expiresAt > Date.now() && sigIsCompatible(sessionEntry, family)) {
      return sessionEntry.signature;
    }
  }

  const entry = memorySignatures.get(toolCallId);
  if (entry && entry.expiresAt > Date.now() && sigIsCompatible(entry, family)) {
    return entry.signature;
  }
  return null;
}

// ── entropy plumbing ─────────────────────────────────────────────────────────
let ENT = null;
let uuidIdx = 0;
let randIdx = 0;

function nextUUID() {
  const u = ENT?.uuids;
  if (Array.isArray(u) && uuidIdx < u.length) return u[uuidIdx++];
  if (typeof ENT?.uuid === "string") return ENT.uuid;
  return crypto.randomUUID();
}
function nextRand() {
  const r = ENT?.rands;
  if (Array.isArray(r) && randIdx < r.length) return r[randIdx++];
  return 0;
}
// Faithful stand-in for the source's `crypto.randomUUID()` helper
// (openai-to-gemini.js `generateUUID`) — entropy-backed like every other
// uuid consumer. (Was missing: staged wrapInCloudCodeEnvelope* called
// `generateUUID()` and recorded "generateUUID is not defined".)
function generateUUID() {
  return nextUUID();
}
function nowMs() {
  return ENT && typeof ENT.now === "number" ? ENT.now : 0;
}

// faithful copies of formats/gemini.js entropy-backed generators
function generateRequestId() {
  return `agent-${nextUUID()}`;
}
function generateSessionId() {
  return nextUUID() + nowMs().toString();
}
function generateProjectId() {
  const adjectives = ["useful", "bright", "swift", "calm", "bold"];
  const nouns = ["fuze", "wave", "spark", "flow", "core"];
  const adj = adjectives[Math.floor(nextRand() * adjectives.length)];
  const noun = nouns[Math.floor(nextRand() * nouns.length)];
  return `${adj}-${noun}-${nextUUID().slice(0, 5)}`;
}

// ── staged source (verbatim from openai-to-gemini.js, register lines removed) ──

// Sanitize function names for Gemini API.
// Gemini requires: starts with [a-zA-Z_], followed by [a-zA-Z0-9_.:\-], max 64 chars.
// Replace any invalid character with '_' and truncate to 64.
function sanitizeGeminiFunctionName(name) {
  if (!name) return "_unknown";
  // Replace any char not in [a-zA-Z0-9_.:\-] with '_'
  let sanitized = name.replace(/[^a-zA-Z0-9_.:\-]/g, "_");
  // First char must be letter or underscore
  if (!/^[a-zA-Z_]/.test(sanitized)) {
    sanitized = "_" + sanitized;
  }
  // Truncate to 64 chars
  return sanitized.substring(0, 64);
}

/**
 * Rewrites duplicate tool_call_ids so every emitted functionCall id is unique.
 *
 * Gemini validates functionCall id uniqueness across the WHOLE history and
 * answers 400 INVALID_ARGUMENT otherwise, but an OpenAI tool_call_id is only
 * unique within its own assistant turn — a long agent session can replay the
 * same id in a later turn (#4532).
 *
 * Uniqueness is per OCCURRENCE, not per id: two different calls that share an id
 * must end up with different emitted ids, so the mapping is consumed in
 * document order rather than memoized by id. Each call site calls next() once
 * per emitted functionCall, and keeps the returned value so the matching
 * functionResponse reuses it.
 *
 * Ids that were already unique are passed through untouched, so a valid
 * conversation is byte-identical to before.
 */
function createToolCallIdUniquifier() {
  const used = new Set();
  return {
    next(id) {
      if (!id) return id;
      if (!used.has(id)) {
        used.add(id);
        return id;
      }
      let n = 2;
      let candidate = `${id}-${n}`;
      // An id may already end in "-2"; keep counting rather than collide again.
      while (used.has(candidate)) candidate = `${id}-${n++}`;
      used.add(candidate);
      return candidate;
    },
  };
}

// Core: Convert OpenAI request to Gemini format (base for all variants)
function openaiToGeminiBase(model, body, stream, signature = DEFAULT_THINKING_AG_SIGNATURE, sessionId = null) {
  const result = {
    model: model,
    contents: [],
    generationConfig: {},
    safetySettings: DEFAULT_SAFETY_SETTINGS
  };

  // Generation config — Gemini 4 removed the sampling params, forwarding them fails the request
  const allowSampling = !isGemini4Model(model);
  if (allowSampling && body.temperature !== undefined) {
    result.generationConfig.temperature = body.temperature;
  }
  if (allowSampling && body.top_p !== undefined) {
    result.generationConfig.topP = body.top_p;
  }
  if (allowSampling && body.top_k !== undefined) {
    result.generationConfig.topK = body.top_k;
  }
  if (body.max_tokens !== undefined) {
    result.generationConfig.maxOutputTokens = body.max_tokens;
  }

  // Build tool_call_id -> name map
  const tcID2Name = {};
  if (body.messages && Array.isArray(body.messages)) {
    for (const msg of body.messages) {
      if (msg.role === ROLE.ASSISTANT && msg.tool_calls) {
        for (const tc of msg.tool_calls) {
          if (tc.type === OPENAI_BLOCK.FUNCTION && tc.id && tc.function?.name) {
            tcID2Name[tc.id] = tc.function.name;
          }
        }
      }
    }
  }

  // Build tool responses cache.
  //
  // Queued per id rather than a single value: an OpenAI tool_call_id is only
  // unique within its own assistant turn, so a long agent session can reuse one
  // id for two different tool results. A plain id->content map keeps only the
  // LAST one, and the earlier turn would then be answered with the later
  // turn's output. Each functionCall consumes the oldest unconsumed result for
  // its id instead. #4273
  const toolResponses = {};
  if (body.messages && Array.isArray(body.messages)) {
    for (const msg of body.messages) {
      if (msg.role === ROLE.TOOL && msg.tool_call_id) {
        (toolResponses[msg.tool_call_id] ||= []).push(msg.content);
      }
    }
  }
  const toolResponseCursor = {};

  // Gemini validates that functionCall ids are unique across the WHOLE history,
  // and rejects the entire request with 400 INVALID_ARGUMENT when one repeats.
  // tool_call_id is only unique within a single assistant turn, so a long agent
  // session can legitimately emit call_51859 at turn 14 and again at turn 22.
  //
  // Each functionCall takes the next free id here and passes it down to its
  // matching functionResponse, so the pair always agrees. #4532
  const toolCallIdUniquifier = createToolCallIdUniquifier();

  // Convert messages
  if (body.messages && Array.isArray(body.messages)) {
    for (let i = 0; i < body.messages.length; i++) {
      const msg = body.messages[i];
      const role = msg.role;
      const content = msg.content;

      if (role === ROLE.SYSTEM && body.messages.length > 1) {
        result.systemInstruction = {
          role: GEMINI_ROLE.USER,
          parts: [{ text: typeof content === "string" ? content : extractTextContent(content) }]
        };
      } else if (role === ROLE.USER || (role === ROLE.SYSTEM && body.messages.length === 1)) {
        const parts = convertOpenAIContentToParts(content);
        if (parts.length > 0) {
          result.contents.push({ role: GEMINI_ROLE.USER, parts });
        }
      } else if (role === ROLE.ASSISTANT) {
        const parts = [];

        // Thinking/reasoning → thought part with signature
        if (msg.reasoning_content) {
          parts.push({
            thought: true,
            text: msg.reasoning_content
          });
          parts.push({
            thoughtSignature: signature,
            text: ""
          });
        }

        if (content) {
          const text = typeof content === "string" ? content : extractTextContent(content);
          if (text) {
            parts.push({ text });
          }
        }

        if (msg.tool_calls && Array.isArray(msg.tool_calls)) {
          const toolCallIds = [];
          let firstFunctionCallSeen = false;
          for (const tc of msg.tool_calls) {
            if (tc.type !== OPENAI_BLOCK.FUNCTION) continue;

            const args = tryParseJSON(tc.function?.arguments || "{}");
            const cachedSig = tc.id ? getGeminiThoughtSignatureSync(tc.id, sessionId, model) : null;
            // First call gets cached signature or fallback; sibling calls remain unsigned if no cached sig
            const callSig = cachedSig || (!firstFunctionCallSeen ? signature : undefined);
            firstFunctionCallSeen = true;

            // Emitted id is uniquified; the thought-signature lookup above stays
            // on the ORIGINAL id so a cached signature is still found. #4532
            const emitId = toolCallIdUniquifier.next(tc.id);

            const part = {
              functionCall: {
                id: emitId,
                name: sanitizeGeminiFunctionName(tc.function.name),
                args: args
              }
            };
            if (callSig) {
              part.thoughtSignature = callSig;
            }
            parts.push(part);
            // The NAME travels with the pair for the same reason the id does:
            // tcID2Name is a conversation-wide id->name map, so a later call
            // reusing the id would otherwise rename this turn's response.
            // #4273
            toolCallIds.push({ origId: tc.id, emitId, name: tc.function?.name });
          }

          if (parts.length > 0) {
            result.contents.push({ role: GEMINI_ROLE.MODEL, parts });
          }

          // Check if there are actual tool responses in the next messages
          const isIntermediate = i < body.messages.length - 1;
          const hasActualResponses = toolCallIds.some(
            ({ origId }) => (toolResponseCursor[origId] || 0) < (toolResponses[origId]?.length ?? 0)
          );

          if (hasActualResponses || isIntermediate) {
            const toolParts = [];
            for (const { origId, emitId, name: callName } of toolCallIds) {
              // Content resolves on the ORIGINAL id, consuming the oldest
              // unconsumed result; only the emitted id is uniquified. #4273 #4532
              const queue = toolResponses[origId];
              const cursor = toolResponseCursor[origId] || 0;
              let resp;
              if (queue && cursor < queue.length) {
                resp = queue[cursor];
                toolResponseCursor[origId] = cursor + 1;
              } else {
                resp = "";
              }

              // Name comes from THIS call, not from the conversation-wide id->name map,
              // which a later duplicate of the same id would have overwritten.
              let name = callName || tcID2Name[origId];
              if (!name) {
                const idParts = String(origId).split("-");
                if (idParts.length > 2) {
                  name = idParts.slice(0, -2).join("-");
                } else {
                  name = origId;
                }
              }

              let parsedResp = tryParseJSON(resp);
              if (parsedResp === null) {
                parsedResp = { result: resp };
              } else if (typeof parsedResp !== "object") {
                parsedResp = { result: parsedResp };
              }

              toolParts.push({
                functionResponse: {
                  // Matches the functionCall id emitted above, so a response
                  // never points at an id the call does not carry. #4532
                  id: emitId,
                  name: sanitizeGeminiFunctionName(name),
                  response: { result: parsedResp }
                }
              });
            }
            if (toolParts.length > 0) {
              result.contents.push({ role: GEMINI_ROLE.USER, parts: toolParts });
            }
          }
        } else if (parts.length > 0) {
          result.contents.push({ role: GEMINI_ROLE.MODEL, parts });
        }
      }
    }
  }

  // Convert tools
  if (body.tools && Array.isArray(body.tools) && body.tools.length > 0) {
    const functionDeclarations = [];
    for (const t of body.tools) {
      // Check if already in Anthropic/Claude format (no type field, direct name/description/input_schema)
      if (t.name && t.input_schema) {
        const cleanedSchema = cleanJSONSchemaForAntigravity(structuredClone(t.input_schema || { type: "object", properties: {} }));
        functionDeclarations.push({
          name: sanitizeGeminiFunctionName(t.name),
          description: t.description || "",
          parameters: cleanedSchema
        });
      }
      // OpenAI format
      else if (t.type === OPENAI_BLOCK.FUNCTION && t.function) {
        const fn = t.function;
        const cleanedSchema = cleanJSONSchemaForAntigravity(structuredClone(fn.parameters || { type: "object", properties: {} }));
        functionDeclarations.push({
          name: sanitizeGeminiFunctionName(fn.name),
          description: fn.description || "",
          parameters: cleanedSchema
        });
      }
    }

    if (functionDeclarations.length > 0) {
      result.tools = [{ functionDeclarations }];
    }
  }

  result.contents = normalizeGeminiContents(result.contents, model);
  return result;
}

// OpenAI -> Gemini (standard API)
function impl_openaiToGeminiRequest(model, body, stream, credentials) {
  return openaiToGeminiBase(model, body, stream, DEFAULT_THINKING_AG_SIGNATURE, credentials?._clientSessionId);
}

// OpenAI -> Gemini CLI (Cloud Code Assist) — inner request (no envelope)
function impl_openaiToGeminiCLIRequest(model, body, stream) {
  const gemini = openaiToGeminiBase(model, body, stream, DEFAULT_THINKING_GEMINI_CLI_SIGNATURE, null);
  // Thinking is normalized centrally by applyThinking (thinkingUnified.js) after translation.

  // Clean schema for tools
  if (gemini.tools?.[0]?.functionDeclarations) {
    for (const fn of gemini.tools[0].functionDeclarations) {
      if (fn.parameters) {
        const cleanedSchema = cleanJSONSchemaForAntigravity(fn.parameters);
        fn.parameters = cleanedSchema;
        // if (isClaude) {
        //   fn.parameters = cleanedSchema;
        // } else {
        //   fn.parametersJsonSchema = cleanedSchema;
        //   delete fn.parameters;
        // }
      }
    }
  }

  return gemini;
}

// Wrap Gemini CLI format in Cloud Code wrapper
function wrapInCloudCodeEnvelope(model, geminiCLI, credentials = null, isAntigravity = false) {
  const projectId = credentials?.projectId || generateProjectId();

  const envelope = {
    project: projectId,
    model: model,
    userAgent: isAntigravity ? "antigravity" : "gemini-cli",
    requestId: isAntigravity ? `agent-${generateUUID()}` : generateRequestId(),
    request: {
      sessionId: toNumericSessionId(credentials?._clientSessionId) || (isAntigravity ? deriveSessionId(credentials?.email || credentials?.connectionId) : generateSessionId()),
      contents: geminiCLI.contents,
      systemInstruction: geminiCLI.systemInstruction,
      generationConfig: geminiCLI.generationConfig,
      tools: geminiCLI.tools,
    }
  };

  // Antigravity specific fields.
  // NOTE: the official Antigravity client omits `requestType` entirely on the
  // agent (chat) path. Sending `requestType: "agent"` triggers a detail-free
  // 429 RESOURCE_EXHAUSTED even with quota available.
  if (!isAntigravity) {
    // Keep safetySettings for Gemini CLI
    envelope.request.safetySettings = geminiCLI.safetySettings;
  }

  if (geminiCLI.tools?.length > 0) {
    envelope.request.toolConfig = {
      functionCallingConfig: { mode: "VALIDATED" }
    };
  }

  return envelope;
}

// Wrap Claude format in Cloud Code envelope for Antigravity
function wrapInCloudCodeEnvelopeForClaude(model, claudeRequest, credentials = null, signature = DEFAULT_THINKING_AG_SIGNATURE) {
  const projectId = credentials?.projectId || generateProjectId();

  const envelope = {
    project: projectId,
    model: model,
    userAgent: "antigravity",
    requestId: `agent-${generateUUID()}`,
    // NOTE: official Antigravity client omits `requestType` on the agent (chat)
    // path — see the note in wrapInCloudCodeEnvelope() above.
    request: {
      sessionId: toNumericSessionId(credentials?._clientSessionId) || deriveSessionId(credentials?.email || credentials?.connectionId),
      contents: [],
      generationConfig: {
        temperature: claudeRequest.temperature || 1,
        maxOutputTokens: claudeRequest.max_tokens || 4096
      }
    }
  };

  // Build tool_use id -> name map so functionResponse can use the correct name
  const toolUseIdToName = {};
  if (claudeRequest.messages && Array.isArray(claudeRequest.messages)) {
    for (const msg of claudeRequest.messages) {
      if (Array.isArray(msg.content)) {
        for (const block of msg.content) {
          if (block.type === CLAUDE_BLOCK.TOOL_USE && block.id && block.name) {
            toolUseIdToName[block.id] = block.name;
          }
        }
      }
    }
  }

  // Convert Claude messages to Gemini contents
  if (claudeRequest.messages && Array.isArray(claudeRequest.messages)) {
    for (const msg of claudeRequest.messages) {
      const parts = [];

      if (Array.isArray(msg.content)) {
        let firstToolUseSeen = false;
        for (const block of msg.content) {
          if (block.type === CLAUDE_BLOCK.TEXT) {
            parts.push({ text: block.text });
          } else if (block.type === CLAUDE_BLOCK.TOOL_USE) {
            const cachedSig = block.id ? getGeminiThoughtSignatureSync(block.id, credentials?._clientSessionId, model) : null;
            const callSig = cachedSig || (!firstToolUseSeen ? signature : undefined);
            firstToolUseSeen = true;

            const part = {
              functionCall: {
                id: block.id,
                name: sanitizeGeminiFunctionName(block.name),
                args: block.input || {}
              }
            };
            if (callSig) {
              part.thoughtSignature = callSig;
            }
            parts.push(part);
          } else if (block.type === CLAUDE_BLOCK.TOOL_RESULT) {
            let content = block.content;
            if (Array.isArray(content)) {
              content = content.map(c => c.type === CLAUDE_BLOCK.TEXT ? c.text : JSON.stringify(c)).join("\n");
            }
            // Resolve the original tool name from the id — Gemini requires it to match the functionCall name
            const resolvedName = toolUseIdToName[block.tool_use_id]
              ? sanitizeGeminiFunctionName(toolUseIdToName[block.tool_use_id])
              : "tool";
            parts.push({
              functionResponse: {
                id: block.tool_use_id,
                name: resolvedName,
                response: { result: tryParseJSON(content) || content }
              }
            });
          }
        }
      } else if (typeof msg.content === "string") {
        parts.push({ text: msg.content });
      }

      if (parts.length > 0) {
        envelope.request.contents.push({
          role: msg.role === ROLE.ASSISTANT ? GEMINI_ROLE.MODEL : GEMINI_ROLE.USER,
          parts
        });
      }
    }
  }

  // Convert Claude tools to Gemini functionDeclarations
  if (claudeRequest.tools && Array.isArray(claudeRequest.tools)) {
    const functionDeclarations = [];
    for (const tool of claudeRequest.tools) {
      if (tool.name && tool.input_schema) {
        const cleanedSchema = cleanJSONSchemaForAntigravity(tool.input_schema);
        functionDeclarations.push({
          name: sanitizeGeminiFunctionName(tool.name),
          description: tool.description || "",
          parameters: cleanedSchema
        });
      }
    }
    if (functionDeclarations.length > 0) {
      envelope.request.tools = [{ functionDeclarations }];
      envelope.request.toolConfig = {
        functionCallingConfig: { mode: "VALIDATED" }
      };
    }
  }

  const systemParts = [];
  // Merge user system prompt from claudeRequest
  if (claudeRequest.system) {
    if (Array.isArray(claudeRequest.system)) {
      for (const block of claudeRequest.system) {
        if (block.text) systemParts.push({ text: block.text });
      }
    } else if (typeof claudeRequest.system === "string") {
      systemParts.push({ text: claudeRequest.system });
    }
  }

  if (systemParts.length > 0) {
    envelope.request.systemInstruction = { role: GEMINI_ROLE.USER, parts: systemParts };
  }

  envelope.request.contents = normalizeGeminiContents(envelope.request.contents, model);
  return envelope;
}

// Detect if model should use Claude backend in Antigravity
// Claude models have specific ID patterns — more reliable than caps at routing level
function isClaudeModel(model) {
  return model.toLowerCase().includes("claude");
}

// ── staged exports ───────────────────────────────────────────────────────────

export function openaiToGeminiRequest(model, body, stream, credentials, entropy) {
  ENT = entropy || null;
  uuidIdx = 0;
  randIdx = 0;
  // thoughtSigs pre-seed: bare-key entries (family=null -> compatible with
  // every model) so the REAL getGeminiThoughtSignatureSync resolves them.
  if (entropy && entropy.thoughtSigs && typeof entropy.thoughtSigs === "object") {
    for (const [id, sig] of Object.entries(entropy.thoughtSigs)) {
      storeGeminiThoughtSignature(id, sig);
    }
  }
  return impl_openaiToGeminiRequest(model, body, stream, credentials);
}

export function openaiToGeminiCLIRequest(model, body, stream, credentials, entropy) {
  ENT = entropy || null;
  uuidIdx = 0;
  randIdx = 0;
  if (entropy && entropy.thoughtSigs && typeof entropy.thoughtSigs === "object") {
    for (const [id, sig] of Object.entries(entropy.thoughtSigs)) {
      storeGeminiThoughtSignature(id, sig);
    }
  }
  // The registered lambda: wrapInCloudCodeEnvelope(model,
  // openaiToGeminiCLIRequest(m,b,s), credentials) — inner call has NO
  // credentials, so its thoughtSig sessionId is null.
  return wrapInCloudCodeEnvelope(model, impl_openaiToGeminiCLIRequest(model, body, stream), credentials);
}

export function openaiToAntigravityRequest(model, body, stream, credentials, entropy) {
  ENT = entropy || null;
  uuidIdx = 0;
  randIdx = 0;
  if (entropy && entropy.thoughtSigs && typeof entropy.thoughtSigs === "object") {
    for (const [id, sig] of Object.entries(entropy.thoughtSigs)) {
      storeGeminiThoughtSignature(id, sig);
    }
  }
  if (isClaudeModel(model)) {
    const claudeRequest = openaiToClaudeRequestForAntigravity(model, body, stream);
    return wrapInCloudCodeEnvelopeForClaude(model, claudeRequest, credentials);
  }

  const geminiCLI = impl_openaiToGeminiCLIRequest(model, body, stream);
  return wrapInCloudCodeEnvelope(model, geminiCLI, credentials, true);
}
