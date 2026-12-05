// Port of compact_ls (rtk/src/cmds/system/ls.rs:154-232)
// Input: `ls -la` style output. Output: compact "name/  (dirs)\nname  size"
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import rustFilters from "../../../rust-runtime/rtk-filters.js"

export function ls(...args) {
  return rustFilters.ls(...args);
}

ls.filterName = "ls";
