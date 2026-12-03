# executors-opencode_zen — open-sse/executors/opencode-zen.js (partial exports)
| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/executors/opencode-zen.js` (`translateSessionId`) | behavioral-spec/04-core-engine | local | no (pending enable) | diff 220/220, gate pass | RUST_PASS |

Notes: Re-recorded (stale hash from mass-bridge CRLF): 220 cases, all
match. `translateSessionId` ported: `ses_` regex passthrough else
sha256(`opencode\0{clientTool||"generic"}\0{sessionId||""}`) → time field
= first 5 digest bytes BE masked to 36 bits → `descendingTimeHex`
(`(~(time*0x1000+1) & (2^48-1))` as 12-hex) + 14-char random part from
digest[6..20]. Added `sha2 = "0.10"` dep. js_only:
`generateSessionId`/`generateRequestId` (`crypto.randomBytes`) and
`OpenCodeZenExecutor`. Fixed a digest byte-order bug (time field reads
digest[..5] into the low bytes). Small, `enable`-safe for this export.
