// Shadow verification driver: replays a crate's recorded cases.jsonl args
// through the generated *.shadow.ts module (RUST_ANYTHING_MODE=shadow, the
// default) so every call runs the JS original AND the Rust port side by side.
// Prints per-crate calls / mismatches from the module's own shadowStats.
//
// Usage: node run-shadow.mjs <shadow.ts> <cases.jsonl>
import { readFileSync } from 'node:fs'
import { pathToFileURL } from 'node:url'

const [shadowPath, casesPath] = process.argv.slice(2)
const mod = await import(pathToFileURL(shadowPath).href)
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
