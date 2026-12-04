import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustSharedUtils = require("../../../../../rust/shared-utils/index.cjs");

// Utility function to merge class names
// Handles conditional classes and removes duplicates

// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function cn(...classes) {
  return rustSharedUtils.cn(...classes);
}
