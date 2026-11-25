# RTK output-filter autodetect (`open-sse/rtk/autodetect.js`)

Status: **RUST_PASS** — `rust/rtk-autodetect` crate, N-API via `index.cjs`.

Source of truth: `js/9router/open-sse/rtk/autodetect.js` (119 lines) @
9Router baseline. Single export: `autoDetectFilter(text)` → filter fn|null.

## Contract

Picks which RTK output filter compresses a `tool_result`/tool-output blob.
Detection order (first match wins):

1. `git-log` — `/^[*|/\\ ]*commit [0-9a-f]{7,40}$/m`
2. `git-diff` — `/^diff --git /m` or `/^@@ /m`
3. `git-status` — `/^On branch |^nothing to commit|^Changes (not |to be )|^Untracked files:/m`,
   or `isMostlyPorcelain` (≥3 trimmed non-empty lines, ≥60% match
   `/^[ MADRCU?!][ MADRCU?!] \S/m`)
4. `build-output` — `/^(npm (warn|error|ERR!)|yarn (warn|error)|\s*Compiling\s+\S+|\s*Downloading\s+\S+|added \d+ package|\[ERROR\]|BUILD (SUCCESS|FAILED)|\s*Finished\s+|Successfully (installed|built)|ERROR:)/im`
   (checked BEFORE porcelain so cargo "Compiling" isn't misdetected)
5. `grep` — any of first 5 non-empty lines matches `file:num:content`
   (`indexOf(":")` twice, middle all ASCII digits)
6. `find` — ≥3 non-empty lines, ALL path-like (drive-letter `C:\`/`C:/`,
   no `:`, or starts `.`/`/`/contains `/`)
7. `tree` — contains `├──`, `└──`, or `│  ` (box glyphs)
8. `ls` — `/^total \d+$/m` or ≥3 lines matching `/^[-dlbcps][rwx-]{9}/m`
9. `search-list` — `^Result of search in '[^']*' \(total (\d+) files?\):`
10. `read-numbered` — ≥250 `\n`-lines AND ≥70% of first-100 non-empty
    lines match `/^\s*\d+\|/` (≥5 non-empty required)
11. `dedup-log` — ≥5 non-empty lines (fallback)
12. `smart-truncate` — `text.split("\n").length >= 250` on the ORIGINAL
    text (not the 1024-char head)
13. `null`

## JS semantics replicated

- `head = text.length > 1024 ? text.slice(0,1024) : text` in **UTF-16 code
  units** (may split a surrogate pair — units kept as `u16`).
- All regexes hand-rolled on UTF-16 units: `/m` `^`/`$` boundaries are every
  JS LineTerminator (`\n`, `\r`, ` `, ` `), each char a separate
  boundary so `\r\n` yields a phantom empty segment; `\s`/`\S`/`\d` use JS
  definitions (incl. `\uFEFF`, unicode spaces); `i` flag = ASCII fold +
  U+017F→s, U+212A→k.
- `head.split("\n")` splits ONLY on LF (`\r`/` `/` ` stay inside lines);
  regex `/m` segmentation uses all terminators — the two notions differ
  and are kept distinct (`regex_segments` vs `split_lf`).
- `countMatches` `/gm` on `[-dlbcps][rwx-]{9}` = count of matching line
  segments (max one match per boundary).
- Non-string `text`: `.length` reads prop/`NaN`; arrays slice to 1024;
  objects without callable `slice`/`split` throw V8-style
  `TypeError: text.slice is not a function` /
  `TypeError: head.split is not a function` (propagates — no fail-open
  here, unlike the injectors).
- `$utf16` marker strings handled as strings throughout.

## Bridge design

`autoDetectFilter` returns a function — the port exports
`autoDetectFilterName(text) → name|null` (the `FILTERS` constant string).
The JS adapter maps name→fn via a `BY_NAME` table keyed on `FILTERS`.
`index.cjs` additionally exposes `autoDetectFilter` returning named stub
functions purely so `rust-anything diff` reproduces the recorder's
`{$function: name}` encoding; error cases agree on "both threw" (messages
not part of the contract).

Stays JS: the 12 filter implementations (`rtk/filters/*` → `rtk-filters`
crate), `FILTERS`/`constants.js` values used by callers, RTK orchestration
(`rtk/index.js`, `applyFilter.js`, `autosize`/`pxpipe`/`headroom`).

## Verification

- Recorded diff: **461/461** cases (`record --count 0 --inputs`,
  `ok: {$function: name}` oracle; stale-fingerprint warning expected —
  JS source is now the adapter).
- Targeted parity: **60/60** (every filter branch + non-string throws).
- Fuzz parity (`fuzz-parity.mjs`): **4000/4000** random line-soup inputs
  incl. `\r\n`/`\u2028`/`\u2029` separators, >1024-window inputs, astral
  chars.
- Repo tests: `rtk.test.js`, `rtkFindWindows`, `rtkKiro`,
  `rtk-cursor-pretranslate` — **57 pass / 13 skipped (e2e)**, 0 fail.
- `cargo fmt`, `clippy --all-targets` clean.
