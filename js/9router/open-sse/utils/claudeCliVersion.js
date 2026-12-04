// Live Claude Code CLI version for the claude-cli/x.y.z fingerprint.
// Anthropic gates new models on a minimum CLI version (error_code
// "claude_code_version_too_old"), so a hardcoded version goes stale with every
// model launch. We resolve the latest published @anthropic-ai/claude-code from
// npm, cache it, and never go below the bundled fallback.
//
// Override: CLAUDE_CLI_VERSION env pins a version and disables the lookup.
//
// MIGRATED: version state (`fallback`, `current`) and all version logic live
// in Rust — rust/claude-cli-version. JS keeps only what cannot cross the
// N-API bridge: the async npm `lookup` (injectable fetchImpl +
// AbortController/setTimeout), its scheduling state (`nextCheckAt`,
// `inflight`), and `applyClaudeCliVersion`'s `instanceof Headers` handling.
// `lookup` records its result via `setClaudeCliCurrent`, so Rust remains the
// single source of truth — no state split. Rust errors surface as errors.

import claudeCliRust from "../../rust-runtime/claude-cli-version.js";

const { getClaudeCliVersion: rustGetVersion, setClaudeCliFallback: rustSetFallback, setClaudeCliCurrent: rustSetCurrent } = claudeCliRust;

// The JSON-path export surfaces Rust errors as `Error` with a "TypeError: …"
// reason; restore the original exception type (same mapping as index.cjs).
const JS_ERRORS = /^(TypeError|RangeError|SyntaxError|ReferenceError|URIError|EvalError): ([\s\S]*)$/;
const ERROR_CTORS = { TypeError, RangeError, SyntaxError, ReferenceError, URIError, EvalError };
function rustCall(fn, ...args) {
  try {
    return fn(...args);
  } catch (e) {
    const m = JS_ERRORS.exec(e?.message ?? "");
    if (m) throw new ERROR_CTORS[m[1]](m[2]);
    throw e;
  }
}

const NPM_URL = "https://registry.npmjs.org/@anthropic-ai/claude-code/latest";
const TTL_MS = 6 * 60 * 60 * 1000;
const RETRY_MS = 10 * 60 * 1000;
const TIMEOUT_MS = 3000;
const VERSION_RE = /^\d+\.\d+\.\d+$/;

// Fetch scheduling only — version state lives in Rust.
let nextCheckAt = 0;
let inflight = null;

// `pinned` gates the fetch path only; the pinned *value* is read by Rust
// (env pin always wins in getClaudeCliVersion). Mirrors the original's
// module-load env read closely enough for a skip-fetch boolean.
const pinned = typeof process !== "undefined" && VERSION_RE.test(process.env?.CLAUDE_CLI_VERSION || "")
  ? process.env.CLAUDE_CLI_VERSION
  : null;

function cmp(a, b) {
  const pa = a.split(".").map(Number);
  const pb = b.split(".").map(Number);
  for (let i = 0; i < 3; i++) if (pa[i] !== pb[i]) return pa[i] - pb[i];
  return 0;
}

export function setClaudeCliFallback(version) {
  // String() mirrors VERSION_RE.test's ToString coercion; Rust re-validates
  // and applies the same "only raise" rule.
  rustCall(rustSetFallback, String(version));
}

export function getClaudeCliVersion() {
  return rustCall(rustGetVersion);
}

async function lookup(fetchImpl) {
  const ctrl = new AbortController();
  const timer = setTimeout(() => ctrl.abort(), TIMEOUT_MS);
  try {
    const res = await fetchImpl(NPM_URL, { signal: ctrl.signal, headers: { Accept: "application/json" } });
    if (!res.ok) throw new Error(`npm ${res.status}`);
    const version = (await res.json())?.version;
    if (!VERSION_RE.test(version || "")) throw new Error("bad version");
    rustCall(rustSetCurrent, version);
    nextCheckAt = Date.now() + TTL_MS;
  } catch {
    nextCheckAt = Date.now() + RETRY_MS;
  } finally {
    clearTimeout(timer);
    inflight = null;
  }
}

// Refresh if stale. Awaits at most TIMEOUT_MS; failures keep the last known value.
export async function ensureClaudeCliVersion(fetchImpl) {
  if (pinned || Date.now() < nextCheckAt) return getClaudeCliVersion();
  if (!inflight) inflight = lookup(fetchImpl);
  await inflight;
  return getClaudeCliVersion();
}

const UA_RE = /claude-cli\/\d+\.\d+\.\d+/g;
// Rewrite claude-cli/x.y.z in header values to the live version (object or Headers).
export function applyClaudeCliVersion(headers) {
  if (!headers) return headers;
  const v = getClaudeCliVersion();
  // Never downgrade a fingerprint to an invalid/placeholder version.
  if (!VERSION_RE.test(v) || cmp(v, "1.0.0") < 0) return headers;
  const fix = (val) => (typeof val === "string" ? val.replace(UA_RE, `claude-cli/${v}`) : val);
  if (typeof Headers !== "undefined" && headers instanceof Headers) {
    const out = new Headers(headers);
    for (const [k, val] of headers.entries()) out.set(k, fix(val));
    return out;
  }
  if (Array.isArray(headers)) return headers.map(([k, val]) => [k, fix(val)]);
  const out = {};
  for (const [k, val] of Object.entries(headers)) out[k] = fix(val);
  return out;
}
