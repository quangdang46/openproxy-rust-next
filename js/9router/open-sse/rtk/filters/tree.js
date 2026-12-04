// Port of filter_tree_output (rtk/src/cmds/system/tree.rs:65-94)
// Removes summary line (e.g. "5 directories, 23 files") and trailing blanks.
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import rustFilters from "../../../rust-runtime/rtk-filters.js"

export function tree(...args) {
  return rustFilters.tree(...args);
}

tree.filterName = "tree";
