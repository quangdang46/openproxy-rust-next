//! Typed unit tests for `qoder_encode_body`.

use encoding_rs::{QODER_CUSTOM_ALPHABET, qoder_encode_body};

#[test]
fn recorded_vector() {
    // From cases.jsonl — UTF-8 "İstanbul" (9 bytes).
    assert_eq!(
        qoder_encode_body("İstanbul".as_bytes()),
        "#EFrJHgh%Gd^"
    );
}

#[test]
fn empty_input_yields_empty() {
    assert_eq!(qoder_encode_body(b""), "");
}

#[test]
fn output_length_matches_base64() {
    // Output length == base64 length == 4*ceil(n/3).
    for n in 0..20usize {
        let input = vec![b'x'; n];
        let out = qoder_encode_body(&input);
        assert_eq!(out.len(), 4 * n.div_ceil(3), "n={n}");
    }
}

#[test]
fn output_uses_only_custom_alphabet_and_dollar() {
    let custom: std::collections::HashSet<u8> = QODER_CUSTOM_ALPHABET.iter().copied().collect();
    // Force padding ('='→'$') with a 1-byte input.
    for input in [b"a".as_slice(), b"ab".as_slice(), b"abc".as_slice(), b"abcd".as_slice()] {
        for &b in qoder_encode_body(input).as_bytes() {
            assert!(custom.contains(&b) || b == b'$', "byte {b} for {input:?}");
        }
    }
}

#[test]
fn encoding_is_deterministic_and_sensitive() {
    assert_eq!(qoder_encode_body(b"hello"), qoder_encode_body(b"hello"));
    assert_ne!(qoder_encode_body(b"hello"), qoder_encode_body(b"world"));
    // Single-bit difference changes the output.
    assert_ne!(qoder_encode_body(b"\x00"), qoder_encode_body(b"\x01"));
}
