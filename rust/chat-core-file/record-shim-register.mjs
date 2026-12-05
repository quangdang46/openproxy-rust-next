// Preload for `rust-anything record`: registers shims/resolve.mjs so the
// migrated `reasoningContentInjector.js` named-import resolves (see
// shims/reasoning-content-injector.mjs). Use together with
// pin-clock.preload.mjs via NODE_OPTIONS="--import ... --import ...".
import { register } from 'node:module'
register('./shims/resolve.mjs', import.meta.url)
