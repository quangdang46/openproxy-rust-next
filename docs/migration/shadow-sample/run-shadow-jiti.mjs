// Shadow verification driver (jiti variant): replays a crate's recorded
// cases.jsonl args through the generated *.shadow.ts module
// (RUST_ANYTHING_MODE=shadow, the default) so every call runs the JS original
// AND the Rust port side by side.
//
// jiti is used because the 9router sources use extensionless ESM imports and
// browser-style TS that plain `node file.ts` cannot resolve (Node 24 removed
// --experimental-specifier-resolution).
//
// Usage: node run-shadow-jiti.mjs <shadow.ts> <cases.jsonl>
import { readFileSync } from 'node:fs'
import { createRequire } from 'node:module'

const ROOT = 'C:/Users/dang.tran/Documents/Projects/openproxy-rust-next'
const require = createRequire(`${ROOT}/js/9router/package.json`)
const { createJiti } = require('jiti')
// `@/*` is the jsconfig path alias -> src/* (see js/9router/jsconfig.json).
const jiti = createJiti(`${ROOT}/js/9router/package.json`, {
  moduleCache: false,
  alias: {
    '@': `${ROOT}/js/9router/src`,
    'open-sse': `${ROOT}/js/9router/open-sse`,
  },
})

const [shadowPath, casesPath] = process.argv.slice(2)
const mod = await jiti.import(shadowPath)
const lines = readFileSync(casesPath, 'utf8').split(/\r?\n/).filter(Boolean)

let invoked = 0
let legacyThrew = 0
let missingExport = 0
const missing = new Set()

for (const line of lines) {
  const c = JSON.parse(line)
  const fn = mod[c.fn]
  if (typeof fn !== 'function') { missingExport++; missing.add(c.fn); continue }
  try {
    const r = fn(...(c.args ?? []))
    if (r && typeof r.then === 'function') await r
    invoked++
  } catch {
    // The JS original itself threw: shadow mode returns/throws the original's
    // result, so the Rust side is never compared for these inputs.
    legacyThrew++
  }
}
// Async comparisons settle on microtasks; give them a moment.
await new Promise(r => setTimeout(r, 300))

const stats = mod.shadowStats ?? { calls: 0, mismatches: 0 }
console.log(JSON.stringify({
  cases: lines.length,
  invoked,
  legacyThrew,
  missingExport,
  missingExports: [...missing],
  shadowCalls: stats.calls,
  mismatches: stats.mismatches,
}))
process.exit(stats.mismatches > 0 || missingExport > 0 ? 1 : 0)
