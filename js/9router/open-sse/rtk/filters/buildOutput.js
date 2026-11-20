// Compress build tool output (npm, cargo, pip, maven, gradle, etc.)
// Keeps: errors, warnings, final summary
// Strips: progress logs, verbose "Compiling X" lists, download logs

// Cargo/rustc error continuation: " --> file:line", "  |", "N | code", "  = note: ..."
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustFilters = require("../../../../../rust/rtk-filters/index.cjs");

export function buildOutput(...args) {
  return rustFilters.buildOutput(...args);
}

buildOutput.filterName = "build-output";
