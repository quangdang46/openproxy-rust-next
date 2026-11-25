// Shared system-prompt injector: appends an instruction into the system message of
// the final request body, dispatching by format so it works for translated and
// native-passthrough flows. Used by caveman.js and ponytail.js.
//
// Ported to Rust (rust/rtk-system-inject) — the port returns an ordered edit
// list ({op:"set"|"insert", path, [index], value}) replayed below, since the
// original mutates `body` in place inside fail-open try/catch sites.

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustInject = require("../../../../rust/rtk-system-inject/index.cjs");

export function injectSystemPrompt(body, format, prompt) {
  try {
    if (!body || !prompt) return;
    if (typeof body !== "object") return;
    const { edits } = rustInject.injectSystemPromptEdits(body, format, prompt);
    if (!edits || edits.length === 0) return;
    replayEdits(body, edits);
  } catch (_) {
    // fail-open
  }
}

// Replays the Rust-recorded edits onto `body`. Paths are property names and
// array indices; "set" assigns the last key, "insert" splices into the array
// addressed by the whole path. Each edit is individually fail-open to mirror
// the original's per-site try/catch.
function replayEdits(body, edits) {
  for (const e of edits) {
    try {
      if (e.op === "insert") {
        let arr = body;
        for (const k of e.path) arr = arr[k];
        arr.splice(e.index, 0, e.value);
        continue;
      }
      let o = body;
      for (let i = 0; i < e.path.length - 1; i++) o = o[e.path[i]];
      o[e.path[e.path.length - 1]] = e.value;
    } catch (_) {
      // frozen/proxy fail-open — same as the original's inner catches
    }
  }
}
