// Generic fallback: collapse consecutive duplicate lines + blank-line dedupe + hard line cap
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustFilters = require("../../../../../rust/rtk-filters/index.cjs");

export function dedupLog(...args) {
  return rustFilters.dedupLog(...args);
}

dedupLog.filterName = "dedup-log";
