import ora from "ora";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustOauthUtils = require("../../../../../../rust/oauth-utils/index.cjs");

/**
 * UI Helper Functions
 */

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function success(message) {
  return rustOauthUtils.success(message);
}

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function error(message) {
  return rustOauthUtils.error(message);
}

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function info(message) {
  return rustOauthUtils.info(message);
}

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function warn(message) {
  return rustOauthUtils.warn(message);
}

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function gray(message) {
  return rustOauthUtils.gray(message);
}

export function spinner(text) {
  return ora(text);
}

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function printSection(title) {
  return rustOauthUtils.printSection(title);
}

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function printKeyValue(key, value, isSuccess = false) {
  return rustOauthUtils.printKeyValue(key, value, isSuccess);
}

// Rust port: rust/oauth-utils. The JS body is disabled; Rust errors propagate.
export function printList(items, isSuccess = false) {
  return rustOauthUtils.printList(items, isSuccess);
}

