// Deterministic oracle for js/9router/open-sse/translator/request/openai-to-vertex.js
// Recorded by rust-anything; do not edit semantics — this IS the oracle.
//
// Contract: openaiToVertexRequest(model, body, stream, credentials, entropy)
// The original source has no entropy param — openaiToGeminiRequest inside it
// uses real Date.now()/crypto.randomUUID()/Math.random(). This staged oracle
// delegates to the staged gemini oracle (rust/openai-to-gemini-request/
// oracle.mjs) which accepts an injected `entropy` = {now, uuids[], rands[],
// thoughtSigs?} and reproduces those draws deterministically, then applies
// postProcessForVertex verbatim from the source.

import { openaiToGeminiRequest } from "../openai-to-gemini-request/oracle.mjs";
import { DEFAULT_THINKING_VERTEX_SIGNATURE } from "../../js/9router/open-sse/config/defaultThinkingSignature.js";

function postProcessForVertex(body) {
  if (!body?.contents) return body;

  for (const turn of body.contents) {
    if (!Array.isArray(turn.parts)) continue;

    for (const part of turn.parts) {
      // Replace any synthetic signature with Vertex-native one
      if (part.thoughtSignature !== undefined) {
        part.thoughtSignature = DEFAULT_THINKING_VERTEX_SIGNATURE;
      }
      // Strip id from functionCall
      if (part.functionCall && "id" in part.functionCall) {
        delete part.functionCall.id;
      }
      // Strip id from functionResponse
      if (part.functionResponse && "id" in part.functionResponse) {
        delete part.functionResponse.id;
      }
    }
  }

  return body;
}

export function openaiToVertexRequest(model, body, stream, credentials, entropy) {
  const gemini = openaiToGeminiRequest(model, body, stream, credentials, entropy);
  return postProcessForVertex(gemini);
}
