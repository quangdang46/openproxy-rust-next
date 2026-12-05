import rustSharedUtils from "../../../rust-runtime/shared-utils.js"

// Utility function to merge class names
// Handles conditional classes and removes duplicates

// Rust port: rust/shared-utils. The JS body is disabled; Rust errors propagate.
export function cn(...classes) {
  return rustSharedUtils.cn(...classes);
}
