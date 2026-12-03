# executors-browser-check — open-sse/executors/browserExecutableCheck.js

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/browserExecutableCheck.js` (`isMissingBrowserExecutable`, `isMissingDisplay` ported; `resolveSystemChromeExecutable`, `launchChromiumWithFallback` js_only) | behavioral-spec — executors area | local | no (pending enable) | diff 24/24 (18 threw, re-recorded), gate pass after `#![allow(non_snake_case)]` for camelCase crate name | RUST_PASS |

Notes: Both ported exports are pure message classifiers over
`unknown` input (regex/substring matching on error text). js_only:
`resolveSystemChromeExecutable` reads `process.env`/fs (recording would
hold this machine's values); `launchChromiumWithFallback` does a
Playwright launch + `console.warn` (side effects, not return values).
Gate initially failed clippy on the bridge-generated camelCase crate
name `executors_browserExecutableCheck`; fixed with a crate-level
`#![allow(non_snake_case)]` in `src/lib.rs` (renaming would break the
`.node` filename `index.cjs` requires). All other gate items pass,
behavior 24/24.
