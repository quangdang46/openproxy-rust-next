//! The Rust port of `cli/src/cli/menus/` — every export is `js_only`.
//!
//! All five exports are interactive TUI menu loops (`showApiKeysMenu`,
//! `showCliToolsMenu`, `showCombosMenu`, `showProvidersMenu`,
//! `showSettingsMenu`) — stdin prompts (`utils/input`), ANSI rendering, API
//! client calls and `process.exit` paths. There is no pure, recordable
//! surface; they are marked `js_only` in `rust-anything.json` and stay in
//! JavaScript. The stubs exist so the generated bindings compile.

#![forbid(unsafe_code)]

/// Port of `showApiKeysMenu` (`cli/src/cli/menus/apiKeys.js:200`).
pub async fn show_api_keys_menu(
    port: f64,
    breadcrumb: Option<Vec<String>>,
) -> Result<serde_json::Value, String> {
    let _ = (&port, &breadcrumb);
    unimplemented!("port `showApiKeysMenu` from cli/src/cli/menus/apiKeys.js")
}

/// Port of `showCliToolsMenu` (`cli/src/cli/menus/cliTools.js:682`).
pub async fn show_cli_tools_menu(
    port: f64,
    breadcrumb: Option<Vec<String>>,
) -> Result<serde_json::Value, String> {
    let _ = (&port, &breadcrumb);
    unimplemented!("port `showCliToolsMenu` from cli/src/cli/menus/cliTools.js")
}

/// Port of `showCombosMenu` (`cli/src/cli/menus/combos.js:120`).
pub async fn show_combos_menu(
    breadcrumb: Option<Vec<String>>,
) -> Result<serde_json::Value, String> {
    let _ = &breadcrumb;
    unimplemented!("port `showCombosMenu` from cli/src/cli/menus/combos.js")
}

/// Port of `showProvidersMenu` (`cli/src/cli/menus/providers.js:191`).
pub async fn show_providers_menu(
    breadcrumb: Option<Vec<String>>,
) -> Result<serde_json::Value, String> {
    let _ = &breadcrumb;
    unimplemented!("port `showProvidersMenu` from cli/src/cli/menus/providers.js")
}

/// Port of `showSettingsMenu` (`cli/src/cli/menus/settings.js:22`).
pub async fn show_settings_menu(
    breadcrumb: Option<Vec<String>>,
) -> Result<serde_json::Value, String> {
    let _ = &breadcrumb;
    unimplemented!("port `showSettingsMenu` from cli/src/cli/menus/settings.js")
}
