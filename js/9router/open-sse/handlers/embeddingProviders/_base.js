// Shared embedding helpers
import rustEmbeddingProviders from "../../../rust-runtime/embedding-providers.js"

// Rust port: rust/embedding-providers. The JS body is disabled; Rust errors propagate.
export function bearerAuth(creds) {
  return rustEmbeddingProviders.bearerAuth(creds);
}
