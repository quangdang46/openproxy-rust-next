// Regenerates providers.json — the embedded PROVIDERS snapshot used by
// rust/provider-utils. Run from anywhere:
//   node rust/provider-utils/gen-providers-json.mjs
import { writeFileSync } from 'node:fs'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { dirname, join } from 'node:path'

const here = dirname(fileURLToPath(import.meta.url))
const { PROVIDERS } = await import(
  pathToFileURL(join(here, '../../js/9router/open-sse/config/providers.js')).href
)
writeFileSync(join(here, 'providers.json'), JSON.stringify(PROVIDERS))
console.log(`providers.json: ${Object.keys(PROVIDERS).length} providers`)
