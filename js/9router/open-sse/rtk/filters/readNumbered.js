// Handles Cursor/Codex read_file output: "  1|content\n  2|content".
// Strategy mirrors Rust filter::smart_truncate (filter.rs): keep head+tail, drop middle.
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustFilters = require("../../../../../rust/rtk-filters/index.cjs");

export function readNumbered(...args) {
  return rustFilters.readNumbered(...args);
}

readNumbered.filterName = "read-numbered";

export const READ_NUMBERED_LINE_RE = /^\s*\d+\|/;
