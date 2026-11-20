/**
 * Detect CLI tool identity from request headers/body.
 * Used to determine if a request can be passed through losslessly.
 *
 * Ported to Rust: rust/client-detector (both exports are pure string/table logic).
 */

import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustDetector = require("../../../../rust/client-detector/index.cjs");

/**
 * Detect which CLI tool is making the request.
 * Returns one of: "claude" | "gemini-cli" | "antigravity" | "codex" | "github-copilot" | "deepseek-tui" | null
 * @param {object} headers - Lowercase header key/value object
 * @param {object} body    - Parsed request body
 */
export function detectClientTool(headers = {}, body = {}) {
  return rustDetector.detectClientTool(headers, body);
}

/**
 * Check if this CLI tool + provider pair should be passed through losslessly.
 * @param {string|null} clientTool - Result of detectClientTool()
 * @param {string} provider        - Provider ID (e.g. "claude", "gemini-cli")
 */
export function isNativePassthrough(clientTool, provider) {
  return rustDetector.isNativePassthrough(clientTool, provider);
}
