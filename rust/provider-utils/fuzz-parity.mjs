// Fuzz parity for provider-utils: random bodies/args vs original JS.
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const orig = require('../../js/9router/open-sse/services/provider.js')
const rust = require('./index.cjs')

const rand = n => Math.floor(Math.random() * n)
const pick = a => a[rand(a.length)]
const maybe = p => Math.random() < p
const strs = ['openai', 'claude', 'gemini', 'kiro', 'user', 'assistant', 'tool',
  'antigravity', 'text', 'image', 'image_url', 'tool_use', 'tool_result', 'base64',
  'url', 'a/b', 'openai-compatible-x', 'anthropic-compatible-y', 'responses',
  'chat', 'enabled', '/', 'm', '', '𝄞', 'x\uD800y', 'ſ', 'K']
const leaf = () => pick([null, undefined, true, false, 0, 1, -1, 0.5, NaN, Infinity,
  '', 'x', pick(strs), [], {}, [1, 'a'], { a: 1 }])
const obj = depth => {
  const keys = ['input', 'messages', 'contents', 'request', 'system', 'model',
    'userAgent', 'anthropic_version', 'reasoning_effort', 'thinking',
    'stream_options', 'response_format', 'logprobs', 'top_logprobs', 'n',
    'presence_penalty', 'frequency_penalty', 'logit_bias', 'user', 'role',
    'content', 'type', 'source', 'image_url', 'url', 'providerSpecificData',
    'apiType', 'format', 'transports', 'length', '0', '1', '2', '__proto__']
  const o = {}
  const n = rand(5)
  for (let i = 0; i < n; i++) {
    const k = pick(keys)
    o[k] = depth > 0 && maybe(0.6) ? (maybe(0.5) ? obj(depth - 1) : arr(depth - 1)) : leaf()
  }
  return o
}
const arr = depth => {
  const n = rand(4)
  const a = []
  for (let i = 0; i < n; i++) a.push(depth > 0 && maybe(0.6) ? (maybe(0.5) ? obj(depth - 1) : arr(depth - 1)) : leaf())
  return a
}
const canon = v => JSON.stringify(v, (k, x) => x === undefined ? { $u: 1 } : typeof x === 'number' && !Number.isFinite(x) ? String(x) : x)

let pass = 0, fail = 0
const fails = []
const FNS1 = ['detectFormat', 'isLastMessageFromUser', 'hasThinkingConfig', 'normalizeThinkingConfig']
const FNS2 = ['resolveOpenAICompatibleApiType', 'getTargetFormat', 'resolveTransport']

const N = parseInt(process.argv[2] || '3000', 10)
for (let i = 0; i < N; i++) {
  const body = maybe(0.1) ? leaf() : maybe(0.7) ? obj(3) : arr(2)
  const p = maybe(0.3) ? pick(strs.concat([5, null, {}, []])) : pick(['openai', 'kimi', 'deepseek', 'gemini', 'kiro'])
  const c = maybe(0.4) ? obj(2) : pick([{}, null, { providerSpecificData: { apiType: pick(['chat', 'responses', 'x']) } }])
  const sf = pick(['openai', 'claude', 'gemini', 'kiro', 'openai-responses', null, 5])
  const jobs = []
  for (const fn of FNS1) jobs.push([fn, [body]])
  for (const fn of FNS2) jobs.push([fn, [p, fn === 'resolveTransport' ? sf : c]])
  for (const [fn, args] of jobs) {
    let o, r, oErr, rErr
    try { o = orig[fn](...args.map(a => structuredClone(a))) } catch (e) { oErr = String(e && e.message || e) }
    try { r = rust[fn](...args.map(a => structuredClone(a))) } catch (e) { rErr = String(e && e.message || e) }
    const ok = (oErr !== undefined) === (rErr !== undefined) &&
      (oErr !== undefined || canon(o) === canon(r))
    if (ok) pass++
    else {
      fail++
      if (fails.length < 20) fails.push({ fn, args: JSON.stringify(args).slice(0, 300), o: String(oErr ?? o).slice(0, 200), r: String(rErr ?? r).slice(0, 200) })
    }
  }
}
console.log(`pass=${pass} fail=${fail}`)
for (const f of fails) console.log(JSON.stringify(f))
process.exit(fail ? 1 : 0)
