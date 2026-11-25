// Fuzz parity for model-utils vs original JS.
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const orig = await import('../../js/9router/open-sse/services/model.js')
const rust = require('./index.cjs')

const rand = n => Math.floor(Math.random() * n)
const pick = a => a[rand(a.length)]
const pieces = ['a', 'b', '/', '//', 'gpt-4', 'claude', 'openai', 'anthropic',
  'alicode', 'gemini', 'deepseek', 'o1', 'o3', 'grok', '𝄞', 'ſ', 'K', '\uD800',
  'constructor', '__proto__', 'toString', 'x'.repeat(50), '']
const strs = () => Array.from({ length: rand(5) }, () => pick(pieces)).join('')
const leaf = () => pick([null, undefined, true, false, 0, 1, -1, 0.5, NaN, Infinity,
  '', strs(), [], {}, ['a', '/', 'b'], { a: 1 }, { provider: 'p', model: 'm' },
  { provider: 'alicode', model: 'q' }, 'openai/gpt-4', 'noslash', 5])
const obj = d => { const o = {}; for (let i = 0, n = rand(4); i < n; i++) o[pick(['x','y','alias','0','1','length','provider','model','__proto__','constructor'])] = d > 0 && Math.random() < 0.5 ? obj(d - 1) : leaf(); return o }
const canon = v => JSON.stringify(v, (k, x) => x === undefined ? { $u: 1 } : typeof x === 'number' && !Number.isFinite(x) ? String(x) : x)
const strip = s => s?.replace(/^[A-Za-z]+:/, '').replace(/^TypeError: /, '')

let pass = 0, fail = 0
const fails = []
const FNS = ['resolveProviderAlias', 'parseModel']
const N = parseInt(process.argv[2] || '3000', 10)
for (let i = 0; i < N; i++) {
  const a1 = maybe01() ? leaf() : strs()
  const a2 = Math.random() < 0.5 ? obj(2) : leaf()
  const jobs = FNS.map(f => [f, [a1]]).concat([['resolveModelAliasFromMap', [pick(['x','y','0','1','alias','__proto__',5,null,{},[]]), a2]]])
  for (const [fn, args] of jobs) {
    let o, r, oErr, rErr
    try { o = orig[fn](...args.map(a => structuredClone(a))) } catch (e) { oErr = `${e?.constructor?.name}:${e?.message}` }
    try { r = rust[fn](...args.map(a => structuredClone(a))) } catch (e) { rErr = `${e?.constructor?.name}:${e?.message}` }
    const ok = (oErr !== undefined) === (rErr !== undefined) &&
      (oErr !== undefined ? strip(oErr) === strip(rErr) : canon(o) === canon(r))
    if (ok) pass++
    else { fail++; if (fails.length < 20) fails.push({ fn, args: JSON.stringify(args).slice(0, 250), o: String(oErr ?? o).slice(0, 200), r: String(rErr ?? r).slice(0, 200) }) }
  }
}
function maybe01() { return Math.random() < 0.4 }
console.log(`pass=${pass} fail=${fail}`)
for (const f of fails) console.log(JSON.stringify(f))
process.exit(fail ? 1 : 0)
