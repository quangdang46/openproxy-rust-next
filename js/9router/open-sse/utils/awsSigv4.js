import awsSigv4Rust from "../../../../rust/aws-sigv4/index.cjs";

/**
 * AWS Signature Version 4 request signing.
 *
 * Hand-rolled on node:crypto rather than pulling @aws-sdk/signature-v4, because every request
 * we sign is a single POST with a JSON body and no query string — the canonicalisation cases
 * that make SigV4 error-prone (multi-value headers, query ordering) never arise here.
 * Verified against AWS's published test vector in tests/unit/aws-sigv4.test.js.
 * (Implementation now lives in rust/aws-sigv4.)
 */

/**
 * Percent-encode per RFC 3986, leaving only the unreserved set alone.
 * encodeURIComponent is not enough on its own: it leaves !'()* unescaped, which AWS escapes.
 */
export function escapeUri(value) {
  return awsSigv4Rust.escapeUri(value);
}

/**
 * Sign a request and return the headers to send with it.
 *
 * @param {object} opts
 * @param {string} opts.method - HTTP method, e.g. "POST".
 * @param {string} opts.url - Absolute URL. Its path must already be escaped once.
 * @param {object} [opts.headers] - Headers to sign alongside the required host/x-amz-date.
 * @param {string} [opts.body] - Request body, already serialised.
 * @param {string} opts.region - e.g. "us-east-1".
 * @param {string} opts.service - e.g. "bedrock".
 * @param {object} opts.credentials - { accessKeyId, secretAccessKey, sessionToken? }.
 * @param {boolean} [opts.doubleEncodePath=true] - False only for S3-style services.
 * @param {Date} [opts.date] - Injectable for deterministic tests.
 * @returns {object} Headers including Authorization, X-Amz-Date and any session token.
 */
export function signAwsRequest(opts) {
  return awsSigv4Rust.signAwsRequest(opts);
}
