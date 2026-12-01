# deepseek-web-tools — port resume notes

Unit: `js/9router/open-sse/translator/deepseekWebTools.js` (1033 lines) +
`deepseekWebToolBinding.js` (132, Ajv-bound → stays JS).

## Status
- `rust-anything bridge` done → crate `deepseekwebtools-rs`.
- `oracle.mjs` = patched copy producing STAGED results
  `{stage:"none"|"parsed"|"bound", rawText, content, toolCalls, recognized?}`.
- `gen-inputs.mjs` → 513 inputs; `record --module oracle.mjs` → **839 cases**
  (57 threw) in cases.jsonl.
- `Cargo.toml` has `webtools-rs = { path = "../web-tools" }` dep.
- `src/helpers_body.tmp` was DELETED; helpers must be re-extracted from
  `rust/web-tools/src/port.rs` lines 29-839 + 1109-1127 + 1637-1713
  (JS-semantics helpers: js_typeof/truthy/prop_read/for_of/json_parse/
  json_write/strict_eq/length etc.) — verbatim copy, they are private fns.
- `src/domain.tmp` (435 lines) = partial domain helpers: js_to_string_units,
  as_record_js, as_string, js_object_keys/entries/values, js_set_prop,
  tag_token_re_next/at, tokenize_tool_tags, get_attr, get_xml_child,
  param_tag_re_next + param_body_scan/find_param_close/param_close_end,
  build_args_from_parameters, plus unit matchers (lit_at, lit_at_icase,
  find_subslice_icase, word_boundary_*, skip_ws, units_eq_icase).

## Staged contract (adapter design)
Rust `parse_deep_seek_tool_calls(text, id_seed, requested_tools, entropy, fork_dsml)`:
- `entropy` = `{nonce}` — replaces `getToolNonce(...)` at 3 sites
  (serialize line ~63, parse line ~851, forkDsml line ~977 — forkDsml is JS-side).
- `fork_dsml` = JS-computed `parseFullWidthDsmlCalls` result
  `{content, toolCalls, recognized}` or `$undefined`; Rust echoes its
  {content,toolCalls} into stage "parsed" when orig would claim it.
- Returns staged object; JS adapter applies real `finalizeParsedToolCalls`/
  `finalizeBoundCalls` (binding file, Ajv) from `deepseekWebToolBinding.js`.
- `recognized` key must pass through staged parsed payload (orig leaks it
  when finalize returns parsed unchanged).

## Remaining port work (~1000 lines)
1. Rebuild helpers: extract web-tools ranges into port.rs top (or keep
   helpers_body.tmp approach then `cat helpers_body.tmp domain.tmp > port.rs`
   minus the stub header).
2. domain.tmp remaining:
   - `salvageLeadingJsonObject` (balanced-brace scanner, quote/escape aware)
   - `extractCall` (name resolution pick-order, argsValue branches,
     schema-based nameless fallback)
   - DSML double-pipe: `dsmlTagSource`/`collectDsmlTags`/`buildDsmlCall`/
     `parseDsmlBlocks` (callsRe/closeRe/envelope+bare invokes, strip ranges)
   - `normalizeDsmlInvokeMarkup` + `normalizeDeepSeekMarkup` (replaces)
   - native: `collectNativeToolCallTokens`/`collectDsmlInvokeParameters`/
     `collectDsmlInvokeCalls`/`extendRangesForDsmlWrapper`/
     `parseNativeDeepSeekCalls`/`normalizeDeepSeekNativeArguments`
     (NATIVE_TOOL_CALL_TOKEN_RE, DSML_INVOKE_RE, DSML_PARAMETER_RE,
     DSML_TOKEN_RE, wrapperRe — hand-roll; invokeRe w/ \k<dsml> backref is
     JS-side only, NOT needed)
   - `extractFullWidthDsmlArgs`/`parseFullWidthDsmlCalls` — JS-ONLY (Ajv),
     do NOT port; adapter keeps them.
   - `serialize_deep_seek_tool_prompt` (nonce entropy, schema spread,
     _nonce injection, required dedup, JSON.stringify catch→"")
   - `build_tool_conversation_prompt` (roles, extractText, tool_calls,
     callNameById Map, image-md strip regex /!\[.*?\]\(.*?\)/g)
   - `parse_deep_seek_tool_calls` orchestration (early return, disclaimer
     strip, requested names via wt::get_requested_tool_names, dsml→forkDsml
     →native→normalize→tokenize/pair/isLeaf/extractCall/nonce-check→
     stripRanges→content cleanup→staged return)
3. New signatures in port.rs → `rust-anything refresh` regenerates
   lib.rs/index.cjs (id_seed as Value not Option<String> — web-tools
   precedent for non-string idSeed; entropy+fork_dsml as Value).
4. index.cjs specs: all args structured `[1,...]` json.
5. Adapter `js/9router/open-sse/translator/deepseekWebTools.js`: keep JS
   copies of parseFullWidthDsmlCalls/extractFullWidthDsmlArgs (move or
   import from binding? they're currently private in deepseekWebTools.js —
   adapter file IS deepseekWebTools.js rewritten, so keep them inline),
   import finalize*/validateToolArguments/asRecord from
   deepseekWebToolBinding.js (unchanged), re-export hasMalformed* from
   binding. `.deepseekWebTools.orig.js` = pristine copy for oracle.
6. parity-manual.mjs + fuzz-parity.mjs vs `.orig.js` end-to-end (adapter
   incl. Ajv finalize) — diff covers staged contract via oracle.mjs.

## domain.tmp progress (partial — append remaining fns then assemble)
domain.tmp currently has: js_to_string_units/js_to_string, loose_null,
as_record(_js), as_string, js_object_keys/entries/values, js_set_prop/
delete_prop, js_object_assign, js_stringify/js_parse_or_null, trim_u,
units_str, units_eq_icase(+_str), find_subslice_icase, is_word_u16,
word_boundary_*, lit_at(+_icase), is_js_ws, skip_ws(+1),
salvage_leading_json_object, extract_call (+rest_args),
PIPE1/PIPE2 consts, is_pipe, dsml_mark_at, has_dsml_tags, dsml_kind_search,
dsml_tag_next, collect_dsml_tags.

STILL NEEDED in domain.tmp:
- buildDsmlCall + parseDsmlBlocks (callsRe/closeRe literals — see source
  lines ~555-601; strip ranges, envelope+bare invoke pairing, sort by start)
- normalizeDsmlInvokeMarkup + normalizeDeepSeekMarkup (replaces, ~615-661)
- DSML_INVOKE_RE/DSML_PARAMETER_RE/DSML_TOKEN_RE/wrapperRe/
  NATIVE_TOOL_CALL_TOKEN_RE matchers + collect_native_tool_call_tokens/
  collect_dsml_invoke_parameters/collect_dsml_invoke_calls/
  extend_ranges_for_dsml_wrapper/parse_native_deep_seek_calls/
  normalize_deep_seek_native_arguments (~683-786)
- serialize_deep_seek_tool_prompt, build_tool_conversation_prompt,
  parse_deep_seek_tool_calls orchestration (~60-189, ~798-945)
Then: `cat helpers_body + domain.tmp > src/port.rs` (port.rs currently
stubs — replace entirely, keep the `use` header lines consistent:
helpers_body starts with `use serde_json::{Map,Value}; use webtools_rs::port as wt;`
and domain.tmp assumes those + helpers fns in scope — concatenate
helpers_body.tmp then domain.tmp then public fns into ONE port.rs).

## domain.tmp update 2
Now also has: DsmlCall/DsmlTag structs, build_dsml_call (NOTE: contains a
DEAD first while-loop duplicating the for-loop below it — remove the
first `while i < ptags.len()` block before assembling; the for k-loop is
the faithful JS semantics), parse_dsml_blocks + helpers
(trailing_ws_len, dsml_calls_open_at, dsml_calls_close_at,
dsml_calls_close_pos).

## domain.tmp update 3
Added: normalize_dsml_invoke_markup (+dsml_invoke_open_at/close_at),
normalize_deep_seek_markup + param_open_exists/tag_open_exists/
closer_tag_exists/strip_trailing_disclaimer/units_contains_icase.
STILL STUBBED (must implement): replace_all_regex (dsml envelope strip),
replace_invoke_parameter_tags (/<(\/?)...invoke\b/ → "<$1tool" and
parameter variant), replace_close_after_brace (/}(\s*)<\/...>/ → "$1"),
wrap_bare_parameters. Then remaining per earlier list: native-token
matchers+collectors, serialize/buildPrompt/parse orchestration.

## domain.tmp update 4
Added: strip_dsml_envelope_tags + dsml_envelope_tag_at (real impl),
replace_close_after_brace (label 'outer), replace_invoke_parameter_tags
(+replace_tag_prefix), wrap_bare_parameters. normalize_deep_seek_markup
is now FULLY implemented (no stubs left).

STILL NEEDED:
- native side: NATIVE_TOOL_CALL_TOKEN_RE, DSML_INVOKE_RE,
  DSML_PARAMETER_RE, DSML_TOKEN_RE, wrapperRe matchers +
  collect_native_tool_call_tokens / collect_dsml_invoke_parameters /
  collect_dsml_invoke_calls / extend_ranges_for_dsml_wrapper /
  parse_native_deep_seek_calls / normalize_deep_seek_native_arguments
- content cleanup replaces (parameter-tag strip, tag strip, \n{3,})
- serialize_deep_seek_tool_prompt, build_tool_conversation_prompt,
  parse_deep_seek_tool_calls orchestration
Then assemble port.rs = helpers_body ranges + domain.tmp + public fns.

## domain.tmp update 5 (native dialect complete)
Added: is_dsml_marker_end (|DSML| or ｜｜DSML｜｜), NATIVE token consts +
match_token/find_token_fwd/native_token_at, dsml_invoke_at/close_at,
dsml_parameter_next/close_at, dsml_token_test, tool_call_token_test,
dsml_wrapper_at, call_obj, collect_native_tool_call_tokens,
collect_dsml_invoke_parameters, collect_dsml_invoke_calls,
extend_ranges_for_dsml_wrapper, normalize_deep_seek_native_arguments.
NOTE: native_token_at uses match_token with fixed literals — verify
find_token_fwd bounds loop is correct at assembly/compile time.

STILL NEEDED:
- parse_native_deep_seek_calls orchestration (calls+ranges+recognized)
- content cleanup replaces (parameter strip, tag strip, \n{3,}→\n\n, trim)
- serialize_deep_seek_tool_prompt (~60 lines source)
- build_tool_conversation_prompt (~139 lines)
- parse_deep_seek_tool_calls orchestration (~150 lines, staged return)
- assemble port.rs, refresh, build, diff, parity, fuzz, gate, adapter, spec
