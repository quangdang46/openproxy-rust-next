// Loads the native module built by `cargo build --release` + copy DLL -> .node.
const native = require('./provider_capabilities_rs.node')

// Structured values cross as JSON text with one-key marker objects for
// values JSON cannot express (same markers as other rust-anything crates).
const replacer = function (k, v) {
  const raw = this[k]
  if (raw instanceof Date) return { $date: Number.isNaN(raw.getTime()) ? 'Invalid' : raw.toISOString() }
  if (typeof Buffer !== 'undefined' && Buffer.isBuffer(raw)) return { $buffer: Array.from(raw) }
  if (raw instanceof Uint8Array) return { $bytes: Array.from(raw) }
  if (raw instanceof Map) return { $map: [...raw] }
  if (raw instanceof Set) return { $set: [...raw] }
  return v === undefined ? { $undefined: true }
    : typeof v === 'bigint' ? { $bigint: String(v) }
    : typeof v === 'number' ? (Number.isFinite(v) && !Object.is(v, -0) ? v : { $num: Object.is(v, -0) ? '-0' : String(v) })
    : typeof v === 'string' && !v.isWellFormed() ? { $utf16: Array.from({ length: v.length }, (_, i) => v.charCodeAt(i)) }
    : v
}
const encode = v => JSON.stringify(v, replacer)
const single = (v, key) => Object.keys(v).length === 1 && key in v
const fromUnits = units => {
  let out = ''
  for (let i = 0; i < units.length; i += 8192) {
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192))
  }
  return out
}
const revive = v => Array.isArray(v) ? v.map(revive)
  : v !== null && typeof v === 'object'
    ? (single(v, '$undefined') ? undefined
      : single(v, '$utf16') ? fromUnits(v.$utf16)
      : single(v, '$num') ? Number(v.$num)
      : single(v, '$bigint') ? BigInt(v.$bigint)
      : single(v, '$date') ? new Date(v.$date)
      : single(v, '$bytes') ? Uint8Array.from(v.$bytes)
      : single(v, '$buffer') ? Buffer.from(v.$buffer)
      : single(v, '$map') ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
      : single(v, '$set') ? new Set(v.$set.map(revive))
      : single(v, '$utf16obj') ? Object.fromEntries(v.$utf16obj.map(([u, x]) => [fromUnits(single(u, '$utf16') ? u.$utf16 : u), revive(x)]))
      : single(v, '$aliasproto') ? (v.$aliasproto === '__proto__' ? Object.prototype : Object.prototype[v.$aliasproto])
      : single(v, '$regexp') ? new RegExp(v.$regexp.source, v.$regexp.flags)
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v
const decode = text => {
  const value = JSON.parse(text)
  return text.includes('"$') ? revive(value) : value
}
const restoreError = e => {
  if (e instanceof Error && typeof e.message === 'string') {
    for (const [prefix, Ctor] of [['TypeError: ', TypeError], ['RangeError: ', RangeError], ['URIError: ', URIError]]) {
      if (e.message.startsWith(prefix)) {
        const t = new Ctor(e.message.slice(prefix.length))
        t.stack = e.stack
        throw t
      }
    }
  }
  throw e
}

// getCapabilitiesForModel is two-phase in Rust so the catalog source's
// getModalities/getLimits run ONLY on the refine path — exactly like the
// original's refine(), which early returns never reach. Stage values stay in
// raw wire form (JSON.parse, no revive) so markers round-trip byte-exact.
const callNative = (name, ...args) => {
  try {
    return native[name](...args)
  } catch (e) {
    restoreError(e)
  }
}
const getCapabilitiesForModel = (provider, model) => {
  const stage = JSON.parse(callNative('__resolveCapabilities', encode(provider), encode(model)))
  if (Object.prototype.hasOwnProperty.call(stage, '$caps')) {
    return decode(JSON.stringify(stage.$caps))
  }
  const ref = stage.$refine
  const source = (typeof globalThis !== 'undefined' && globalThis.__9rCatalogSource) || null
  let modalities
  let limits
  if (source) {
    modalities = source.getModalities(provider, model)
    limits = source.getLimits(provider, model)
  }
  return decode(callNative(
    '__refineCapabilities',
    JSON.stringify(ref.base),
    JSON.stringify(ref.provider),
    JSON.stringify(ref.model),
    encode(modalities),
    encode(limits),
  ))
}

module.exports = {
  ...native,
  getCapabilitiesForModel,
  capabilitiesFromServiceKind: (...a) => decode(callNative('capabilitiesFromServiceKind', encode(a[0]))),
  isGemini4Model: (...a) => decode(callNative('isGemini4Model', encode(a[0]))),
  looksLikeVisionModel: (...a) => decode(callNative('looksLikeVisionModel', encode(a[0]))),
  DEFAULT_CAPABILITIES: decode(callNative('DEFAULT_CAPABILITIES')),
  MODEL_CAPABILITIES: decode(callNative('MODEL_CAPABILITIES')),
  PROVIDER_CAPABILITIES: decode(callNative('PROVIDER_CAPABILITIES')),
  PATTERN_CAPABILITIES: decode(callNative('PATTERN_CAPABILITIES')),
}
