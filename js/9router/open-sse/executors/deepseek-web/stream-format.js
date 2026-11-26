// Pure DeepSeek stream content/citation formatting.
// Ported to the `deepseek-stream-format-rs` native crate.

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const native = require("../../../../../rust/deepseek-stream-format/index.cjs");

export function isThinkingModel(model) {
  return native.isThinkingModel(model);
}

export function isSearchModel(model) {
  return native.isSearchModel(model);
}

export function cleanDeepSeekToken(text) {
  return native.cleanDeepSeekToken(text);
}

export function formatStreamContent(raw, model) {
  return native.formatStreamContent(raw, model);
}

export function appendSearchCitations(searchResults, model) {
  return native.appendSearchCitations(searchResults, model);
}
