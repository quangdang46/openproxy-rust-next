# `open-sse/services/combo.js` — combo helpers (pure slice)

Source: `js/9router/open-sse/services/combo.js` (~900 lines, 8 own exports +
4 re-exports from `systemoneRouter.js`).
Port: `rust/combo-utils` (`combo_utils_rs` N-API crate).
Adapter: `combo.js` delegates the 3 pure sync exports via `callRust`;
`reorderByCapabilities` (needs `getCapabilitiesForModel`), `getRotatedModels` /
`resetComboRotation` (module-level rotation `Map` + `Date.now`), `handleComboChat`
and `handleFusionChat` (async orchestration, streams, `Response` objects) stay
JS-side. The `systemoneRouter` re-exports are untouched.

Consumers: `src/sse/handlers/chat.js` (combo expansion + per-model dispatch),
`open-sse/handlers/chatCore.js`, dashboard combo pages, and the combo test
suite (`tests/unit/combo-*.test.js`).

## Ported exports

### `detectRequiredCapabilities(body)` → `Set<string>`

Scans the **trailing user turn** only — walks `messages`, then `input`, then
`contents` (`contents || request?.contents`) in that priority order; within the
chosen array, finds the last `assistant`/`model` boundary and scans every item
after it (if none, the whole array). Each scanned item is checked for:

- `m.images` array non-empty → `vision`
- `experimental_attachments || attachments` (first truthy) array → per-element
  `contentType`/`content_type`/`mediaType`/`media_type`/`mimeType`/`mime_type`
  mime → capability
- `content` string containing `data:<mime>;…`/`data:<mime>,…` → mime capability;
  `data:;` / `data:,` (empty mime) → `pdf` fallback
- `content` array of blocks: `type`-driven (`image*`/`input_image` → vision,
  `file`/`input_file`/`document` → pdf-ish, audio/video types → respective
  caps) plus per-block `source`/`file`/`inlineData`/`fileData`/`image_url`/
  `audio_url`/`input_audio` mime extraction. Non-string truthy `media_type`
  short-circuits mime inference (e.g. `media_type: 5` → `addByMime(5)` no-ops,
  and the `else → pdf` fallback is skipped because `fmime` is truthy).

Mime → capability mapping: `image/` → `vision`, `audio/` → `audioInput`,
`video/` → `videoInput`, `application/pdf` (or unmatched non-image/audio/video
in file contexts) → `pdf`.

Return crosses the wire as a sorted array; `index.cjs` rebuilds a real `Set`
(iteration order = insertion order of first add — caps are added in scan
order, so parity harness compares sorted sets).

### `getComboModelsFromData(modelStr, combosData)` → `models[] | null`

- `modelStr.includes("/")` → `null` (provider/model form is never a combo).
  Non-string `modelStr` throws the V8 `TypeError` text
  (`modelStr.includes is not a function`).
- `combosData` array → use directly; else `combosData?.combos || []`.
- `.find(c => c?.name === modelStr)` → return `combo.models` when
  `Array.isArray && length > 0`, else `null`.

### `isZeroContentResponse(data)` → `boolean`

- `!data || typeof !== "object"` → `false`.
- OpenAI `choices` array: empty → `true`; `choices[0]` missing → `true`;
  `msg = choice.message || choice.delta`; content present iff string with
  `trim().length > 0` or non-empty array; tool calls iff
  `Array.isArray(msg?.tool_calls) && length>0` or truthy `function_call`;
  reasoning iff string `reasoning_content` with non-blank trim. Returns `true`
  when none present AND (`finish_reason` not in
  `stop|length|tool_calls|function_call` OR is `in_progress`/`incomplete`).
- Anthropic `content` array: `hasContent` = any block `type==="text"` with
  non-blank `text` or `type==="tool_use"`; returns `true` when no content AND
  (`stop_reason` falsy or `in_progress`/`incomplete`).

## Fidelity notes / wire limitations

- `detectRequiredCapabilities` returns a real `Set` in JS (adapter rebuilds);
  Set identity/dedup of objects can't cross JSON — documented in
  `parity-manual.mjs`.
- Lone-surrogate *string values* cross via `$utf16`; lone-surrogate object
  *keys* are skipped by the encoder (unreachable from JSON request bodies).
- Custom `toString`/`Symbol.toPrimitive` objects can't cross the wire —
  real callers pass JSON-parsed bodies.
- Exact V8 error strings reproduced for non-iterable `for..of`, missing
  `.includes`, primitive property access, etc. (see `port.rs` +
  `parity-manual.mjs`).

## Verification

- `rust-anything diff`: **7818/7818** recorded cases (1163 throws).
- `parity-manual.mjs`: **914/914** curated cases (original module vs port).
- `fuzz-parity.mjs`: **18000/18000** random JSON-ish bodies/responses/args.
- Consumer tests: `combo-smart-router` 19/19; full combo suite 152/155 —
  the 3 failures (`combo-autoswitch` ×2, `combo-credit-fallback` ×1) are
  **pre-existing** (identical with the original module restored).
- `cargo fmt` / `clippy -D warnings` / `cargo test` clean.
