import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustDbHelpers = require("../../../../../../rust/db-helpers/index.cjs");

/**
 * SQLite binds TEXT as a NUL-terminated C string, so a bound string that
 * contains an embedded NUL cannot survive the round trip:
 *
 *  - better-sqlite3 rejects it outright: "TypeError: String contains null byte"
 *  - node:sqlite accepts it and silently keeps only the prefix before the NUL
 *
 * Telemetry routinely carries values that can contain one — a model id or
 * endpoint taken straight from the request, raw bytes out of a tool result, a
 * diff, decompiled output. The first case aborts the write (and with it the
 * background flush worker), the second loses data with no trace at all.
 *
 * Stripping the NUL bytes keeps the text readable and the write alive. JSON
 * columns need no special handling: JSON.stringify escapes control characters,
 * so a serialised payload never carries a literal NUL.
 *
 * Non-string values pass through untouched — numbers, null and undefined are
 * not text, and Buffers / TypedArrays are bound as BLOBs, which have an
 * explicit length and store binary fine.
 *
 * @param {unknown} value
 * @returns {unknown}
 */
// Rust port: rust/db-helpers. The JS body is disabled; Rust errors propagate.
// Non-strings pass through untouched — including object identity (Buffers,
// Dates, …), which a native round-trip cannot preserve.
export function stripNullBytes(value) {
  if (typeof value !== "string") return value;
  return rustDbHelpers.stripNullBytes(value);
}
