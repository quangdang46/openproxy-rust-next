# `open-sse/executors/deepseek-web/stream-format.js` — DeepSeek stream content/citation formatting

Source: `js/9router/open-sse/executors/deepseek-web/stream-format.js` (35 lines,
5 function exports).
Port: `rust/deepseek-stream-format` (`deepseek-stream-format-rs` N-API crate).
Adapter: `stream-format.js` delegates all five functions.

Consumer: `open-sse/executors/deepseek-web.js` (thinking/search model
detection, FINISHED/SEARCH token cleanup, citation remapping, search-result
footnote emission).

## Exports

| Export | Behavior | Status |
|---|---|---|
| `isThinkingModel(model)` | `model.toLowerCase()` then `includes("think"\|"r1"\|"reason")`. Non-string → TypeError. | **Ported** |
| `isSearchModel(model)` | same with `"search"\|"fold"`. | **Ported** |
| `cleanDeepSeekToken(text)` | `.replace(/FINISHED/g,"")` then `.replace(/^(SEARCH\|WEB_SEARCH\|SEARCHING)\s*/i,"")`. | **Ported** |
| `formatStreamContent(raw, model)` | clean token first (its TypeError precedes model's), then if search model: `search-silent` → strip `[citation:N]`, else → `[N]`; non-search → cleaned text. | **Ported** |
| `appendSearchCitations(searchResults, model)` | `length===0` or `search-silent` model → `""`; else `.filter(r=>r.cite_index)` → stable `.sort` by `(cite_index||0)` diff (NaN→+0) → `.map` `` `[${ci}]: [${title}](${url})` `` → `.join("\n")`. | **Ported** |

## Bridge conventions

- **Method-call errors preserved**: `model.toLowerCase()`,
  `text.replace`, `searchResults.filter` throw the same TypeErrors V8
  produces (`x.y is not a function` / `Cannot read properties of
  null/undefined (reading '...')`), including evaluation ORDER
  (`cleanDeepSeekToken(raw)` before `isSearchModel(model)`).
- **Regex quirks replicated by hand**:
  - `/FINISHED/g` literal case-sensitive removal.
  - `/^(SEARCH|WEB_SEARCH|SEARCHING)\s*/i` — ORDERED alternation:
    `SEARCH` wins over `SEARCHING` ("SEARCHING" → "ING"), `WEB_SEARCH`
    second; ASCII case-fold; JS `\s` set.
  - `/\[citation:(\d+)\]/g` — literal `[citation:` + ASCII digits + `]`.
- **Template ToString**: numbers via `number_to_string`, arrays join(",")
  recursively (nullish → ""), `Buffer`→UTF-8 decode, `Uint8Array`→
  coerced-byte join(","), objects → "[object Object]", missing members →
  "undefined".
- String returns go through `utf16_string` (plain String when valid,
  `$utf16` marker for lone surrogates).

## Bugs caught by parity/fuzz

- `strip_prefix` alternation order/case-fold (first parity run: prefix
  never stripped — compared folded input to uppercase alternates).
- `Buffer`/`Uint8Array` inside template literals stringify as UTF-8 /
  byte-join, not "[object Object]" (4 fuzz finds).

## Verification

- `rust-anything diff`: **1387/1387** recorded cases (402 throws).
- `parity-manual.mjs`: **1377/1377** — model/text/searchResults pools.
- `fuzz-parity.mjs`: **72,049/72,049** seeded random structures.
- `deepseek-web.js` (sole consumer) imports cleanly; no dedicated unit
  suite exists for this browser-driven executor.
- Crate: fmt/clippy/test clean.

## Known divergences

- Regex `/i` folding covers ASCII only — JS simple case folding also maps
  `ſ`→s, `K`→k etc. (unreachable in practice for these keywords).
- `$date`/Map/Set receivers inside template literals approximate
  "[object Object]"/join semantics (not JSON-typical inputs here).
- Boxed primitives can't cross the JSON wire (same limitation as all
  crates).
