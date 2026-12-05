# web-login-config

Real Rust port of 9router `open-sse/services/webLoginConfig.js` (the six
provider login-capture configs, `getWebLoginConfig`, `listWebLoginProviders`).
Source: `js/9router/open-sse/services/webLoginConfig.js:10-86`; behavioral
notes: `docs/migration/incoming/web-login-config.md`,
`docs/design/web-login-service.md`.

## Real API (default build)

```rust
use web_login_config::{get_web_login_config, list_web_login_providers};

assert_eq!(list_web_login_providers()[0], "grok-web");
let cfg = get_web_login_config(Some("gemini-web")).unwrap();
assert_eq!(cfg.cookie_domain, ".google.com");
```

- `WebLoginConfig { login_url, cookie_domain, token_sources, credential_from,
  validate_token }` and `TokenSource { kind, name, optional, validate_cookie }`
  are typed with `&'static str` leaves; `to_value()` reproduces the JS object
  (including the `$function` markers for the two JS-side validators).
- `get_web_login_config(Option<&str>)` — `None` models JS `undefined`; own
  keys hit the catalog. `get_web_login_config_value(Option<&Value>)` adds the
  recorded `Object.prototype` member reads (`constructor` → `{"$function":
  "Object"}`, `__proto__` → `{}`, …) for oracle replay.
- `list_web_login_providers() -> Vec<&'static str>` in `Object.keys` order.

Non-string JS argument coercions, the executable validator functions, and
prototype members outside the recorded `Object.prototype` set are deliberate
divergences (documented in `src/lib.rs` and §6a of
`docs/migration/real-crate-migration.md`). They remain available through the
`napi-compat` bridge during the JS transition.

## Tests

```sh
cargo test                              # typed unit + 57-case recorded replay
cargo build --features napi-compat      # rebuild web_login_config.node for index.cjs
```

`cases.jsonl` (57 cases) is the recorded JS oracle; `inputs-extra.jsonl` and
`recorded-from.json` are its recording metadata. `napi-compat` gates
`src/{js,utf16,wire,port,napi}.rs` and `index.cjs` — delete them with the
feature once the JS wrapper is retired.
