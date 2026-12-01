//! JS bindings for `open-sse/translator/webTools.js`.
//! `pub mod` surface is always available; the #[napi] exports live in
//! `napi_api` behind the default `napi` feature (disable it when depending
//! on this crate as an rlib). Regenerate with `rust-anything refresh`.

pub mod js;
pub mod port;
pub mod wire;
pub mod utf16;

#[cfg(feature = "napi")]
mod napi_api;
