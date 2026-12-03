//! JS bindings for `open-sse/executors/chatgpt-web/attachments.js`: generated from the signatures in `port.rs` by rust-anything.
//! `pub mod` surface is always available; the #[napi] exports live in
//! `napi_api` behind the default `napi` feature (disable it when depending
//! on this crate as an rlib). Regenerate with `rust-anything refresh`.

pub mod js;
pub mod port;
pub mod utf16;
pub mod wire;

#[cfg(feature = "napi")]
mod napi_api;
