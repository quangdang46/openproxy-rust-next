// Emits inputs.jsonl for `rust-anything record` — mirrors parity-manual.mjs.
import { writeFileSync } from 'node:fs'

let seed = 0xC0DE
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const pick = a => a[Math.floor(rnd() * a.length)]

const idVals = [undefined, null, '', '  ', 'm1', 'grok-4', 0, 42, false, true, NaN, -0, 1.5, ['x'], {a:1}, 'lone\uD800id']
const nameVals = [undefined, null, '', 'Name', 0, 7, false, ['a'], {x:1}]
const hiddenVals = [undefined, null, 0, '', false, true, 1, 'yes', [], {}]
const ctxVals = [undefined, null, 0, '128000', 'abc', -5, 64000, [100], {}, true, ' 42 ']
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
  {data:[{id:0},{id:false},{id:''},{id:'ok'}]},
  {data:[{id:'a'},{id:'a'}]},
  {data:[null,undefined,0,'s',true,[],{},[1,2]]},
]

const replacer = function (k, v) {
  return v === undefined ? { $undefined: true }
    : typeof v === 'string' && !v.isWellFormed() ? { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
    : typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? { $num: Object.is(v, -0) ? '-0' : String(v) }
    : v === NaN ? { $num: 'NaN' }
    : v
}
const lines = []
const push = args => lines.push(JSON.stringify({ fn: 'parseCommandCodeModels', args }, replacer))
for (let i = 0; i < 1200; i++) push([randData()])
for (const d of edges) push([d])
writeFileSync('inputs.jsonl', lines.join('\n') + '\n')
console.log(`${lines.length} cases`)
