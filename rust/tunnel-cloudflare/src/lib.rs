//! Real-Rust port, migrated off the rust-anything scaffold. Pure
//! helpers from the JS route are ported for real in `port::`;
//! IO-bound handlers/DB lookups stay JS (called out per helper).
//! `src/napi.rs` stays behind the non-default `napi-compat`
//! feature; `js-bridge` is a plain dependency.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

/// `getDownloadUrl(platform, arch)` (`cloudflared.js:43`).
pub fn get_download_url(platform: &str, arch: &str) -> Result<String, String> {
    port::get_download_url(platform, arch)
}

/// `QUICK_TUNNEL_PROTOCOLS` membership (`cloudflared.js:15`).
pub fn is_quick_tunnel_protocol(protocol: &str) -> bool {
    port::is_quick_tunnel_protocol(protocol)
}
