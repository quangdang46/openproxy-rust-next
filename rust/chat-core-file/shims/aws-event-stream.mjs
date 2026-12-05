// ESM facade for the CJS rust-runtime shim
// `js/9router/rust-runtime/aws-event-stream.js` — same named-import
// limitation as reasoning-content-injector (see that file's comment).
import cjs from '../../aws-event-stream/index.cjs'

export const crc32 = (...args) => cjs.crc32(...args)
export const encodeEventFrame = (...args) => cjs.encodeEventFrame(...args)
export const parseEventFrame = (...args) => cjs.parseEventFrame(...args)
export default cjs
