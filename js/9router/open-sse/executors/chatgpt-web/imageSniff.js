// Compact image format + dimension sniffing (PNG / JPEG / GIF / WebP) for
// chatgpt-web attachment validation. Pure sniffing lives in the
// `image-sniff-rs` native crate; the size-limit consts stay JS literals.

import { createRequire } from "node:module";
const require = createRequire(import.meta.url);
const native = require("../../../../../rust/image-sniff/index.cjs");

export const MAX_IMAGE_DECODE_EDGE = 11264;
export const MAX_IMAGE_PIXELS = 40 * 1000 * 1000;

/** Sniff the image format ("png" | "jpeg" | "gif" | "webp") or null. */
export function sniffImageFormat(bytes) {
  return native.sniffImageFormat(bytes);
}

/** Sniff pixel dimensions or null when undecodable/unsupported. */
export function sniffImageDimensions(bytes) {
  return native.sniffImageDimensions(bytes);
}
