# video-core-rs

Video provider config lookup and secret sanitization — real Rust port of
`open-sse/handlers/videoCore.js`.

## API

- `video_config(&str) -> Option<VideoConfig>` — the seven registry
  `videoConfig` entries (`grok-web`, `openrouter`, `vertex`, `xai`,
  `muse-web`, `veoaifree-web`, `uc-web`); `VideoConfig::to_value()`
  reproduces the JS object.
- `sanitize_text(&str, &SecretStrings) -> String` — global
  `Bearer\s+[A-Za-z0-9._~+/=-]{8,}` redaction plus literal replace-all of
  `accessToken`/`refreshToken`/`apiKey` values of 8+ characters.

`handleVideoProxyCore` (fetch/token refresh/`Response` IO) and
`VIDEO_ACTIONS` stay in JS — see `src/lib.rs` for the evidence and
documented divergences.

`src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything bridge,
compiled only with `--features napi-compat` for the JS→Rust transition.

## Verification

```sh
cargo test
cargo build --features napi-compat   # compat .node bridge
```

`tests/recorded.rs` replays the recorded corpus through the typed API;
`tests/unit.rs` covers the typed domain paths the corpus under-covers.
