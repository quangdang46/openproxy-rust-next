# Shadow verification sample — 2026-12

Side-by-side JS↔Rust verification (`rust-anything shadow`) run on a sample of
8 enabled crates, per the GOAL.md workflow. Date of run: 2026-12 (session
date; file name follows the requested convention).

## What `rust-anything shadow` does here

`rust-anything shadow <crate> -o <out>` **generates** a drop-in module
(`<name>.shadow.ts`) that imports both the JS original and the Rust N-API
build (`index.cjs` / `*.node`) and, in the default `RUST_ANYTHING_MODE=shadow`
mode, returns the original's result while comparing the Rust result and
counting mismatches in `shadowStats`. Modes: `old` (JS only), `shadow`
(default, compare), `new` (Rust only). It does **not** run anything itself —
verification requires loading the generated module and calling its exports.
No running app is needed; the module is standalone per crate.

## Method

1. `rust-anything shadow C:/Users/dang.tran/Documents/Projects/openproxy-rust-next/rust/<crate>`
   for each crate, output redirected to
   `docs/migration/shadow-sample/out/<crate>.shadow.ts` so **no crate was
   modified** (default would write `<crate>/shadow/<name>.shadow.ts`).
2. Replayed every recorded case's `args` from `rust/<crate>/cases.jsonl`
   through the shadow module via `docs/migration/shadow-sample/run-shadow-jiti.mjs`.
   - Plain `node` cannot load the modules: 9router sources use extensionless
     ESM imports and the `@/*` jsconfig alias (Node 24 removed
     `--experimental-specifier-resolution`). The driver uses `jiti` 2.7.0 from
     `js/9router/node_modules` with aliases `@ -> js/9router/src` and
     `open-sse -> js/9router/open-sse`.
   - `shadowCalls > 0` proves the Rust `.node` binding loaded (otherwise
     `call()` short-circuits to legacy-only and `shadowStats.calls` stays 0).

## Results

| Crate | Unit | Cases | Shadow comparisons | JS threw (not comparable) | Mismatches | Result |
|---|---|---|---|---|---|---|
| i18n | `src/i18n/` | 96 | 96 | 0 | 0 | PASS |
| shared-utils | `src/shared/utils/` | 2296 | 2014 | 282 | 0 | PASS |
| tag-blocks | `open-sse/utils/tagBlocks.js` | 220 | 3 | 217 | 0 | PASS (low coverage — see caveat) |
| proxy-fetch | `open-sse/utils/proxyFetch.js` | 27 | 27 | 0 | 0 | PASS |
| network-lib | `src/lib/network/` | 74 | 51 | 23 | 0 | PASS |
| translator-formats | `open-sse/translator/formats.js` | 88 | 29 | 59 | 0 | PASS |
| count-tokens | `src/app/api/v1/messages/count_tokens/` | 11 | 10 | 1 | 0 | PASS |
| oauth-constants | `src/lib/oauth/constants/` | 30 | 5 | 25 | 0 | PASS |

**All 8 crates: shadow generation succeeded (exit 0) and every executed
side-by-side comparison matched — 0 mismatches total (2,235 comparisons).**

## Caveats

- **Error cases are not shadow-verifiable.** In `shadow` mode the JS original
  runs first and its throw propagates before the Rust side is invoked, so
  cases whose recorded expectation is a thrown error contribute 0 comparisons
  (`legacyThrew` column). This is inherent to the shadow design, not a failure;
  those paths are covered by `diff`/`gate` instead. It is why tag-blocks,
  translator-formats and oauth-constants show few comparisons despite many
  cases.
- `network-lib`'s legacy import chain opened the app's SQLite DB
  (`[DB] Driver: node:sqlite … db/data.sqlite`) as an import side effect —
  read-only in practice, but shadow runs do touch `~/.9router` state for units
  whose legacy modules self-initialize.
- Generated artifacts kept for review: `docs/migration/shadow-sample/out/*.shadow.ts`
  and drivers `run-shadow.mjs` (plain node, fails on extensionless/alias
  imports) / `run-shadow-jiti.mjs` (working).
- `shadow` is per-crate; there is no app-level shadow. Crates whose units are
  `js_only` (e.g. i18n's `translate`/`getCurrentLocale`) re-export the JS
  original unchanged — expected, documented in each `rust-anything.json`.

## Commands run

```sh
rust-anything shadow <abs crate dir> -o docs/migration/shadow-sample/out/<crate>.shadow.ts
node docs/migration/shadow-sample/run-shadow-jiti.mjs <abs .shadow.ts> <abs cases.jsonl>
```

No crates were modified; no commits made.
