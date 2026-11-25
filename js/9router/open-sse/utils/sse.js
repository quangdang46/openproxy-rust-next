import sseRust from "../../../../rust/sse/index.cjs";

/**
 * SSE frame builders. Rust port: `rust/sse`.
 *
 * `sseChunk` returns `` `data: ${JSON.stringify(data)}\n\n` `` and
 * `chatChunkSse` builds the OpenAI `chat.completion.chunk` object with key
 * order id, object, created, model, choices — both now run in Rust.
 */
export const sseChunk = sseRust.sseChunk;
export const chatChunkSse = sseRust.chatChunkSse;
