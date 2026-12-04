// Port of git::format_status_output (rtk/src/cmds/git/git.rs:619-730)
// Output format:
//   * <branch>
//   + Staged: N files
//      path1
//      ... +K more
//   ~ Modified: N files
//   ? Untracked: N files
//   conflicts: N files
//   clean — nothing to commit
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import rustFilters from "../../../rust-runtime/rtk-filters.js"

export function gitStatus(...args) {
  return rustFilters.gitStatus(...args);
}

gitStatus.filterName = "git-status";
