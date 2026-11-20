// Port of grep_wrapper (rtk/src/cmds/system/pipe_cmd.rs:50-86)
// Input format: "file:lineno:content" — splitn(3, ':') in Rust
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustFilters = require("../../../../../rust/rtk-filters/index.cjs");

export function grep(...args) {
  return rustFilters.grep(...args);
}

grep.filterName = "grep";
