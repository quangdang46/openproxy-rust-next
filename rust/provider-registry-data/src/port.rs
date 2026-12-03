//! The Rust port of `open-sse/providers/registry/`.
//!
//! This unit is **pure data**: all 149 modules are `export default {…}`
//! literals (148 per-provider `RegistryEntry` objects plus `index.js`, which
//! default-exports the ordered array of entries imported by
//! `open-sse/providers/index.js`). `rust-anything bridge` refuses the unit
//! ("exports no functions"), so there is nothing to record or diff — the
//! entries stay JS-side (`js_only` in `rust-anything.json`) until the
//! consumer (`open-sse/providers/index.js` `PROVIDERS`/`PROVIDER_MODELS`
//! build, itself `js_only` in the `provider-registry` crate) is ported.
//!
//! Caveats for whoever ports the consumer — the "data" is not fully static:
//! - 15 files import constants/functions from outside the unit
//!   (`../shared.js`, `../../config/grokCli.js`, `../../services/nous.js`,
//!   `../../config/runtimeConfig.js`, `../models/helpers.js`). A naive JSON
//!   dump of the literals would diverge from the evaluated JS objects.
//! - `searxng.js` reads `SEARXNG_URL` from env via `envUrl()` — the value is
//!   machine-dependent.
//! - `codex.js` computes `models` through `withCodexReviewModels()` (already
//!   a Rust delegate in the `provider-models` crate).
//! - `deepseek/glm/kimi/minimax-cn/minimax/xiaomi-mimo/xiaomi-tokenplan`
//!   spread `CLAUDE_API_HEADERS`
//!   from `shared.js` into `transport.headers`.
//! - `claude.js`, `antigravity.js`, `grok-cli.js` interpolate version/URL
//!   constants into strings via template literals.
//! - 148 data files exist but `index.js` imports only 147 of them (several
//!   entries are intentionally not wired into the REGISTRY array).

#![forbid(unsafe_code)]
