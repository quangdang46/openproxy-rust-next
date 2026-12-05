//! Re-export of the shared `utf16` helpers from the `js-bridge` crate.
//! `crate::utf16::foo` call sites are unchanged; the implementation lives in
//! `rust/js-bridge` (see its README for the migration pattern).

#![forbid(unsafe_code)]

pub use js_bridge::utf16::*;
