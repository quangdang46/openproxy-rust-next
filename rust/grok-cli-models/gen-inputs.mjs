// Emits inputs.jsonl for `rust-anything record` — mirrors parity-manual.mjs.
import { writeFileSync } from 'node:fs'

let seed = 0x1234567
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const pick = a => a[Math.floor(rnd() * a.length)]

const idVals = [undefined, null, '', '  ', 'm1', 'grok-build', ' grok-build ', 0, 42, true, ['x'], {a:1}, 'lone\uD800id']
const nameVals = [undefined, null, '', 'Name', 7, false, ['a','b'], {x:1}, 'n\uDFFF']
const ctxVals = [undefined, null, 0, '128000', 'abc', -5, 64000, '0x10', [100], {}, true, ' 42 ']
const moVals = [undefined, null, 0, '4096', 'xyz', 8192, [8], '1e3']
const keyPool = ['id','model_id','modelId','model','slug','name','display_name','displayName','context_length','contextLength','context_window','contextWindow','max_output_tokens','maxOutputTokens','extra','0','1','2','10','01','4294967294','4294967295','-1','1.5',' 1','']

function randItem() {
  const r = rnd()
  if (r < 0.06) return pick([null, undefined, 0, 'str', 5, true, [], 'justastring', {a:1}])
  const item = {}
  for (const k of keyPool) {
    if (rnd() < 0.5) continue
    if (['id','model_id','modelId','model','slug'].includes(k)) item[k] = pick(idVals)
    else if (['name','display_name','displayName'].includes(k)) item[k] = pick(nameVals)
    else if (['context_length','contextLength','context_window','contextWindow'].includes(k)) item[k] = pick(ctxVals)
    else if (['max_output_tokens','maxOutputTokens'].includes(k)) item[k] = pick(moVals)
    else item[k] = pick([undefined, null, 0, 'x', true, [], {}])
  }
  return item
}

function randData() {
  const r = rnd()
  if (r < 0.15) {
    const n = Math.floor(rnd() * 6)
    return Array.from({ length: n }, () => pick([randItem(), pick(['s1','s2','grok-build','',null,5,{},[]])]))
  }
  if (r < 0.55) {
    const wrap = pick(['data','models','results'])
    const inner = pick(['arr','obj','prim','nullish'])
    const val = inner === 'arr' ? Array.from({length:3},()=>randItem())
      : inner === 'obj' ? Object.fromEntries(Array.from({length:4},()=>[pick(['k'+Math.floor(rnd()*9),'0','1','2','a']),randItem()]))
      : inner === 'prim' ? pick([0,'',5,true]) : pick([null, undefined])
    const out = {}
    if (rnd() < 0.8) out[wrap] = val
    if (rnd() < 0.3) out[pick(['data','models','results','other'])] = pick([null,{},[randItem()]])
    return out
  }
  if (r < 0.7) {
    return Object.fromEntries(Array.from({length:5},()=>[pick(keyPool.slice(0,20)),randItem()]))
  }
  return pick([null, undefined, 0, 'str', 5, true, [], {}, 'grok-build'])
}

const edges = [
  [], {}, {data:[]}, {data:{}}, {models:[{id:'a'}]}, {results:{k:{id:'b'}}},
  {data:null, models:[{id:'m'}]}, {data:0}, {data:'x'}, {data:{data:{id:'deep'}}},
  [{id:'top'}], ['str1','str2'], [null,5,{},'grok-build'],
  {data:[{id:'grok-build',context_length:0,max_output_tokens:0}]},
  {data:[{id:'grok-build',contextLength:'abc'}]},
  {data:[{id:'grok-build',contextLength:''}]},
  {data:[{id:'grok-build',context_length:100}]},
  {data:[{contextLength:50,id:'grok-build'}]},
  {data:[{id:'grok-build',contextLength:null}]},
  {data:[{id:'grok-build',maxOutputTokens:false}]},
  {data:[{id:'dup'},{id:'dup'},{model_id:'dup'}]},
  {data:[{id:'  pad  '},{id:'pad'}]},
  {data:[{id:''},{id:' '} ,{name:'via-name'}]},
  {data: Object.assign({}, {'':{name:'emptykey'}, '1':{name:'n1'}, '01':{name:'n01'}, '4294967295':{name:'nmax'}, '4294967294':{name:'nidx'}})},
  {data:[{display_name:42,id:'n'},{displayName:{},id:'o'},{name:['a'],id:'p'}]},
  {data:[{id:'a',context_length:[100]},{id:'b',context_length:[1,2]},{id:'c',max_output_tokens:[]}]} ,
  {data:[{model_id:null,id:'fallback'},{modelId:0,model:'zero'},{slug:false,name:'nm'}]},
  {data:[{id:'x',extra:{deep:{v:1}}}]},
]

const replacer = function (k, v) {
  return v === undefined ? { $undefined: true }
    : typeof v === 'string' && !v.isWellFormed() ? { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
    : typeof v === 'number' && (!Number.isFinite(v) || Object.is(v, -0)) ? { $num: Object.is(v, -0) ? '-0' : String(v) }
    : v
}
const lines = []
const push = args => lines.push(JSON.stringify({ fn: 'parseGrokCliModels', args }, replacer))
for (let i = 0; i < 1200; i++) push([randData()])
for (const d of edges) push([d])
writeFileSync('inputs.jsonl', lines.join('\n') + '\n')
console.log(`${lines.length} cases`)
