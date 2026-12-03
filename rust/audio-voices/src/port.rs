//! The Rust port of `src/app/api/v1/audio/voices/`.
//!
//! `GET` and `OPTIONS` stay JS-side (`js_only` in rust-anything.json):
//! `GET` fetches the upstream voices endpoint (`fetch`) or calls
//! `listTtsVoices()` for edge-tts/local-device (service IO), then shapes
//! the OpenAI-style `{ object: "list", data }` payload inside a
//! `Response.json` with CORS headers; `OPTIONS` returns a bare `Response`
//! with CORS headers. Response objects and provider IO are not portable
//! through the JSON boundary. The only pure-ish logic (PROVIDER_API map,
//! voice-row mapping) is inlined in the handler and stays with it.
//!
//! `record` records 0 cases because `exports` is empty; the original
//! imports `@/shared/constants/providers` and `@/lib/ttsVoices.js`
//! (aliases unresolvable by plain Node) anyway.

#![forbid(unsafe_code)]
