# metadata — src/app/api/auth/saml/metadata/route.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/auth/saml/metadata/route.js` (sole export `GET` js_only) | behavioral-spec (api-auth area) | local | no (pending enable) | n/a | PARTIAL |

Notes: `GET` is a Next.js route handler — `getSettings` (SQLite) +
`generateSamlMetadata` + URL parsing; IO stays JS per `rust-anything.json`.
`port.rs` keeps stubs. Crate `rust/metadata`.
