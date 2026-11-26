// Loads the native module built by `cargo build --release` + copy DLL -> .node.
const native = require('./thinking_levels_rs.node')
const rustCaps = require('../provider-capabilities/index.cjs')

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

// getCapabilitiesForModel is resolved here (not in the port) so the catalog
// source's lazy refine semantics are preserved exactly — the ported
// capabilities module owns that two-phase dance. The kiro early return runs
// BEFORE caps resolution, matching the original's order; the predicate is
// ported in the crate (kiroConstants.resolveKiroEffortPath mirror).
const getThinkingLevels = (provider, model) => {
  try {
    if (provider === 'kiro' && decode(native.kiroEffortPath(encode(model))) === null) return null
  } catch (e) {
    restoreError(e)
  }
  const caps = rustCaps.getCapabilitiesForModel(provider, model)
  try {
    return decode(native.getThinkingLevels(encode(provider), encode(model), encode(caps)))
  } catch (e) {
    restoreError(e)
  }
}

const kiroEffortPath = (model) => {
  try {
    return decode(native.kiroEffortPath(encode(model)))
  } catch (e) {
    restoreError(e)
  }
}

module.exports = {
  getThinkingLevels,
  kiroEffortPath,
}
