# fetch-handler — open-sse/handlers/fetch/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `open-sse/handlers/fetch/` (`handleFetchCore` — js_only) | none | local | no (pending enable) | n/a (no crate) | BLOCKED |

Notes: Single export `handleFetchCore` (index.js:94) is an async
network dispatcher — `tryFetch`/`AbortController`/`Date.now`/`fetch` to
firecrawl, jina-reader, tavily, exa, ollama, tinyfish upstreams. `bridge`
refused outright: the `FetchResult` typedef makes the export
unbridgeable ("a class or library type crosses as a plain JSON object").
Private pure helpers (`sanitizeHeaders`, `truncate`, `parseJinaTitle`,
`buildData`, index.js:23-72) are not exported, so they cannot be
recorded without touching JS source (forbidden). Whole unit stays JS.
