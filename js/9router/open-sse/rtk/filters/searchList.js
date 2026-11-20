// Compact "Result of search in '...' (total N files):\n- path\n- path" output
// (Cursor Glob tool). Groups by parent dir like find, shows basenames.
// Ported to Rust (rust/rtk-filters) — verified 414/414 recorded + 34/34 manual parity.
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustFilters = require("../../../../../rust/rtk-filters/index.cjs");

export function searchList(...args) {
  return rustFilters.searchList(...args);
}

searchList.filterName = "search-list";

export const SEARCH_LIST_HEADER_RE = /^Result of search in '[^']*' \(total (\d+) files?\):/;
