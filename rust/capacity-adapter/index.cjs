// Loads the native module built by `cargo build --release` + copy DLL -> .node.
const native = require('./capacityadapter_rs.node')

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
      : single(v, '$utf16obj') ? Object.fromEntries(v.$utf16obj.map(([u, x]) => [fromUnits(u), revive(x)]))
      : single(v, '$aliasproto') ? (v.$aliasproto === '__proto__' ? Object.prototype : Object.prototype[v.$aliasproto])
      : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)])))
    : v
const decode = text => {
  const value = JSON.parse(text)
  return text.includes('"$') ? revive(value) : value
}
const restoreTypeError = e => {
  if (e instanceof Error && typeof e.message === 'string' && e.message.startsWith('TypeError: ')) {
    const t = new TypeError(e.message.slice('TypeError: '.length))
    t.stack = e.stack
    throw t
  }
  throw e
}

module.exports = { ...native }
const specs = {
  getCapacityAdapterConfig: [[1, 1], 'json', false],
  getCapacityAdapterModels: [[1], 'json', false],
  getCapacityAdapterStrategy: [[1, 1], 'json', false],
  getActiveAdapterStrategy: [[1, 1], 'json', false],
}
const convert = result => result === 'json' ? decode : result === 'units' ? fromUnits : x => x
// An omitted structured argument is `undefined`, not a missing value.
const prepare = (a, structured) => Array.from({ length: Math.max(a.length, structured.length) }, (_, i) => structured[i] ? encode(a[i]) : a[i])
for (const [name, [structured, result, isAsync]] of Object.entries(specs)) {
  const call = (...a) => {
    try {
      return native[name](...a)
    } catch (e) {
      restoreTypeError(e)
    }
  }
  const out = convert(result)
  module.exports[name] = isAsync
    ? async (...a) => out(await call(...prepare(a, structured)))
    : (...a) => out(call(...prepare(a, structured)))
}

// `stripHistoryForContext(body, contextWindow)` — the port returns an
// indices plan (`{key, indices}` into `body[key]`) or null for the
// unchanged case. Rebuilding here preserves the original's exact
// semantics: same `body` reference on early returns, and a shallow copy
// sharing the real message objects on the trimmed path.
module.exports.stripHistoryForContext = (body, contextWindow) => {
  let plan
  try {
    plan = decode(native.stripHistoryForContextPlan(encode(body), encode(contextWindow)))
  } catch (e) {
    restoreTypeError(e)
  }
  if (plan === null) return body
  const arr = body[plan.key]
  return { ...body, [plan.key]: plan.indices.map(i => arr[i]) }
}
