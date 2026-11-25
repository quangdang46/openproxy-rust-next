import upstreamHeadersRust from "../../../../rust/upstream-headers/index.cjs";

/**
 * Keep only the upstream headers safe to forward to the client:
 * `retry-after`, `x-should-retry`, and `anthropic-ratelimit-*`.
 *
 * Rust port: `rust/upstream-headers`. `Headers`-like objects cannot cross the
 * N-API bridge, so forEach-capable inputs are flattened to `[name, value]`
 * pairs first; everything else goes through unchanged (the port returns `{}`
 * for values without `forEach`, matching the original).
 */
export function upstreamResponseHeaders(headers) {
  if (headers != null && typeof headers.forEach === "function" && !Array.isArray(headers)) {
    const pairs = [];
    headers.forEach((value, name) => pairs.push([name, value]));
    return upstreamHeadersRust.upstreamResponseHeadersPairs(pairs);
  }
  return upstreamHeadersRust.upstreamResponseHeaders(headers);
}
