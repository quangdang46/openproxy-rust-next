import streamHelpersRust from "../../../../rust/stream-helpers/index.cjs";

/**
 * SSE stream helpers. Rust port: `rust/stream-helpers`.
 *
 * `parseSSELine`, `hasValuableContent`, `formatSSE`, `buildStreamErrorBytes`
 * are pure and re-exported directly. `ensureStreamToolCallIds` and
 * `fixInvalidId` mutate their arguments, which cannot cross the N-API
 * bridge, so the adapter calls the `*Edits` exports and replays the edits
 * onto the original objects/Map (same pattern as `toolDeduper`).
 */
export const parseSSELine = streamHelpersRust.parseSSELine;
export const hasValuableContent = streamHelpersRust.hasValuableContent;
export const formatSSE = streamHelpersRust.formatSSE;
export const buildStreamErrorBytes = streamHelpersRust.buildStreamErrorBytes;

export function ensureStreamToolCallIds(chunk, seenIds) {
  const r = streamHelpersRust.ensureStreamToolCallIdsEdits(chunk, seenIds);
  for (const e of r.tc_ids) {
    const tc = chunk?.choices?.[e.choice]?.delta?.tool_calls?.[e.call];
    if (tc && typeof tc === "object") tc.id = e.id;
  }
  for (const [k, v] of r.seen) seenIds.set(k, v);
  return r.changed;
}

export function fixInvalidId(parsed) {
  const r = streamHelpersRust.fixInvalidIdEdits(parsed);
  if (r.changed) parsed.id = r.id;
  return r.changed;
}
