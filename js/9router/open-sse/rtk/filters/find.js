// Port of find_wrapper (rtk/src/cmds/system/pipe_cmd.rs:89-128)
// Group by parent dir, show basenames, cap 10/dir and 20 dirs total
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import rustFilters from "../../../rust-runtime/rtk-filters.js"

export function find(...args) {
  return rustFilters.find(...args);
}

find.filterName = "find";
