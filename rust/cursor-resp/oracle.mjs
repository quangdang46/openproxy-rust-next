// Deterministic oracle for cursor-to-openai.js — the register() side effect
// pulls the whole translator registry, so record/diff run against this
// verbatim copy of cursorToOpenAIResponse (state param unused, as in source).
export function cursorToOpenAIResponse(chunk, state) {
  if (!chunk) return null;

  if (chunk.object === "chat.completion.chunk" && chunk.choices) {
    return chunk;
  }

  if (chunk.object === "chat.completion" && chunk.choices) {
    return chunk;
  }

  return chunk;
}
