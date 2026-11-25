// Port of auto_detect_filter (rtk/src/cmds/system/pipe_cmd.rs:132-188) + JS extras
// Detection order: git-log → git-diff → git-status → build-output → grep → find → tree → ls → search-list
//                  → read-numbered → dedup-log → smart-truncate → null
//
// Ported to Rust (rust/rtk-autodetect): the detector returns a filter name;
// this adapter maps it back to the filter function. Detection regexes,
// constants, and UTF-16/JS-regex semantics live in the port.

import { createRequire } from "node:module";
import { FILTERS } from "./constants.js";
import { gitDiff } from "./filters/gitDiff.js";
import { gitStatus } from "./filters/gitStatus.js";
import { gitLog } from "./filters/gitLog.js";
import { buildOutput } from "./filters/buildOutput.js";
import { grep } from "./filters/grep.js";
import { find } from "./filters/find.js";
import { dedupLog } from "./filters/dedupLog.js";
import { ls } from "./filters/ls.js";
import { tree } from "./filters/tree.js";
import { smartTruncate } from "./filters/smartTruncate.js";
import { readNumbered } from "./filters/readNumbered.js";
import { searchList } from "./filters/searchList.js";

const require = createRequire(import.meta.url);
const rustAuto = require("../../../../rust/rtk-autodetect/index.cjs");

const BY_NAME = {
  [FILTERS.GIT_LOG]: gitLog,
  [FILTERS.GIT_DIFF]: gitDiff,
  [FILTERS.GIT_STATUS]: gitStatus,
  [FILTERS.BUILD_OUTPUT]: buildOutput,
  [FILTERS.GREP]: grep,
  [FILTERS.FIND]: find,
  [FILTERS.TREE]: tree,
  [FILTERS.LS]: ls,
  [FILTERS.SEARCH_LIST]: searchList,
  [FILTERS.READ_NUMBERED]: readNumbered,
  [FILTERS.DEDUP_LOG]: dedupLog,
  [FILTERS.SMART_TRUNCATE]: smartTruncate,
};

export function autoDetectFilter(text) {
  let name;
  try {
    name = rustAuto.autoDetectFilterName(text);
  } catch (e) {
    // The port reports V8-style "TypeError: …" reasons; restore the class.
    if (typeof e?.message === "string" && e.message.startsWith("TypeError:")) {
      throw new TypeError(e.message.slice("TypeError: ".length));
    }
    throw e;
  }
  return name ? (BY_NAME[name] ?? null) : null;
}
