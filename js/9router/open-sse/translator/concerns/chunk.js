// Build OpenAI chat.completion.chunk. Caller supplies id/created/model so each
// translator keeps its exact id-generation + created semantics (no Date.now here).
//
// JS_ONLY: the returned chunk embeds `delta` by reference — callers mutate the
// delta/toolCall object after emitting (e.g. claude-to-openai.js appends
// tool-call argument JSON), and deferred readers must see that mutation.
// Object identity cannot cross the Rust bridge, so this stays in JS.
// See rust/translator-concerns/rust-anything.json js_only.
export function buildChunk({ id, created, model }, delta, finishReason = null) {
  return {
    id,
    object: "chat.completion.chunk",
    created,
    model,
    choices: [{ index: 0, delta, finish_reason: finishReason }],
  };
}
