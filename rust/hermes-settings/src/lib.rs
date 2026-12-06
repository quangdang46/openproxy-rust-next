//! Hermes settings YAML helpers — real-Rust port, migrated off the
//! rust-anything JS-semantics scaffold. Typed API delegates to the
//! graduated `port::` implementation; `src/wire.rs` + `src/napi.rs`
//! stay behind the non-default `napi-compat` feature. `js-bridge`
//! is a plain dependency.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! 1718-case corpus (807 recorded JS throws); `tests/unit.rs` pins
//! corpus-derived expectations.

pub mod js;
pub mod port;
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub mod wire;
#[cfg(feature = "napi-compat")]
mod napi;

use serde_json::Value;

/// `get_hermes_root` — delegates to graduated `port::`.
pub fn get_hermes_root(a0: &Value) -> Result<Value, String> {
    port::get_hermes_root(a0.clone())
}

/// `get_profiles_root` — delegates to graduated `port::`.
pub fn get_profiles_root(a0: &Value) -> Result<Value, String> {
    port::get_profiles_root(a0.clone())
}

/// `is_valid_profile_name` — delegates to graduated `port::`.
pub fn is_valid_profile_name(a0: &Value) -> Result<Value, String> {
    port::is_valid_profile_name(a0.clone())
}

/// `resolve_hermes_home` — delegates to graduated `port::`.
pub fn resolve_hermes_home(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::resolve_hermes_home(a0.clone(), a1.clone())
}

/// `aux_role_re` — delegates to graduated `port::`.
pub fn aux_role_re(a0: &Value) -> Result<Value, String> {
    port::aux_role_re(a0.clone())
}

/// `build_model_block` — delegates to graduated `port::`.
pub fn build_model_block(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::build_model_block(a0.clone(), a1.clone())
}

/// `build_delegation_block` — delegates to graduated `port::`.
pub fn build_delegation_block(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::build_delegation_block(a0.clone(), a1.clone())
}

/// `build_aux_role_block` — delegates to graduated `port::`.
pub fn build_aux_role_block(a0: &Value, a1: &Value, a2: &Value) -> Result<Value, String> {
    port::build_aux_role_block(a0.clone(), a1.clone(), a2.clone())
}

/// `parse_model_block` — delegates to graduated `port::`.
pub fn parse_model_block(a0: &Value) -> Result<Value, String> {
    port::parse_model_block(a0.clone())
}

/// `upsert_model_block` — delegates to graduated `port::`.
pub fn upsert_model_block(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::upsert_model_block(a0.clone(), a1.clone())
}

/// `upsert_delegation_block` — delegates to graduated `port::`.
pub fn upsert_delegation_block(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::upsert_delegation_block(a0.clone(), a1.clone())
}

/// `remove_delegation_block` — delegates to graduated `port::`.
pub fn remove_delegation_block(a0: &Value) -> Result<Value, String> {
    port::remove_delegation_block(a0.clone())
}

/// `upsert_aux_role` — delegates to graduated `port::`.
pub fn upsert_aux_role(a0: &Value, a1: &Value, a2: &Value) -> Result<Value, String> {
    port::upsert_aux_role(a0.clone(), a1.clone(), a2.clone())
}

/// `remove_aux_role` — delegates to graduated `port::`.
pub fn remove_aux_role(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::remove_aux_role(a0.clone(), a1.clone())
}

/// `parse_aux_roles` — delegates to graduated `port::`.
pub fn parse_aux_roles(a0: &Value) -> Result<Value, String> {
    port::parse_aux_roles(a0.clone())
}

/// `parse_delegation_block` — delegates to graduated `port::`.
pub fn parse_delegation_block(a0: &Value) -> Result<Value, String> {
    port::parse_delegation_block(a0.clone())
}

/// `remove_model_block` — delegates to graduated `port::`.
pub fn remove_model_block(a0: &Value) -> Result<Value, String> {
    port::remove_model_block(a0.clone())
}

/// `upsert_env_var` — delegates to graduated `port::`.
pub fn upsert_env_var(a0: &Value, a1: &Value, a2: &Value) -> Result<Value, String> {
    port::upsert_env_var(a0.clone(), a1.clone(), a2.clone())
}

/// `remove_env_var` — delegates to graduated `port::`.
pub fn remove_env_var(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::remove_env_var(a0.clone(), a1.clone())
}

/// `has9_router_config` — delegates to graduated `port::`.
pub fn has9_router_config(a0: &Value) -> Result<Value, String> {
    port::has9_router_config(a0.clone())
}

/// `is_custom_block` — delegates to graduated `port::`.
pub fn is_custom_block(a0: &Value) -> Result<Value, String> {
    port::is_custom_block(a0.clone())
}

/// `parse_stt_block` — delegates to graduated `port::`.
pub fn parse_stt_block(a0: &Value) -> Result<Value, String> {
    port::parse_stt_block(a0.clone())
}

/// `is9_router_stt` — delegates to graduated `port::`.
pub fn is9_router_stt(a0: &Value) -> Result<Value, String> {
    port::is9_router_stt(a0.clone())
}

/// `build_stt_block` — delegates to graduated `port::`.
pub fn build_stt_block(a0: &Value, a1: &Value) -> Result<Value, String> {
    port::build_stt_block(a0.clone(), a1.clone())
}

/// `upsert_stt9_router` — delegates to graduated `port::`.
pub fn upsert_stt9_router(a0: &Value, a1: &Value, a2: &Value) -> Result<Value, String> {
    port::upsert_stt9_router(a0.clone(), a1.clone(), a2.clone())
}

/// `remove_stt9_router` — delegates to graduated `port::`.
pub fn remove_stt9_router(a0: &Value) -> Result<Value, String> {
    port::remove_stt9_router(a0.clone())
}
