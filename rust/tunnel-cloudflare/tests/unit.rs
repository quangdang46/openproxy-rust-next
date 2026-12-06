//! Expectations from `cloudflared.js:15-54`.

use tunnel_cloudflare::{get_download_url, is_quick_tunnel_protocol};

#[test]
fn download_urls() {
    assert_eq!(
        get_download_url("darwin", "arm64").unwrap(),
        "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-darwin-arm64.tgz"
    );
    assert_eq!(
        get_download_url("win32", "arm64").unwrap(),
        "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-windows-386.exe"
    );
    // Unknown arch falls back to the platform binary.
    assert_eq!(
        get_download_url("linux", "riscv64").unwrap(),
        "https://github.com/cloudflare/cloudflared/releases/latest/download/cloudflared-linux-amd64"
    );
    assert_eq!(get_download_url("freebsd", "x64"), Err("Unsupported platform: freebsd".to_string()));
}

#[test]
fn quick_tunnel_protocols() {
    assert!(is_quick_tunnel_protocol("http2"));
    assert!(is_quick_tunnel_protocol("quic"));
    assert!(is_quick_tunnel_protocol("auto"));
    assert!(!is_quick_tunnel_protocol("http1"));
}
