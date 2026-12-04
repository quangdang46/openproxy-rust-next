// Record-time shim for `src/lib/db/repos/requestDetailsRepo.js`.
// `sanitizeHeaders` is not a named export — the module only exposes it via
// `export const __test__ = { sanitizeHeaders }` (requestDetailsRepo.js:71),
// which the bridge/recorder cannot see. This ESM wrapper re-exports it under
// its own name so `record.mjs` can resolve `mod.sanitizeHeaders`.
// Run with the crate's `.rust-anything/register.mjs` resolve hooks and
// RUST_ANYTHING_PATHS='[["@/lib/*",["<repo>/js/9router/src/lib/*"]]]' so the
// real module's `@/lib/dataDir.js` import resolves.
const mod = await import(
  'file:///C:/Users/dang.tran/Documents/Projects/openproxy-rust-next/js/9router/src/lib/db/repos/requestDetailsRepo.js'
)

export const sanitizeHeaders = mod.__test__.sanitizeHeaders
export default mod
