// Port of Rust git::compact_diff (src/cmds/git/git.rs L325-413)
// Compacts unified diff: file headers, hunk-level truncation at 100 lines, +/-/context counting
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustFilters = require("../../../../../rust/rtk-filters/index.cjs");

export function gitDiff(...args) {
  return rustFilters.gitDiff(...args);
}

gitDiff.filterName = "git-diff";
