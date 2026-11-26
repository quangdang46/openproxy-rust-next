// Parity: .capabilities.orig.js (pure JS oracle) vs capabilities.js adapter,
// and .visionPatterns.orig.js vs visionPatterns.js adapter.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const orig = await import('../../js/9router/open-sse/providers/.capabilities.orig.js')
const adapter = await import('../../js/9router/open-sse/providers/capabilities.js')
const vpOrig = await import('../../js/9router/open-sse/providers/.visionPatterns.orig.js')
const vpAdapter = await import('../../js/9router/open-sse/providers/visionPatterns.js')

let pass = 0, fail = 0
const fails = []
function check(name, args, fnO, fnA) {
  let ro, ra, eo, ea
  try { ro = fnO(...args) } catch (e) { eo = e }
  try { ra = fnA(...args) } catch (e) { ea = e }
  try {
    if (eo || ea) {
      assert.ok(eo && ea, `${name}: throw mismatch orig=${eo} adapter=${ea}`)
      assert.equal(eo.constructor.name, ea.constructor.name, `${name}: error class`)
      assert.equal(eo.message, ea.message, `${name}: error message\n orig: ${eo.message}\n adapt: ${ea.message}`)
    } else {
      assert.deepStrictEqual(ra, ro)
    }
    pass++
  } catch (e) {
    fail++
    if (fails.length < 40) fails.push(`${name}(${JSON.stringify(args)?.slice(0, 120)}): ${e.message.slice(0, 300)}`)
  }
}

// looksLikeVisionModel direct
const visionIds = [
  'qwen3-vl-plus', 'glm-4.6v', 'glm-5v-turbo', 'deepseek-v4-flash-vision-exp',
  'gpt-4v', 'gemini-2.5-pro', 'llava-13b', 'pixtral-12b', 'internvl2',
  'cogvlm', 'minicpm-v', 'moondream2', 'idefics3', 'fuyu-8b',
  'stable-image-ultra', 'flux-schnell', 'dall-e-3', 'sdxl-base',
  'gen3_image', 'nanobanana-pro', 'imagine-v2', 't2v-model', 'i2v-model',
  'diffusion-xl', 'text-embedding-3', 'rerank-v3', 'guard-model',
  'moderation-latest', 'whisper-1', 'tts-1', 'stt-model', 'voice-clone',
  'speech-01', 'audio-turbo', 'img-gen', 'image-to-text', 'vision-pro',
  'multimodal-large', 'omni-model', 'visual-chat', 'vl-7b', 'vlm-2',
  '4.5v-model', '9.9v-x', 'glm-4v', 'glm-10v-turbo', 'a-4.5v-b',
  '', null, undefined, 0, false, 'VISION-UPPER', 'QWEN3-VL-PLUS',
  'my-vision-model-x', 'novision', 'supersonic', 'audio', 'tts',
]
for (const id of visionIds) check('looksLikeVisionModel', [id], vpOrig.looksLikeVisionModel, vpAdapter.looksLikeVisionModel)

// capabilitiesFromServiceKind
const kinds = [
  'imageToText', 'image', 'stt', 'tts', 'embedding', 'chat', 'unknown', '',
  null, undefined, 0, 1, true, false, 'toString', 'constructor', '__proto__',
  'hasOwnProperty', 'valueOf', 'toLocaleString', 'propertyIsEnumerable',
  '__defineGetter__', '__lookupGetter__', 'IMAGE', {}, [], ['x'], { a: 1 },
  NaN, Infinity, -0, 1.5, 'vision', 'audio',
]
for (const k of kinds) check('capabilitiesFromServiceKind', [k], orig.capabilitiesFromServiceKind, adapter.capabilitiesFromServiceKind)

// isGemini4Model
const gemini = [
  'gemini-4-pro', 'gemini-4', 'x/gemini-4.1', 'google/gemini-4-pro-preview',
  'gemini-3-pro', 'gemini-4o', 'ag/gemini-4-flash', 'notgemini-4x',
  'GEMINI-4-PRO', 'gemini-45', 'a/gemini-4', 'gemini-4.', 'gemini-4-x',
  '', null, undefined, 0, false, 'gemini-10', '/gemini-4', 'gemini-4/',
  'my-gemini-4-model', 'gemini-4.5-pro', 'prefixgemini-4', 'GEMINI-4',
  'gemini-04', 'xgemini-4y', 'a.b/gemini-4-c',
]
for (const m of gemini) check('isGemini4Model', [m], orig.isGemini4Model, adapter.isGemini4Model)

// getCapabilitiesForModel — broad matrix
const providers = [
  null, undefined, '', 'anthropic', 'openai', 'google', 'commandcode', 'cmc',
  'github', 'kiro', 'cursor', 'toString', 'constructor', '__proto__',
  'hasOwnProperty', 'valueOf', 'COMMAN DCODE', 'CommandCode', 'CMD',
  0, 1, true, false, {}, [], 'zai', 'minimax', 'deepseek', 'qwen',
]
const models = [
  null, undefined, '', 'claude-opus-4-7', 'anthropic/claude-opus-4-7',
  'claude-sonnet-4-6', 'gpt-5', 'o3', 'gemini-2.5-pro', 'gemini-4-pro',
  'deepseek-v4-pro', 'deepseek/deepseek-v4-pro', 'glm-4.6v', 'qwen3-vl-plus',
  'minimax-m2.5', 'grok-4', 'llama-3.3-70b', 'mistral-large', 'commandcode/x',
  'unknown-model-xyz', 'sensenova-6.8-flash-lite', 'vendor/sensenova-6.8-flash-lite',
  'toString', 'constructor', '__proto__', 'hasOwnProperty', 'valueOf',
  'claude-fable-5-2', 'claude-haiku-5-5', 'kimi-k2', 'step-3.5-flash',
  'poolside/laguna-s-2.1-free', 'meituan/longcat-2.0:free',
  0, 1, true, false, {}, [], 'a/b/c', '/', 'x/', '/y', 'gpt-4v',
]
for (const p of providers) {
  for (const m of models) check('getCapabilitiesForModel', [p, m], orig.getCapabilitiesForModel, adapter.getCapabilitiesForModel)
}
for (const [p, m] of [
  ['commandcode', 'deepseek/deepseek-v4-pro'], ['commandcode', 'zai-org/glm-5.3'],
  ['commandcode', 'unknown-x'], ['cmc', 'minimaxai/minimax-m2.7'],
  ['commandcode', 'claude-opus-4-7'], ['github', 'claude-sonnet-4.6'],
  ['anthropic', 'claude-opus-4-7'], ['openai', 'gpt-5'],
  [null, 'qwen3-vl-plus'], [null, 'text-only-model'], ['kiro', 'claude-sonnet-5'],
]) check('getCapabilitiesForModel', [p, m], orig.getCapabilitiesForModel, adapter.getCapabilitiesForModel)

// Catalog-source refine path — set globalThis source, compare both.
globalThis.__9rCatalogSource = {
  getModalities: (provider, model) => {
    if (provider === 'gw-a' && model === 'laguna-9-preview') return { vision: true, pdf: true }
    if (model === 'weird-modalities') return 'not-an-object'
    return null
  },
  getLimits: (provider, model) => {
    if (provider === 'github' && model === 'claude-sonnet-4.6') return { contextWindow: 50000, maxOutput: 32000 }
    if (model === 'limits-weird') return { contextWindow: 'abc', maxOutput: -5 }
    if (model === 'limits-str') return { contextWindow: '999999', maxOutput: '128' }
    if (model === 'limits-obj') return { contextWindow: {}, maxOutput: [1] }
    return null
  },
}
for (const [p, m] of [
  ['gw-a', 'laguna-9-preview'], ['gw-b', 'laguna-9-preview'],
  ['github', 'claude-sonnet-4.6'], ['github', 'claude-opus-4-7'],
  ['commandcode', 'deepseek/deepseek-v4-pro'], [null, 'weird-modalities'],
  [null, 'limits-weird'], [null, 'limits-str'], [null, 'limits-obj'],
  ['x', 'unknown-model-xyz'], ['anthropic', 'qwen3-vl-plus'],
]) check('getCapabilitiesForModel+catalog', [p, m], orig.getCapabilitiesForModel, adapter.getCapabilitiesForModel)
globalThis.__9rCatalogSource = null

// Tables identity of content
for (const t of ['DEFAULT_CAPABILITIES', 'MODEL_CAPABILITIES', 'PROVIDER_CAPABILITIES', 'PATTERN_CAPABILITIES']) {
  try {
    assert.deepStrictEqual(adapter[t], orig[t])
    pass++
  } catch (e) { fail++; fails.push(`table ${t}: ${e.message.slice(0, 200)}`) }
}

console.log(`${pass}/${pass + fail} parity checks passed`)
for (const f of fails) console.log('FAIL', f)
process.exit(fail ? 1 : 0)
