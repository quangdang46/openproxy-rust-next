// Stateful decoder for ChatGPT's compact `delta_encoding: v1` document stream.
// Pure codec slice ported to rust/chatgpt-web-delta; decoder state crosses
// the N-API boundary as a serializable object.
import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const rust = require("../../../../../rust/chatgpt-web-delta/index.cjs");

export function parseChatGptWebEncodedItem(encodedItem) {
  return rust.parseChatGptWebEncodedItem(encodedItem);
}

export class ChatGptWebDeltaV1Decoder {
  constructor() {
    this._state = rust.decoderInit();
  }

  snapshot() {
    return rust.decoderSnapshot(this._state);
  }

  ingest(encodedItem) {
    const out = rust.decoderIngest(this._state, encodedItem);
    // The port always returns the post-ingest state — including partial
    // mutations when a delta throws mid-stream, matching the original.
    this._state = out.state;
    if (out.error !== undefined) {
      const m = out.error;
      throw m.startsWith("TypeError: ")
        ? new TypeError(m.slice("TypeError: ".length))
        : new Error(m);
    }
    return { events: out.events, changed: out.changed, done: out.done };
  }
}
