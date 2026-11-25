// Fuzz parity: structured random protobuf payloads + short random bytes.
import { createRequire } from 'node:module'
const require = createRequire(import.meta.url)
const orig = await import('../../js/9router/open-sse/services/cursorModels.js')
const pb = await import('../../js/9router/open-sse/utils/cursorProtobuf.js')
const rust = require('./index.cjs')

const canon = v => JSON.stringify(v, (k, x) => x === undefined ? { $u: 1 } : typeof x === 'number' && !Number.isFinite(x) ? String(x) : x)
const strip = s => s?.replace(/^[A-Za-z]+:/, '').replace(/^TypeError: /, '')
let pass = 0, fail = 0
const fails = []
function check(name, args) {
  let o, r, oErr, rErr
  try { o = orig[name](...args.map(a => structuredClone(a))) } catch (e) { oErr = `${e?.constructor?.name}:${e?.message}` }
  try { r = rust[name](...args.map(a => structuredClone(a))) } catch (e) { rErr = `${e?.constructor?.name}:${e?.message}` }
  const ok = (oErr !== undefined) === (rErr !== undefined) &&
    (oErr !== undefined ? strip(oErr) === strip(rErr) : canon(o) === canon(r))
  if (ok) pass++
  else { fail++; if (fails.length < 20) fails.push({ name, args: JSON.stringify(args).slice(0, 200), o: String(oErr ?? o).slice(0, 200), r: String(rErr ?? r).slice(0, 200) }) }
}

let seed = 999
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const ri = n => Math.floor(rnd() * n)
const enc = pb.encodeField
const concat = (...arrs) => {
  const out = new Uint8Array(arrs.reduce((s, a) => s + a.length, 0))
  let o = 0
  for (const a of arrs) { out.set(a, o); o += a.length }
  return out
}

// Structured payloads: nested LEN messages with random fields — stays in
// the terminating region of decode space while exercising all wire types.
function randField(depth = 0) {
  const f = ri(40) + 1
  const w = [0, 1, 2, 5][ri(4)]
  if (w === 0) return enc(f, 0, ri(2) ** ri(20))
  if (w === 1) return enc(f, 1, ri(2 ** 40))
  if (w === 5) return enc(f, 5, ri(2 ** 32))
  // LEN: string / nested message / raw bytes (nesting capped)
  const kind = depth >= 3 ? ri(2) : ri(3)
  if (kind === 0) return enc(f, 2, 's' + ri(1000))
  if (kind === 1) return enc(f, 2, concat(...Array.from({ length: ri(3) }, () => randField(depth + 1))))
  return enc(f, 2, Uint8Array.from({ length: ri(12) }, () => ri(256)))
}
function randMsg() {
  return concat(...Array.from({ length: ri(5) }, () => randField(0)))
}

for (let i = 0; i < 2500; i++) {
  const p = randMsg()
  check('parseCursorUsableModels', [p])
  check('parseCursorAvailableModels', [p])
  check('mergeCursorModelFlags', [[{ id: 'x' }, null, 5], p])
}

// NOTE: fully random byte strings are excluded — a LEN field whose length
// varint decodes negative makes decodeMessage's `pos` non-monotonic and the
// loop never terminates in BOTH the JS original and the port (faithful
// semantics; see spec). Encoder-built payloads never reach that region.

// Random model lists.
const pool = [null, undefined, 0, 1, -1, 0.5, NaN, Infinity, '', 's', 'id', true, false, [], {},
  { id: 'a' }, { id: 'a', supportsAgent: true }, { supportsAgent: true, isChatOnly: false, isHidden: false, defaultOn: true, id: 'd' },
  { supportsAgent: 1, defaultOn: 'x', id: 7 }, { id: { nested: 1 } }, { id: ['a'] }]
for (let i = 0; i < 3000; i++) {
  const n = ri(5)
  const arr = Array.from({ length: n }, () => pool[ri(pool.length)])
  check('resolveAutoModelSelection', [arr])
  check('mergeCursorModelFlags', [arr, randMsg()])
}

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails) console.log(JSON.stringify(f))
process.exit(fail ? 1 : 0)
