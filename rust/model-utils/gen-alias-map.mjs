// Regenerates alias-map.json — the embedded ALIAS_TO_PROVIDER_ID snapshot
// used by rust/model-utils. Run from anywhere:
//   node rust/model-utils/gen-alias-map.mjs
import { writeFileSync } from 'node:fs'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { dirname, join } from 'node:path'

const here = dirname(fileURLToPath(import.meta.url))
const root = join(here, '../../js/9router')
const { default: REGISTRY } = await import(
  pathToFileURL(join(root, 'open-sse/providers/registry/index.js')).href
)

// Mirrors open-sse/services/model.js MEDIA_ONLY_ALIASES + build loop.
const MEDIA_ONLY_ALIASES = {
  el: 'elevenlabs',
  jina: 'jina-ai',
  'jina-ai': 'jina-ai',
  polly: 'aws-polly',
  'aws-polly': 'aws-polly',
}
const M = { ...MEDIA_ONLY_ALIASES }
for (const entry of REGISTRY) {
  M[entry.id] = entry.id
  if (entry.alias) M[entry.alias] = entry.id
  for (const a of entry.aliases || []) M[a] = entry.id
}
writeFileSync(join(here, 'alias-map.json'), JSON.stringify(M))
console.log(`alias-map.json: ${Object.keys(M).length} aliases`)
