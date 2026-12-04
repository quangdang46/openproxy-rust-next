// Generic fallback: collapse consecutive duplicate lines + blank-line dedupe + hard line cap
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import rustFilters from "../../../rust-runtime/rtk-filters.js"

export function dedupLog(...args) {
  return rustFilters.dedupLog(...args);
}

dedupLog.filterName = "dedup-log";
