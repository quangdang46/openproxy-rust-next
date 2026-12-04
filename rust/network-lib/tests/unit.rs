//! Typed unit tests for the network-lib helpers.

use network_lib::{
    build_index_file, build_relay_function_zip, build_relay_url, crc32, netlify_headers,
    sha1_hex, sha256_hex,
};

#[test]
fn hashes_match_known_vectors() {
    // FIPS/SHA-2 test vectors and Node crypto equivalents.
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha1_hex(b"abc"),
        "a9993e364706816aba3e25717850c26c9cd0d89d"
    );
    assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    assert_eq!(sha256_hex(b""), sha256_hex(b"")); // deterministic
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}

#[test]
fn relay_url() {
    assert_eq!(
        build_relay_url("https://x.netlify.app"),
        "https://x.netlify.app/.netlify/functions/relay"
    );
    // One trailing slash stripped.
    assert_eq!(
        build_relay_url("https://x.netlify.app/"),
        "https://x.netlify.app/.netlify/functions/relay"
    );
    // Empty → JS falsy branch: bare path.
    assert_eq!(build_relay_url(""), "/.netlify/functions/relay");
    // "0" is a truthy string in JS.
    assert_eq!(build_relay_url("0"), "0/.netlify/functions/relay");
}

#[test]
fn headers() {
    let h = netlify_headers("tok");
    assert_eq!(
        h,
        vec![
            ("Authorization".to_string(), "Bearer tok".to_string()),
            ("User-Agent".to_string(), "9Router".to_string()),
        ]
    );
}

#[test]
fn zip_and_index_are_deterministic() {
    let z1 = build_relay_function_zip();
    let z2 = build_relay_function_zip();
    assert_eq!(z1, z2);
    assert_eq!(z1.zip.len(), z1.zip.len());
    assert_eq!(z1.sha256.len(), 64);
    // ZIP local file header magic.
    assert_eq!(&z1.zip[..4], &[0x50, 0x4b, 0x03, 0x04]);

    let idx = build_index_file();
    assert!(idx.content.starts_with(b"<!doctype html>"));
    assert_eq!(idx.sha1.len(), 40);
}
