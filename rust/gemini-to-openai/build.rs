fn main() {
    // napi-rs needs its linker setup only when the compat bridge is built.
    if std::env::var_os("CARGO_FEATURE_NAPI_COMPAT").is_some() {
        napi_build::setup();
    }
}
