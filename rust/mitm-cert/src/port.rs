//! The Rust port of `src/mitm/cert/`.
//!
//! All exports stay JS-side (`js_only` in rust-anything.json): the unit is
//! a CommonJS MITM certificate manager where every export touches the
//! filesystem (`fs.existsSync`/`readFileSync`/`writeFileSync` under
//! `MITM_DIR`), `node-forge` key/cert objects that cannot cross the JSON
//! wire, `crypto`/`Math.random`/`Date.now` entropy, and `child_process`
//! (`security`, `certutil`, `execWithPassword`). There is no portable
//! pure surface. The bindings below exist only so the generated `lib.rs`
//! compiles; they are never reached because `index.cjs` re-exports the JS
//! originals for js_only exports at enable time.

#![forbid(unsafe_code)]






/// Port of `generateCert` (`src/mitm/cert/generate.js:10`).
pub fn generate_cert() -> Result<serde_json::Value, String> {
    unimplemented!("port `generateCert` from src/mitm/cert/generate.js")
}
/// Port of `checkCertInstalled` (`src/mitm/cert/install.js:42`).
pub async fn check_cert_installed(
    cert_path: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = &cert_path;
    unimplemented!("port `checkCertInstalled` from src/mitm/cert/install.js")
}
/// Port of `loadRootCA` (`src/mitm/cert/rootCA.js:98`).
pub fn load_root_ca() -> Result<serde_json::Value, String> {
    unimplemented!("port `loadRootCA` from src/mitm/cert/rootCA.js")
}
/// Port of `generateLeafCert` (`src/mitm/cert/rootCA.js:115`).
pub fn generate_leaf_cert(
    domain: serde_json::Value,
    root_ca: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let _ = (&domain, &root_ca);
    unimplemented!("port `generateLeafCert` from src/mitm/cert/rootCA.js")
}
/// Port of `isCertExpired` (`src/mitm/cert/rootCA.js:12`).
pub fn is_cert_expired(cert_path: serde_json::Value) -> Result<serde_json::Value, String> {
    let _ = &cert_path;
    unimplemented!("port `isCertExpired` from src/mitm/cert/rootCA.js")
}
