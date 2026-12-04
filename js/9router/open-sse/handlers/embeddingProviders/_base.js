// Shared embedding helpers
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustEmbeddingProviders = require("../../../../../rust/embedding-providers/index.cjs");

// Rust port: rust/embedding-providers. The JS body is disabled; Rust errors propagate.
export function bearerAuth(creds) {
  return rustEmbeddingProviders.bearerAuth(creds);
}
