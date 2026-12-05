// ESM facade for the CJS package `node-machine-id` (webpack UMD bundle —
// cjs-module-lexer cannot see `machineIdSync`/`machineId`, so the named
// import in open-sse/shared/machineId.js fails under plain Node ESM).
// Loaded only via shims/resolve.mjs during `rust-anything record`.
import { createRequire } from 'node:module'

// Resolve `node-machine-id` from js/9router's node_modules (this file lives
// under rust/chat-core-file/shims, outside the package tree).
const require = createRequire(new URL('../../../js/9router/package.json', import.meta.url))
const cjs = require('node-machine-id')

export const machineIdSync = (...args) => cjs.machineIdSync(...args)
export const machineId = (...args) => cjs.machineId(...args)
export default cjs
