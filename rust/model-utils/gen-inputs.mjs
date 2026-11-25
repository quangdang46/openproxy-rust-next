// Generates inputs.jsonl for `rust-anything record`.
// Run: node gen-inputs.mjs > inputs.jsonl
const out = []
const add = (fn, ...args) => out.push(JSON.stringify({ fn, args }))

const aliases = [
  'alicode', 'anthropic', 'gpt-4', 'claude-sonnet-4', 'nonexistent-alias',
  '__proto__', 'constructor', 'toString', 'hasOwnProperty', 'valueOf',
  '__defineGetter__', '__lookupGetter__', 'isPrototypeOf', 'el', 'jina',
  'grok-build', 'gcli', 'gpt-5.2', 'o3-mini', 'us.anthropic.x', 'deepseek-v3',
  5, null, true, 0, '', [], {}, ['a'], { a: 1 }, 'a/b/c', '/lead', 'trail/',
  'a//b', 'x'.repeat(500),
]
for (const a of aliases) {
  add('resolveProviderAlias', a)
  add('parseModel', a)
}
for (const a of aliases.slice(0, 30)) {
  for (const m of ['gpt-4', 'claude-x', 'model', 'a/b']) add('parseModel', `${a}/${m}`)
}

const maps = [
  null, {}, { x: 'openai/gpt-4' }, { x: { provider: 'p', model: 'm' } },
  { x: 'noslash' }, { x: 5 }, { x: null }, { x: '' }, { x: [] }, { x: {} },
  { x: 'a/b/c' }, { x: { provider: 'p' } }, { x: { provider: '', model: 'm' } },
  { x: { provider: 'alicode', model: 'qwen' } }, { x: { provider: 5, model: 'm' } },
  ['a', 'b'], 'abc', 'openai/gpt-4',
]
for (const al of ['x', 'y', 'a', '0', '1', '2', 'length', '01', '__proto__', 'constructor', 'toString', 5, null, {}, [], 'grok-build']) {
  for (const mp of maps) add('resolveModelAliasFromMap', al, mp)
}

console.log(out.join('\n'))
