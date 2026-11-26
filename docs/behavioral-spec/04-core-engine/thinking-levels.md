# `open-sse/providers/thinkingLevels.js` — per-model thinking-level resolution

Source: `js/9router/open-sse/providers/thinkingLevels.js` (126 lines, 1
export) plus the kiro effort-path predicate inlined from
`open-sse/config/kiroConstants.js` (`resolveKiroEffortPath` /
`parseClaudeVersion`, lines ~242–249 and ~302–318).
Port: `rust/thinking-levels` (`thinking-levels-rs` N-API crate).
Adapter: `thinkingLevels.js` delegates `getThinkingLevels`; caps are
resolved inside `rust/thinking-levels/index.cjs`.
Data snapshot: `rust/thinking-levels/thinking-levels-data.json` —
`L`, `FORMAT_LEVELS`, `CODEX_GPT_5_6_LEVELS`, `CLAUDE_NO_XHIGH`,
`PATTERN_THINKING` (26 entries, levels materialized), `CX_MODELS`
(29 `getProviderModels("cx")` entries with `id`/`thinkingLevels`).

Consumers: `open-sse/executors/codex.js`, `executors/opencode.js`,
`providers/registry/codex.js`, `translator/concerns/thinkingUnified.js`,
`src/app/api/v1/models/route.js`, dashboard provider page,
`api/cli-tools/opencode-settings/route.js`, plus unit suites
(`thinking-levels-kiro`, `thinking-levels-gpt56-sol`,
`v1-models-thinking-levels`, `provider-thinking-config`,
`thinking-budget-max-level`, `thinking-effort-openai-max-clamp`,
`claude-opus-5-5`, `codex-gpt6-lite`, `gemini-4-argon`,
`github-claude-5-5-thinking`).

## Exports

| Export | Disposition |
|---|---|
| `getThinkingLevels(provider, model)` | ported — full resolution chain below |
| `kiroEffortPath(model)` (index.cjs only) | ported mirror of `resolveKiroEffortPath` — `"reasoning"` / `"output_config"` / `null`; not part of the JS module surface |

## Resolution chain (exact order)

1. **Kiro gate:** `provider === "kiro" && resolveKiroEffortPath(model) ===
   null` → `null`. Runs BEFORE `getCapabilitiesForModel` — observable via
   catalog-source call timing, so `index.cjs` performs it before resolving
   caps (the predicate is ported in-crate; `kiroConstants.js` stays JS and
   is not required from CJS).
2. `caps = getCapabilitiesForModel(provider, model)`; `!caps.reasoning` →
   `null`.
3. `baseId = String(model || "").replace(/\([^()]+\)\s*$/, "")` — trailing
   parenthesized suffix stripped (hand-rolled scanner, JS `\s` set).
4. `modelLevels`: only when `provider === "codex"` — first `CX_MODELS`
   entry with `id === baseId`, its `thinkingLevels` (may be absent).
5. `hit`: first `PATTERN_THINKING` entry whose `provider` is absent or
   `=== provider` AND `matchPattern(entry.pattern, model)` — glob matched
   against `ToString(model)` (NOT baseId), `*` → `[^\n\r\u2028\u2029]*`,
   case-insensitive.
6. `levels = modelLevels || hit?.levels ||
   (isOpenAICompatibleNode(provider) && OPENAI_MAX_EFFORT_MODEL.test(baseId)
   ? CODEX_GPT_5_6_LEVELS : null) || FORMAT_LEVELS[caps.thinkingFormat] ||
   L.base` — `||` short-circuit order preserved; `FORMAT_LEVELS` lookup
   uses full `Object.prototype` chain semantics (`to_property_key` +
   `table_lookup`, so `"toString"`/`"constructor"` resolve to real
   members).
   - `isOpenAICompatibleNode`: `String(provider || "").startsWith(
     "openai-compatible-")`.
   - `OPENAI_MAX_EFFORT_MODEL = /(?:^|\/)gpt-(?:5\.6|6)(?:[.-]|$)/i` on
     baseId.
7. `caps.thinkingCanDisable === false` → `levels.filter(l => l !== "none")`
   (strict-false check; filter preserves receiver semantics).

## Kiro predicate (ported mirror)

`resolveKiroEffortPath(model)`: `typeof model !== "string"` → null;
`normalized = model.toLowerCase().replace(/-/g, ".")`;
`/(?:^|[\/.])gpt[\/.]5[\/.]6(?:[\/.]|$)/` → `"reasoning"`;
`!normalized.includes("claude")` → null;
`parseClaudeVersion` regex
`/(?:^|[\/.])claude(?:[\/.][a-z]+)*[\/.](\d+)(?:[\/.](\d+))?(?:[\/.]|$)/`
→ `{major, minor|null}` (`\d` ported as `[0-9]` — JS `\d` is ASCII-only);
then `major < 4 || (major === 4 && (minor === null || minor <= 5 ||
minor >= 1000))` → null else `"output_config"`. `Number(digits)` overflow
→ Infinity on both sides.

## Bugs/edge cases caught by parity/fuzz/diff

- The kiro gate MUST precede caps resolution — recording showed 8
  `("kiro", <non-effort-model>)` cases returning levels instead of null
  when the gate lived only in the JS adapter; fixed by porting the
  predicate and gating in `index.cjs` before `rustCaps` is called.
- `getThinkingLevels("kiro", 1)` returns null (typeof gate), NOT the
  `model.includes` TypeError the uncapped path throws.
- `matchPattern` matches the RAW model (with `(suffix)` intact), while
  `baseId`/`OPENAI_MAX_EFFORT_MODEL`/`CX_MODELS` use the stripped id.
- `FORMAT_LEVELS[caps.thinkingFormat]` key coercion can throw for hostile
  `thinkingFormat` values — `to_property_key` replicates it; `||`
  short-circuit means the lookup is skipped when earlier operands win.
- `PATTERN_THINKING.find` is first-match-wins with per-entry provider
  gate — order in the snapshot is load-bearing (codebuddy-cn exact ids
  above unqualified globs, opencode mimo above generic mimo).

## Documented divergences

- None known. Lone-surrogate models cross as `$utf16` markers;
  `to_lowercase` on the lossy-decoded string is equivalent for all
  ASCII-relevant matches (same class as prior units).

## Verification

- `rust-anything record`: **943 cases** (recorder stalled post-write at
  ~2.5 GB on the full 2905-case input set; trimmed `inputs.jsonl` to 854
  high-value cases — all 943 recorded cases executed and match).
- `rust-anything diff`: **943/943**.
- Curated parity `.thinkingLevels.orig.js` vs adapter: **3409/3409**
  (full provider×model matrix + catalog-source interaction).
- Fuzz parity (random hostile provider/model values + direct
  `kiroEffortPath` vs `resolveKiroEffortPath`): **120,000/120,000**.
- Consumer suites: 4 thinking-consumer files **62/62** + 6 dedicated
  thinking-levels suites **30/30**.
- `cargo fmt`/`clippy`/`test` clean.
