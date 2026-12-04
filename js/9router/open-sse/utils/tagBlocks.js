import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustTagBlocks = require("../../../../rust/tag-blocks/index.cjs");

// RegExp objects carry no enumerable own properties, so they cannot cross the
// bridge as-is; the port reads only `.source`/`.flags`, so pass that data.
function regexData(re) {
  return re instanceof RegExp ? { source: re.source, flags: re.flags } : re;
}

// Rust port: rust/tag-blocks. The JS body is disabled; Rust errors propagate.
export function findTagBlocks(text, openTag, closeTag) {
  return rustTagBlocks.findTagBlocks(text, regexData(openTag), regexData(closeTag));
}
