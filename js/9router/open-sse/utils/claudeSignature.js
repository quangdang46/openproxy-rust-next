// Claude thinking signature validation (ported from CLIProxyAPI internal/signature).
// E-form: single-layer base64, decoded[0] == 0x12 (Claude marker).
// R-form: double-layer base64, outer decoded[0] == 'E', inner decoded[0] == 0x12.
// Cache prefix "...#sig" stripped before validation.
//
// Ported to Rust (rust/claude-signature) — Node-lenient base64 semantics
// (+/- and -/_ alphabets, '=' terminates, unpadded tails emit bytes).
import rustSig from "../../rust-runtime/claude-signature.js"

const MAX_CLAUDE_SIGNATURE_LEN = 32 * 1024 * 1024;
const CLAUDE_SIGNATURE_MARKER = 0x12;

export function hasClaudeSignaturePrefix(...args) {
  return rustSig.hasClaudeSignaturePrefix(...args);
}

// Strict-ish: validates base64 layers + Claude marker byte.
export function isValidClaudeSignature(...args) {
  return rustSig.isValidClaudeSignature(...args);
}
