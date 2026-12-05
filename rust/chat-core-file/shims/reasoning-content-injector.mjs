// ESM facade for the CJS rust-runtime shim
// `js/9router/rust-runtime/reasoning-content-injector.js`.
//
// `open-sse/utils/reasoningContentInjector.js` does a *named* ESM import of
// that shim; Node's cjs-module-lexer cannot see through the lazy `loadRust`
// Proxy, so `rust-anything record` fails at module instantiation with
// "does not provide an export named 'injectReasoningContent'". This facade
// re-exports the real Rust implementation (rust/reasoning-content-injector)
// so recorded behavior is unchanged. Loaded only via shims/resolve.mjs.
import cjs from '../../reasoning-content-injector/index.cjs'

export const injectReasoningContent = (...args) => cjs.injectReasoningContent(...args)
export default cjs
