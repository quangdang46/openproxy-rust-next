/**
 * Qoder model-queue handling, reverse-engineered from qodercli 1.1.41.
 *
 * When a model is temporarily out of capacity Qoder answers the inference
 * request with a `{statusCodeValue, body}` SSE envelope whose body carries:
 *
 *   { "code": "10605",
 *     "message": "{\"isQueued\":true,\"modelKey\":\"auto\",\"queueCount\":0,
 *                  \"queueType\":\"p3\",\"retryAfterSeconds\":30,
 *                  \"serviceAvailable\":false,\"subCode\":\"RESOURCE_LIMIT\",
 *                  \"waitTime\":30}",
 *     "subCode": "RESOURCE_LIMIT" }
 *
 * That is a transient capacity signal, not a quota block: the model becomes
 * available again in ~30s and the same request then succeeds. qodercli keeps
 * the request open, polls the model-queue status endpoint, and replays the
 * inference once the model is ready.
 *
 * The payload is frequently double- or triple-encoded (the queue object lives
 * inside a JSON string inside a JSON string), so every lookup walks the nested
 * tree and parses JSON-encoded string fields as it goes.
 */

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustQoderQueue = require("../../../../../rust/qoder-queue/index.cjs");

export const QODER_QUEUE_CODE = "10605";
export const QODER_MODEL_QUEUE_MAX_WAIT_ENV = "QODER_MODEL_QUEUE_MAX_WAIT_MS";

// qodercli caps the wait at 1h; that is far too long for a gateway holding a
// client request. The queue clears in ~30s windows, so 3 minutes covers several
// of them and still returns a retryable error instead of hanging. Raise it with
// QODER_MODEL_QUEUE_MAX_WAIT_MS when the caller can afford to wait.
const DEFAULT_MAX_WAIT_MS = 600_000;

/**
 * Parse a queue payload into a normalised descriptor.
 *
 * Returns null unless the payload actually carries a queue signal — a plain
 * `code: "10605"` without the inner object still counts, because the code alone
 * is the signal the executor keys off.
 */
// Rust port: rust/qoder-queue. The JS body is disabled; Rust errors propagate.
export function parseQoderQueueInfo(input) {
  return rustQoderQueue.parseQoderQueueInfo(input);
}

/**
 * True when a parsed response body carries the model-queue signal.
 * Accepts a raw string, a parsed object, or an SSE envelope body.
 */
// Rust port: rust/qoder-queue. The JS body is disabled; Rust errors propagate.
export function isQoderQueuedBody(input) {
  return rustQoderQueue.isQoderQueuedBody(input);
}

/**
 * Delay before the next attempt.
 *
 * Two sources feed this and they are not equally trustworthy:
 *
 * - the **inference refusal** carries waitTime/retryAfterSeconds for the queue
 *   the request actually sits in, so its hint is honoured;
 * - the **queue-status endpoint** has been observed answering
 *   `isQueued:false, retryAfterSeconds:2` while the inference call is still
 *   refused. Replaying every 2s on that hint makes the throttle worse, so a
 *   status-derived delay never drops below STATUS_HINT_FLOOR_MS.
 *
 * Both are clamped into MIN_RETRY_MS..MAX_RETRY_MS.
 */
// Rust port: rust/qoder-queue. The JS body is disabled; Rust errors propagate.
export function computeQoderQueueDelayMs(info, options) {
  return rustQoderQueue.computeQoderQueueDelayMs(info, options);
}

/** Total budget for holding a request open while its model is queued. */
export function qoderQueueMaxWaitMs() {
  const raw = Number(process.env[QODER_MODEL_QUEUE_MAX_WAIT_ENV]);
  if (Number.isFinite(raw) && raw > 0) return raw;
  return DEFAULT_MAX_WAIT_MS;
}

/**
 * The queue-status endpoint qodercli polls. Both parameters are required —
 * omitting either answers HTTP 400.
 */
export function qoderQueueStatusUrl(baseUrl, { requestSetId, modelKey, queueType } = {}) {
  const params = new URLSearchParams();
  if (requestSetId) params.set("requestSetId", requestSetId);
  if (modelKey) params.set("modelKey", modelKey);
  if (queueType) params.set("queueType", queueType);
  return `${baseUrl}/algo/api/v2/service/ask/queue/status?${params.toString()}`;
}

/**
 * Parse the queue-status response. Returns null when the body is not the shape
 * we expect, which the caller treats as "status endpoint unusable" and falls
 * back to timed replays.
 */
// Rust port: rust/qoder-queue. The JS body is disabled; Rust errors propagate.
export function parseQoderQueueStatus(input) {
  return rustQoderQueue.parseQoderQueueStatus(input);
}
