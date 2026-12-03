# gitbook-constants — gitbook/constants/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `gitbook/constants/` (`t`, `getNavigation`, `isValidLang`, `getLanguage`) | n/a (docs constants; no behavioral-spec entry) | local | no (pending enable) | diff 124/124, gate pass | RUST_PASS |

Notes: 124 cases recorded (100% line coverage of both files). All 4 function
exports ported; const exports (`LANGUAGES`, `LANG_CODES`, `DEFAULT_LANG`,
`DOCS_CONFIG`, `NAV_STRUCTURE`, `TRANSLATIONS`) are data, embedded in port.rs.
`gitbook/` is a separate package (`9router-docs`, own next app) — `record`
resolved `./languages` fine. Recorded inputs are all edge values (no real
lang codes), so the translation tables are verified by inspection against
`gitbook/constants/docsConfig.js:59-214` and `languages.js:3-11`, not by
diff; `t`/`getNavigation` fallback semantics (`?.`, `||`, ToPropertyKey,
truthiness) are implemented per JS rules. Unit is small and pure — `enable`
is safe later if the docs app ever consumes the crate.
