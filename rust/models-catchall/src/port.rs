//! The Rust port of `src/app/api/v1/models/[...model]/`.
//!
//! `GET` and `OPTIONS` stay JS-side (`js_only` in rust-anything.json):
//! `GET` is a Next.js route handler that joins the catch-all `model` param,
//! maps a single-segment kind slug through `KIND_SLUG_MAP`, then awaits
//! `getKeyAccessContext(request)` and `buildModelsList` /
//! `filterModelsListForKey` (service + DB IO) before returning
//! `Response.json`; `OPTIONS` returns a bare CORS `Response`. Response
//! objects and the model-catalog IO are not portable through the JSON
//! boundary. The only pure logic (KIND_SLUG_MAP lookup, identifier join)
//! is inlined in the handler and stays with it.
//!
//! `record` records 0 cases because `exports` is empty; the original
//! imports `../route.js` and `@/sse/services/keyAccess.js` (aliases
//! unresolvable by plain Node) anyway.

#![forbid(unsafe_code)]
