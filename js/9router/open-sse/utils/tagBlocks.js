import rustTagBlocks from "../../rust-runtime/tag-blocks.js"

// RegExp objects carry no enumerable own properties, so they cannot cross the
// bridge as-is; the port reads only `.source`/`.flags`, so pass that data.
function regexData(re) {
  return re instanceof RegExp ? { source: re.source, flags: re.flags } : re;
}

// Rust port: rust/tag-blocks. The JS body is disabled; Rust errors propagate.
export function findTagBlocks(text, openTag, closeTag) {
  return rustTagBlocks.findTagBlocks(text, regexData(openTag), regexData(closeTag));
}
