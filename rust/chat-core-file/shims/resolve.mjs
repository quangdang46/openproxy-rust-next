// Resolve hook for `rust-anything record`: redirects named ESM imports of
// CJS rust-runtime shims to ESM facades under shims/ (the lazy `loadRust`
// Proxy is opaque to cjs-module-lexer, so `import { name }` fails at
// instantiation). Everything else passes through to the next hook
// (rust-anything's own resolve.mjs) unchanged.
const STUBS = new Map([
  ['rust-runtime/reasoning-content-injector.js', './reasoning-content-injector.mjs'],
  ['rust-runtime/aws-event-stream.js', './aws-event-stream.mjs'],
])
const EXACT = new Map([
  ['node-machine-id', './node-machine-id.mjs'],
])

export async function resolve(specifier, context, next) {
  if (typeof specifier === 'string') {
    const exact = EXACT.get(specifier)
    if (exact) {
      return { url: new URL(exact, import.meta.url).href, shortCircuit: true }
    }
    for (const [match, stub] of STUBS) {
      if (specifier.includes(match)) {
        return { url: new URL(stub, import.meta.url).href, shortCircuit: true }
      }
    }
  }
  return next(specifier, context)
}
