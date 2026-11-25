// Parity harness: original grokCliModels.js vs the rust adapter
// (js/9router/open-sse/services/grokCliModels.js once converted; until then
// compare against rust/grok-cli-models/index.cjs directly).
import { createRequire } from 'node:module'
import assert from 'node:assert/strict'

const require = createRequire(import.meta.url)
const rust = await import(new URL('../../js/9router/open-sse/services/grokCliModels.js', import.meta.url).href)
const orig = await import(new URL('../../js/9router/open-sse/services/grokCliModels.js', import.meta.url).href)

let seed = 0x1234567
const rnd = () => (seed = (seed * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff
const pick = a => a[Math.floor(rnd() * a.length)]

const idVals = [undefined, null, '', '  ', 'm1', 'grok-build', ' grok-build ', 0, 42, true, ['x'], {a:1}, 'lone\uD800id', 'x'.repeat(30)]
const nameVals = [undefined, null, '', 'Name', 7, false, ['a','b'], {x:1}, 'n\uDFFF']
const ctxVals = [undefined, null, 0, '128000', 'abc', -5, 64000, '0x10', [100], {}, true, ' 42 ', Infinity]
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
    // top-level array of raw items
    const n = Math.floor(rnd() * 6)
    return Array.from({ length: n }, () => pick([randItem(), pick(['s1','s2','grok-build','',null,5,{},[]])]))
  }
  if (r < 0.55) {
    // {data|models|results: ...} wrapper variants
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
    // bare object map (entries form)
    return Object.fromEntries(Array.from({length:5},()=>[pick(keyPool.slice(0,20)),randItem()]))
  }
  return pick([null, undefined, 0, 'str', 5, true, [], {}, 'grok-build'])
}

const enc = v => JSON.parse(JSON.stringify(v))
function keyOrder(v, out = []) {
  if (v && typeof v === 'object' && !Array.isArray(v)) { out.push(Object.keys(v).join(',')); for (const k of Object.keys(v)) keyOrder(v[k], out) }
  else if (Array.isArray(v)) v.forEach(x => keyOrder(x, out))
  return out
}

let pass = 0, fail = 0
const fails = []
function check(args) {
  let a, b, ea, eb
  try { a = orig.parseGrokCliModels(enc(args[0])) } catch (e) { ea = e }
  try { b = rust.parseGrokCliModels(enc(args[0])) } catch (e) { eb = e }
  if (ea || eb) { if (ea && eb) { pass++; return } fail++; fails.push([args, `throw: orig=${ea} rust=${eb}`]); return }
  try {
    assert.deepStrictEqual(b, a)
    const ka = JSON.stringify(keyOrder(a)), kb = JSON.stringify(keyOrder(b))
    if (ka !== kb) throw new Error(`key order: orig=${ka} rust=${kb}`)
    pass++
  } catch (e) { fail++; fails.push([args, e.message.slice(0,400), a, b]) }
}

for (let i = 0; i < 4000; i++) check([randData()])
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
for (const d of edges) check([d])

console.log(`pass=${pass} fail=${fail}`)
for (const f of fails.slice(0,8)) {
  console.log('FAIL', JSON.stringify(f[0]).slice(0,220), '::', String(f[1]).slice(0,200))
  if (f[2]!==undefined){console.log('  orig:',JSON.stringify(f[2])?.slice(0,300));console.log('  rust:',JSON.stringify(f[3])?.slice(0,300))}
}
process.exit(fail?1:0)
