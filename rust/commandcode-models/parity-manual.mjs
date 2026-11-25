// Parity harness: original parseCommandCodeModels vs rust/commandcode-models.
import { createRequire } from 'node:module'
import assert from 'node:assert/strict'

const require = createRequire(import.meta.url)
const rust = await import(new URL('../../js/9router/open-sse/services/commandcodeModels.js', import.meta.url).href)
const orig = await import(new URL('../../js/9router/open-sse/services/.commandcodeModels.orig.js', import.meta.url).href)

let seed = 0xC0DE
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const pick = a => a[Math.floor(rnd() * a.length)]

const idVals = [undefined, null, '', '  ', 'm1', 'grok-4', 0, 42, false, true, NaN, -0, 1.5, ['x'], {a:1}, 'lone\uD800id']
const nameVals = [undefined, null, '', 'Name', 0, 7, false, ['a'], {x:1}]
const hiddenVals = [undefined, null, 0, '', false, true, 1, 'yes', [], {}]
const labelVals = [undefined, null, '', 'Label', 0, 9, false, ['l'], {z:1}]
const descVals = [undefined, null, '', 'Desc', 0, 3, false, ['d'], {w:1}]
const ctxVals = [undefined, null, 0, '128000', 'abc', -5, 64000, [100], {}, true, ' 42 ', Infinity, NaN]
const moVals = [undefined, null, 0, '4096', 'xyz', 8192, [8], '1e3', false]
const modVals = [undefined, null, [], ['image'], ['text'], ['image','text'], ['IMAGE'], [1,'image',null], 'image', {}, [null]]
const effVals = [undefined, null, [], ['high'], ['low','x'], 'effort', {}, [0], [null]]
const dispVals = [undefined, null, {}, {label:'L',description:'D'}, {label:0}, {description:'only-desc'}, 'str', 5, true, [], {label:null,description:null}]

function randModel() {
  const r = rnd()
  if (r < 0.08) return pick([null, undefined, 0, 'str', 5, true, [], 'x'])
  const m = {}
  if (rnd() < 0.9) m.id = pick(idVals)
  if (rnd() < 0.8) m.display = pick(dispVals)
  if (rnd() < 0.6) m.name = pick(nameVals)
  if (rnd() < 0.4) m.hidden = pick(hiddenVals)
  if (rnd() < 0.6) m.context_length = pick(ctxVals)
  if (rnd() < 0.5) m.maxOutputTokens = pick(moVals)
  if (rnd() < 0.6) m.inputModalities = pick(modVals)
  if (rnd() < 0.6) m.reasoningEfforts = pick(effVals)
  if (rnd() < 0.15) m.extra = pick([null,0,'x',[],{}])
  return m
}

function randData() {
  const r = rnd()
  if (r < 0.8) {
    const n = Math.floor(rnd() * 8)
    return { data: Array.from({ length: n }, randModel) }
  }
  return pick([null, undefined, 0, 'str', 5, true, {}, [], {data:'x'}, {data:null}, {data:0}, {data:{}}, {data:[null]}, {other:[{id:'x'}]}])
}

let pass = 0, fail = 0
const fails = []
function check(d) {
  let a, b, ea, eb
  try { a = orig.parseCommandCodeModels(d) } catch (e) { ea = e }
  try { b = rust.parseCommandCodeModels(d) } catch (e) { eb = e }
  if (ea || eb) { if (ea && eb) { pass++; return } fail++; fails.push([d, `throw orig=${ea?.message} rust=${eb?.message}`]); return }
  try { assert.deepStrictEqual(b, a); pass++ }
  catch (e) { fail++; fails.push([d, e.message.slice(0,300), a, b]) }
}

for (let i = 0; i < 4000; i++) check(randData())
const edges = [
  null, undefined, 0, 'x', {}, [], {data:null}, {data:[]}, {data:'x'}, {data:0}, {data:{}}, {data:[{}]},
  {data:[{id:'a'}]},
  {data:[{id:'a',hidden:true},{id:'b',hidden:1},{id:'c',hidden:'x'},{id:'d',hidden:0}]},
  {data:[{id:'a',display:{label:'L',description:'D'}},{id:'b',display:{label:0}},{id:'c',display:'str'},{id:'d',display:null},{id:'e'}]},
  {data:[{id:'a',display:{label:'',description:''}},{id:'b',name:'N',display:{label:null}}]},
  {data:[{id:'a',context_length:undefined},{id:'b',context_length:null},{id:'c'}]},
  {data:[{id:'a',maxOutputTokens:null},{id:'b',maxOutputTokens:undefined},{id:'c',maxOutputTokens:0}]},
  {data:[{id:'a',inputModalities:'image'},{id:'b',inputModalities:{length:1}},{id:'c',inputModalities:['image']}]},
  {data:[{id:'a',reasoningEfforts:[null]},{id:'b',reasoningEfforts:'x'},{id:'c',reasoningEfforts:[]}]},
  {data:[{id:0},{id:false},{id:''},{id:NaN},{id:'ok'}]},
  {data:[{id:'a'},{id:'a'}]},
  {data:[null,undefined,0,'s',true,[],{},[1,2]]},
]
for (const d of edges) check(d)

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails.slice(0,8)) {
  console.log('FAIL', JSON.stringify(f[0])?.slice(0,200), '::', String(f[1]).slice(0,200))
  if (f[2]!==undefined){console.log('  orig:',JSON.stringify(f[2])?.slice(0,300));console.log('  rust:',JSON.stringify(f[3])?.slice(0,300))}
}
process.exit(fail?1:0)
