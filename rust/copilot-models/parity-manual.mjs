// Parity harness: original expandCatalog vs rust/copilot-models/index.cjs.
import { createRequire } from 'node:module'
import assert from 'node:assert/strict'

const require = createRequire(import.meta.url)
const rust = require('./index.cjs')
const orig = await import(new URL('../../js/9router/open-sse/services/.copilotModels.orig.js', import.meta.url).href)

let seed = 0xC0FFEE
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const pick = a => a[Math.floor(rnd() * a.length)]

const idVals = [undefined, null, '', '  ', 'm1', 'gpt-4', 0, 42, false, true, NaN, -0, 1.5, ['x'], {a:1}, 'lone\uD800id', Infinity]
const nameVals = [undefined, null, '', 'Name', 0, 7, false, ['a'], {x:1}, 'n\uDFFF']
const typeVals = [undefined, null, 'chat', 'Chat', 'CHAT', 'embedding', '', 0, false, ['chat'], {t:1}, 'ch\uD800at']
const stateVals = [undefined, null, 'enabled', 'disabled', 'Enabled', '', 0, false, ['enabled'], {s:1}, 'en\uD800abled']
const capVals = [undefined, null, {}, {type:'chat'}, {type:'embedding'}, 'str', 5, true, [], {type:{nested:1}}, {other:'chat'}]
const polVals = [undefined, null, 0, '', false, {}, {state:'enabled'}, {state:'disabled'}, {state:null}, 'str', 5, true, [], {state:{deep:1}}, {state:'enabled',extra:1}]

function randModel() {
  const r = rnd()
  if (r < 0.08) return pick([null, undefined, 0, 'str', 5, true, [], {}, 'chat'])
  const m = {}
  if (rnd() < 0.9) m.capabilities = pick(capVals)
  if (rnd() < 0.7) m.policy = pick(polVals)
  if (rnd() < 0.85) m.id = pick(idVals)
  if (rnd() < 0.6) m.name = pick(nameVals)
  if (rnd() < 0.2) m.extra = pick([null, 0, 'x', [], {}])
  return m
}

function randRaw() {
  const r = rnd()
  if (r < 0.75) {
    const n = Math.floor(rnd() * 8)
    return Array.from({ length: n }, randModel)
  }
  if (r < 0.82) return pick(['str', 'chat', 'a\uD800b', '', 5, true, null, undefined, {}, {a:1}])
  // exotic iterables via marker-shaped objects are a wire artifact; skip.
  return pick([[], [null], [{}]])
}

// expandCatalog does not mutate its input — pass the same value to both.
let pass = 0, fail = 0
const fails = []
function check(raw) {
  let a, b, ea, eb
  try { a = orig.expandCatalog(raw) } catch (e) { ea = e }
  try { b = rust.expandCatalog(raw) } catch (e) { eb = e }
  if (ea || eb) {
    if (ea && eb) {
      // both threw — V8 messages may differ in text; treat as pass
      pass++; return
    }
    fail++; fails.push([raw, `throw mismatch orig=${ea?.message} rust=${eb?.message}`]); return
  }
  try { assert.deepStrictEqual(b, a); pass++ }
  catch (e) { fail++; fails.push([raw, e.message.slice(0,300), a, b]) }
}

for (let i = 0; i < 4000; i++) check(randRaw())
const edges = [
  [], [{}], [null], [0], ['x'], [true],
  [{id:'a',capabilities:{type:'chat'}}],
  [{id:'a',capabilities:{type:'chat'},policy:{state:'enabled'}}],
  [{id:'a',capabilities:{type:'chat'},policy:{state:'disabled'}}],
  [{id:'a',capabilities:{type:'chat'},policy:5}],
  [{id:'a',capabilities:{type:'chat'},policy:'x'}],
  [{id:'a',capabilities:{type:'chat'},policy:{}}],
  [{id:'a',capabilities:{type:'chat'},policy:null}],
  [{id:'a',capabilities:null,id:'b'}],
  [{id:'a',capabilities:5}],
  [{id:'a',capabilities:'chat'}],
  [{capabilities:{type:'chat'}}],               // no id
  [{id:'',capabilities:{type:'chat'}}],
  [{id:0,capabilities:{type:'chat'}}],
  [{id:false,capabilities:{type:'chat'}}],
  [{id:NaN,capabilities:{type:'chat'}},{id:NaN,capabilities:{type:'chat'}}],
  [{id:-0,capabilities:{type:'chat'}},{id:0,capabilities:{type:'chat'}}],
  [{id:'a',capabilities:{type:'chat'},name:''},{id:'b',capabilities:{type:'chat'},name:0},{id:'c',capabilities:{type:'chat'},name:null}],
  [{id:'a',capabilities:{type:'chat'}},{id:'a',capabilities:{type:'chat'}}],
  [{id:1,capabilities:{type:'chat'}},{id:'1',capabilities:{type:'chat'}}],
  [{id:{},capabilities:{type:'chat'}},{id:{},capabilities:{type:'chat'}}],
  [{id:[],capabilities:{type:'chat'}}],
  'notarray', '', 'chat', 5, true, null, undefined, {},
  [{id:'x',capabilities:{type:'chat'},policy:{state:'enabled'},name:{toString:undefined}}],
]
for (const d of edges) check(d)

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails.slice(0,8)) {
  console.log('FAIL', JSON.stringify(f[0])?.slice(0,200), '::', String(f[1]).slice(0,200))
  if (f[2]!==undefined){console.log('  orig:',JSON.stringify(f[2])?.slice(0,300));console.log('  rust:',JSON.stringify(f[3])?.slice(0,300))}
}
process.exit(fail?1:0)
