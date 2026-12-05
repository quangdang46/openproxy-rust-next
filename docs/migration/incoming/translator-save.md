# translator-save — src/app/api/translator/save/

| Module | Spec | PR | JS disabled | Tests | Status |
|--------|------|----|-------------|-------|--------|
| `src/app/api/translator/save/` (`POST` — js_only) | behavioral-spec — n/a (Next.js route glue) | local | no (pending enable) | record impossible — module unimportable; 0 cases | BLOCKED |

Notes: 44-LOC route (`route.js`). Sole export `POST` (:5) reads
`{file, content}` from `request.json()`, enforces a hard allowlist of 8
translator-debug filenames (`allowedFiles` :14-23 — path-traversal
guard), resolves under `path.join(process.cwd(), "logs", "translator")`
(:29), `fs.existsSync`/`mkdirSync`/`writeFileSync` (:32-37), returns
`NextResponse.json`. fs + `process.cwd()` + request IO → js_only; the
allowlist is module-private data, not an export. Sibling of
`translator/load` (already assessed BLOCKED — see
`translator-load.md`). Scaffold `rust/translator-save` exists
unmodified. Keep JS.
