// Record-time stub for `../../rust-runtime/reasoning-content-injector.js`.
// The real shim is CJS (`module.exports = loadRust(...)`), so Node's
// cjs-module-lexer cannot see its named exports and ESM `import { x }`
// fails at link time. This ESM wrapper re-exports the names the JS sources
// import, resolved straight from the crate's index.cjs.
import { createRequire } from 'node:module'

const req = createRequire('C:/Users/dang.tran/Documents/Projects/openproxy-rust-next/js/9router/package.json')
const m = req('C:/Users/dang.tran/Documents/Projects/openproxy-rust-next/rust/reasoning-content-injector/index.cjs')

export const injectReasoningContent = m.injectReasoningContent
export default m
