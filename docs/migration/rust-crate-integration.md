# Track C — rust/* crates → reference/openproxy integration

Status: **path-dep mechanics PROVEN** (smoke test, not committed).

## Smoke test result (2026-… session)

`usagetracking-rs` added as `[dev-dependencies]` path dep
(`../../rust/usage-tracking`) in `reference/openproxy`; a test calling
`usagetracking_rs::port::normalize_usage(serde_json::Value)` compiled and
passed (`cargo test --test rust_port_smoke`: 1/1).

What this proves:

- edition-2024 / rust-version-1.97 crates link fine into the edition-2021
  workspace (rustc 1.100).
- Unconditional `napi`/`napi-derive` deps compile as ordinary deps — they
  add build time but no link problems.
- `pub mod port` `Value -> Result<Value, String>` functions are directly
  callable from openproxy code; `js-bridge` shared crate resolves via
  relative path.
- `js.rs`/`utf16.rs`/`wire.rs`/`lib.rs` napi surface is dead weight for
  rlib consumers but harmless.

## Caveats for real integration

1. **Cross-repo path is fragile.** `reference/openproxy` cannot depend on
   `../../rust/*` in any shared/CI context. Options: vendor the needed
   crates into openproxy (copy `rust/<crate>` + `rust/js-bridge`), or a
   git subtree/submodule. Decide per crate before wiring.
2. **Wire marker objects.** Port fns speak the rust-anything wire value
   domain: `{"$undefined":…}`, `{"$utf16":[…]}`, `{"$num":…}`, `{"$date":…}`,
   `{"$bigint":…}`, `{"$bytes":…}`, `{"$buffer":…}`, `{"$map":…}`,
   `{"$set":…}`. Callers must encode JS-side exotic values into markers
   before calling `port::*` and decode results — same codec as
   `index.cjs`/`wire.rs`. For pure-JSON payloads plain `serde_json::Value`
   passes through unchanged.
3. **No JS adapter needed in Rust.** Unlike the 9router side (N-API), the
   openproxy side calls `port::*` directly — no `.node`, no entropy arg
   plumbing beyond what each fn signature declares.
4. **Nondeterminism.** Functions with `Date.now()`/`Math.random`/crypto
   entropy take a trailing `entropy` arg — openproxy must supply it.
5. **Object identity / cycles.** Rust `Value` is a tree — JS object
   identity, shared refs, cycles, functions, class instances cannot cross.
   Same limitation class as the N-API wire.

## Recommended order (from integration-map subagent)

1. **qoder-cosy** — highest divergence risk (openproxy re-implemented COSY
   crypto by hand; the ported crate is the recorded oracle).
2. **translator-concerns** — 6867-case oracle, ~40 fns.
3. **rtk-filters + autodetect + system-inject**.
4. **cursor codec crates** (cursor-protobuf, cursor-checksum).
5. **usage-tracking** — smoke-tested; lowest risk, good first real wire.

Strategy per crate: add as dependency → shadow/diff openproxy's hand-port
against `port::*` on recorded cases → replace only where behavior matches
or the port is provably more faithful.
