//! Hand-written typed tests: CRC32 check value, frame layout, JS
//! `Object.entries`/`String()`/`JSON.stringify` coercions.

use awseventstream_rs::{EncodeError, crc32, encode_event_frame};
use serde_json::{Value, json};

#[test]
fn crc32_check_value() {
    // The canonical CRC-32 check string (ISO 3309): "123456789" → 0xCBF43926.
    assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(b""), 0);
    assert_eq!(crc32(&[0, 1, 2, 3]), crc32(&[0, 1, 2, 3]));
}

/// Parse a frame back into (headers_len, headers_bytes, payload_bytes).
fn split_frame(frame: &[u8]) -> (u32, &[u8], &[u8]) {
    let total = u32::from_be_bytes(frame[0..4].try_into().unwrap());
    let hlen = u32::from_be_bytes(frame[4..8].try_into().unwrap());
    assert_eq!(total as usize, frame.len());
    let headers = &frame[12..12 + hlen as usize];
    let payload = &frame[12 + hlen as usize..frame.len() - 4];
    // CRCs verify.
    let prelude = u32::from_be_bytes(frame[8..12].try_into().unwrap());
    assert_eq!(prelude, crc32(&frame[0..8]));
    let msg = u32::from_be_bytes(frame[frame.len() - 4..].try_into().unwrap());
    assert_eq!(msg, crc32(&frame[..frame.len() - 4]));
    (hlen, headers, payload)
}

#[test]
fn empty_frame() {
    let frame = encode_event_frame(None, None).unwrap();
    let (hlen, headers, payload) = split_frame(&frame);
    assert_eq!(hlen, 0);
    assert!(headers.is_empty() && payload.is_empty());
    assert_eq!(frame.len(), 16);
}

#[test]
fn string_header_and_json_payload() {
    let frame = encode_event_frame(
        Some(&json!({"message-type": "event", "n": 42})),
        Some(&json!({"a": [1, "x", null], "b": 1e21})),
    )
    .unwrap();
    let (_hlen, headers, payload) = split_frame(&frame);
    // headers: "n" sorts before "message-type"? "message-type" < "n" —
    // neither is an array index, so insertion order is kept.
    let h = std::str::from_utf8(headers).unwrap();
    assert!(h.contains("message-type"));
    assert!(h.contains("event"));
    // payload is JSON.stringify with V8 number formatting: 1e21 → "1e+21".
    let p = std::str::from_utf8(payload).unwrap();
    assert_eq!(p, r#"{"a":[1,"x",null],"b":1e+21}"#);
}

#[test]
fn integer_keys_sort_first() {
    // JS Object.entries/JSON.stringify order: "2","10","1","z" → 1,2,10,z.
    let frame = encode_event_frame(
        Some(&json!({"z": "last", "10": "ten", "2": "two", "1": "one"})),
        None,
    )
    .unwrap();
    let (_, headers, _) = split_frame(&frame);
    // Parse the header chunks: [nameLen u8][name][type=7][vlen u16][value].
    let mut names = Vec::new();
    let mut i = 0usize;
    while i < headers.len() {
        let nl = headers[i] as usize;
        names.push(String::from_utf8_lossy(&headers[i + 1..i + 1 + nl]).into_owned());
        i += 1
            + nl
            + 1
            + 2
            + u16::from_be_bytes([headers[i + 1 + nl + 1], headers[i + 1 + nl + 2]]) as usize;
    }
    assert_eq!(names, ["1", "2", "10", "z"]);
}

#[test]
fn header_value_string_coercion() {
    // Non-string header values go through JS String(v): true→"true",
    // null→"null", [1,null,2]→"1,,2", {}→"[object Object]".
    let frame = encode_event_frame(
        Some(&json!({"a": true, "b": null, "c": [1, null, 2], "d": {"x": 1}})),
        None,
    )
    .unwrap();
    let (_, headers, _) = split_frame(&frame);
    let h = String::from_utf8_lossy(headers);
    for want in ["true", "null", "1,,2", "[object Object]"] {
        assert!(h.contains(want), "missing {want:?} in {h:?}");
    }
}

#[test]
fn non_object_headers() {
    // String headers index UTF-16 code units; bool/number → no headers.
    let frame = encode_event_frame(Some(&json!("ab")), None).unwrap();
    let (_, headers, _) = split_frame(&frame);
    // Two entries "0"→"a", "1"→"b": 1+1+1+2+1 = 6 bytes each.
    assert_eq!(headers.len(), 12);

    let frame = encode_event_frame(Some(&json!(true)), None).unwrap();
    let (hlen, _, _) = split_frame(&frame);
    assert_eq!(hlen, 0);
}

#[test]
fn null_headers_is_type_error() {
    let err = encode_event_frame(Some(&Value::Null), None).unwrap_err();
    assert_eq!(err, EncodeError::NullHeaders);
    assert_eq!(
        err.to_string(),
        "Cannot convert undefined or null to object"
    );
}

#[test]
fn payload_null_undefined_empty() {
    for p in [None, Some(Value::Null), Some(json!({"$undefined": true}))] {
        let frame = encode_event_frame(None, p.as_ref()).unwrap();
        let (_, _, payload) = split_frame(&frame);
        assert!(payload.is_empty());
    }
}

#[test]
fn payload_string_and_scalar() {
    // JSON.stringify("x") → "\"x\"" (quoted); numbers use V8 format.
    let frame = encode_event_frame(None, Some(&json!("x"))).unwrap();
    let (_, _, payload) = split_frame(&frame);
    assert_eq!(payload, br#""x""#);

    let frame = encode_event_frame(None, Some(&json!(-0.0))).unwrap();
    let (_, _, payload) = split_frame(&frame);
    assert_eq!(payload, b"0"); // JSON.stringify(-0) === "0"

    let frame = encode_event_frame(None, Some(&json!(0.1))).unwrap();
    let (_, _, payload) = split_frame(&frame);
    assert_eq!(payload, b"0.1");
}

#[test]
fn payload_undefined_members_dropped() {
    // {"a": undefined, "b": [undefined, 1]} → {"b":[null,1]}
    let frame = encode_event_frame(
        None,
        Some(&json!({"a": {"$undefined": true}, "b": [{"$undefined": true}, 1]})),
    )
    .unwrap();
    let (_, _, payload) = split_frame(&frame);
    assert_eq!(payload, br#"{"b":[null,1]}"#);
}
