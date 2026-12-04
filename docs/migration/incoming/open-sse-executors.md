# open-sse-executors — open-sse/executors/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/` (42 files, 92 exports) | behavioral-spec/04-core-engine | local | yes (per-file crates) | per-crate diffs | PARTIAL |

Notes: Coverage-map fragment for the parent dir unit. Executors are
provider `class XExecutor extends BaseExecutor` upstream-call
orchestrators — class exports do not cross the bridge (typedefs cross as
plain JSON; classes cannot), and every `execute()` path is network/stream
IO. The portable surface per file was already extracted into per-file
crates where it existed.

Covered files → crates:

| File | Crate |
|---|---|
| `browserExecutableCheck.js` | `rust/executors-browser-check` |
| `chatgptWebTools.js` | `rust/executors-chatgptWebTools` |
| `commandcode.js` | `rust/executors-commandcode` |
| `cursor.js` | `rust/executors-cursor` |
| `deepseek-web.js` (+ `deepseek-web-done-terminator.js` helpers) | `rust/executors-deepseek_web`, `rust/deepseek-web`, `rust/deepseek-stream-format` |
| `devin-cli.js` (pure helpers via `oracle.mjs`) | `rust/executors-devin_cli` |
| `kiro.js` (pure helpers via `oracle.mjs`) | `rust/executors-kiro` |
| `gemini-web.js` | `rust/executors-gemini_web`, `rust/gemini-web`, `rust/gemini-web-capabilities`, `rust/gemini-web-mode-selection` |
| `grok-cli.js` | `rust/executors-grok_cli` |
| `grok-web-tools.js` | `rust/grok-web-tools` |
| `index.js` | `rust/executors-index` |
| `muse-web.js` | `rust/muse-web`, `rust/muse-web-prompt` |
| `opencode.js` | `rust/executors-opencode` |
| `opencode-zen.js` | `rust/executors-opencode_zen` |
| `perplexity-web.js` | `rust/executors-perplexity_web` |
| `uc-web.js` | `rust/executors-uc-web` |
| `windsurf.js` | `rust/executors-windsurf` |

Uncovered files (all executor classes → js_only; small pure helpers noted
for possible future per-file extraction):

`antigravity.js`, `azure.js`, `base.js` (BaseExecutor class), `bedrock.js`
(+`probeBedrockCredentials` IO), `chatgpt-web.js` (top-level executor —
its `./chatgpt-web/` subdir is a separate unit), `codebuddy-cn.js`,
`codebuddy-intl.js`, `codex.js`, `default.js` (DefaultExecutor),
`gemini-cli.js`, `github.js`, `grok-web.js`, `iflow.js`,
`kimchi.js` (`stripReasoningContent` pure helper, line 79),
`mimo-free.js` (`MIMO_SYSTEM_MARKER` const + `__test__`,
lines 24/162), `minimax-code.js` (`normalizeQuotaResponse`, line 15),
`ollama-local.js`, `opencode-go.js`, `qoder.js`, `trae.js`,
`veoaifree-web.js`, `vertex.js`, `xiaomi-mimo.js` (`__test__` helpers),
`xiaomi-tokenplan.js`, `zed.js`.

Verdict: the executor CLASSES stay JS permanently (network dispatch +
mutable instance state). Only stray pure helpers (`stripReasoningContent`,
`normalizeQuotaResponse`, marker constants) could be extracted into
per-file crates if the orchestrator wants them — low value, they are
already covered indirectly by executor behavior tests.
