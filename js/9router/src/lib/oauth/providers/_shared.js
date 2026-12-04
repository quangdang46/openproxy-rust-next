import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustOauthProviders = require("../../../../../../rust/oauth-providers/index.cjs");

// Shared helpers used across provider entry files (currently trae + windsurf).

// Rust port: rust/oauth-providers. The JS body is disabled; Rust errors propagate.
export function extractJsonPath(root, paths) {
  return rustOauthProviders.extractJsonPath(root, paths);
}
