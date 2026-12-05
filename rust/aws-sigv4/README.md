# awssigv4-rs

AWS Signature Version 4 request signing — real Rust port of
`open-sse/utils/awsSigv4.js`.

## API

- `escape_uri(&str) -> String` — RFC 3986 percent-encoding with the AWS
  unreserved set.
- `sign_aws_request(&SignRequest) -> Result<SignedHeaders, SignError>` —
  typed credentials, signing time, body and header values; minimal WHATWG
  URL parsing, query-string refusal, double-encode path, and the SigV4
  HMAC chain.

`src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything bridge,
compiled only with `--features napi-compat` for the JS→Rust transition.

## Verification

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo build --features napi-compat
```

`tests/recorded.rs` replays the recorded corpus through the typed API;
`tests/unit.rs` covers the aws4-pinned vectors and edge cases. See
`src/lib.rs` for documented divergences from the JS coercions.
