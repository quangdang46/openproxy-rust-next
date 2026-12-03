# console-logs-stream — src/app/api/translator/console-logs/stream/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/translator/console-logs/stream/` (`GET` js_only) | behavioral-spec/02-api-behavior | local | no (pending enable) | record impossible — module unimportable (`next/server` ERR_MODULE_NOT_FOUND); 0 cases, gate cannot pass | BLOCKED |

Notes: Sole export `GET` (route.js:7) builds a `ReadableStream` SSE endpoint: `request.signal` abort listener, `getConsoleEmitter()` EventEmitter subscriptions, `setInterval` 25s keepalive, module-level `initConsoleLogCapture()`. Pure streaming/framework IO — not JSON-bridgeable, js_only. Record not attempted (would need a real Request/AbortSignal; return is a Response).
