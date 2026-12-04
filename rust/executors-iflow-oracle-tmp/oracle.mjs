// Deterministic oracle for open-sse/executors/iflow.js.
//
// The file exports only `IFlowExecutor` (a BaseExecutor subclass). Pure,
// return-value-observable surface staged here:
//   - createIFlowSignature (verbatim; crypto HMAC-SHA256 is deterministic)
//   - transformRequest — verbatim logic behind a JSON deep-clone wrapper so
//     the in-place `body.stream_options` mutation is observable (same trick
//     as executors-kiro's stripBlacklisted).
//
// js_only (not in this oracle): generateUUID (crypto.randomUUID —
// nondeterministic), buildHeaders (randomUUID + Date.now session id),
// buildUrl (returns config.baseUrl — trivial), IFlowExecutor class,
// PROVIDERS.iflow config lookup.

import crypto from "crypto";

// Verbatim from iflow.js:29-35.
function _createIFlowSignature(userAgent, sessionID, timestamp, apiKey) {
  if (!apiKey) return "";
  const payload = `${userAgent}:${sessionID}:${timestamp}`;
  const hmac = crypto.createHmac("sha256", apiKey);
  hmac.update(payload);
  return hmac.digest("hex");
}

export function createIFlowSignature(userAgent, sessionID, timestamp, apiKey) {
  return _createIFlowSignature(userAgent, sessionID, timestamp, apiKey);
}

// Verbatim transformRequest body (iflow.js:99-105) applied to a clone.
function _transformRequest(model, body, stream, credentials) {
  // Inject stream_options for streaming requests to get usage data
  if (stream && body.messages && !body.stream_options) {
    body.stream_options = { include_usage: true };
  }
  return body;
}

export function transformRequest(model, body, stream, credentials) {
  const clone = body === undefined ? undefined : JSON.parse(JSON.stringify(body));
  return _transformRequest(model, clone, stream, credentials);
}
