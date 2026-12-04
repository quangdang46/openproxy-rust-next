// Deterministic oracle for open-sse/executors/trae.js — staged copy of the
// pure module-scope helper (the file exports only `TraeExecutor`; class and
// network paths stay js_only). Self-contained, no deps.
//
// js_only: TraeExecutor class, STREAM_TIMEOUT_MS (process.env), TRAE_UA const.

function flattenQuery(messages) {
  const parts = [];
  for (const m of messages) {
    let content = "";
    if (typeof m.content === "string") content = m.content;
    else if (Array.isArray(m.content)) {
      content = m.content
        .map((p) => {
          if (typeof p === "string") return p;
          if (p && typeof p === "object") return String(p.text ?? "");
          return "";
        })
        .join("");
    }
    if (m.role === "system") parts.push(`[System]\n${content}`);
    else if (m.role === "assistant") parts.push(`[Assistant]\n${content}`);
    else parts.push(content);
  }
  // Trae expects query as a JSON-encoded string of typed content blocks.
  return JSON.stringify([{ type: "text", data: { content: parts.join("\n\n") } }]);
}

export { flattenQuery };
