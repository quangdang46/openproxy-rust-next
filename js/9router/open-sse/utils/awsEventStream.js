import awsEventStreamRust from "../../rust-runtime/aws-event-stream.js";

const { crc32: rustCrc32, parseEventFrame: rustParseEventFrame, encodeEventFrame: rustEncodeEventFrame } = awsEventStreamRust;

/**
 * AWS EventStream binary framing: CRC32 and single-frame decoding.
 *
 * Extracted verbatim from executors/kiro.js, which hardened this against malformed frames.
 * Bedrock's invoke-with-response-stream uses the identical framing, and keeping one
 * implementation means a bounds or CRC fix cannot land in only half of the codebase.
 *
 * Frame layout: [totalLength u32][headersLength u32][preludeCrc u32][headers][payload][messageCrc u32]
 */

export const crc32 = rustCrc32;

/**
 * Decode one complete frame. Throws on any integrity failure rather than returning partial
 * data, because a silently truncated frame becomes a silently truncated model response.
 *
 * @param {Uint8Array} data - Exactly one frame, totalLength bytes long.
 * @param {object} [limits]
 * @returns {{headers: object, payload: object|null}}
 */
export const parseEventFrame = rustParseEventFrame;

/**
 * Build one frame. Only used by tests and fixtures — nothing in the request path emits
 * EventStream — but it lives here so encode and decode stay in step.
 *
 * @param {object} headers - String-valued headers, written as type 7 (string).
 * @param {object|null} payload - JSON-serialisable payload.
 * @returns {Uint8Array}
 */
export const encodeEventFrame = rustEncodeEventFrame;
