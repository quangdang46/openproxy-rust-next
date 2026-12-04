"use strict";

const rustMitm = require("../../../../rust/mitm/index.cjs");

// Rewrite Antigravity IDE markers on generation requests so upstream AG 2.x
// backend accepts them. Catalog and other passthrough requests retain the
// client's current identity. Hardcoded MVP — toggle/version configurable later.

const ANTIGRAVITY_IDE_VERSION = "2.24.0";

// Rust port: rust/mitm. The JS body is disabled; Rust errors propagate.
function rewriteAntigravityUserAgent(userAgent, version) {
  return rustMitm.rewriteAntigravityUserAgent(userAgent, version);
}

// Rust port: rust/mitm. The JS body is disabled; Rust errors propagate.
// The bridge cannot return the same Buffer instance, so restore object
// identity when the bytes are unchanged (callers rely on `===`).
function applyAntigravityIdeVersionOverride(bodyBuffer, headers, requestUrl) {
  const result = rustMitm.applyAntigravityIdeVersionOverride(bodyBuffer, headers, requestUrl);
  const out = result && result.bodyBuffer;
  if (out && bodyBuffer && out.length === bodyBuffer.length &&
      Buffer.from(out).equals(Buffer.from(bodyBuffer))) {
    result.bodyBuffer = bodyBuffer;
  }
  const outHeaders = result && result.headers;
  if (outHeaders && headers && typeof headers === "object" &&
      Object.keys(outHeaders).length === Object.keys(headers).length &&
      Object.entries(outHeaders).every(([k, v]) => headers[k] === v)) {
    result.headers = headers;
  }
  return result;
}

module.exports = {
  ANTIGRAVITY_IDE_VERSION,
  applyAntigravityIdeVersionOverride,
  rewriteAntigravityUserAgent,
};
