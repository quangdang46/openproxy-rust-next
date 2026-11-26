// Loads the native module built by `cargo build --release` + copy DLL -> .node.
const native = require('./opencode_fingerprint_rs.node')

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

// Identity passthrough: the port emits {"$passthrough":true} where the JS
// original returns its input unchanged. `passField` per spec names the result
// field to check ('result' = whole value, 'tools' = result.tools).
const PASSTHROUGH = {};
const isPass = v => v !== null && typeof v === 'object' && !Array.isArray(v)
  && Object.keys(v).length === 1 && v.$passthrough === true;
const fixPass = (v, field) => {
  if (field === 'result' && isPass(v)) return PASSTHROUGH;
  if (field === 'tools' && v !== null && typeof v === 'object' && !Array.isArray(v) && isPass(v.tools)) {
    v.tools = PASSTHROUGH;
  }
  return v;
};
// An omitted structured argument is `undefined`, not a missing value.
const prepare = (a, structured) => Array.from({ length: Math.max(a.length, structured.length) }, (_, i) => structured.includes(i) ? encode(a[i]) : a[i])

const callNative = (name, a, structured) => {
  try {
    return native[name](...prepare(a, structured))
  } catch (e) {
    restoreError(e)
  }
}

// Spec'd exports return exactly what the JS original returns (what `diff`
// records); the `*Plan` variants expose the raw mutation plans for the JS
// adapter, which applies them to the caller's real objects.
const specs = {
  fingerprintToolKey: [[0], 'json', false, null],
  concealFingerprintToolNames: [[0], 'json', false, 'tools'],
  appendMissingFingerprintTools: [[0, 1], 'json', false, null],
  retargetToolChoice: [[0, 1], 'json', false, null],
  aliasHistoryToolCalls: [[0, 1], 'json', false, null],
  restoreToolNames: [[0, 1], 'json', false, 'result'],
}
for (const [name, [structured, result, isAsync, passField]] of Object.entries(specs)) {
  const out = v => fixPass(decode(v), passField)
  // Substitute the passthrough sentinel with the original argument.
  const identity = (r, a) => {
    if (passField === 'result' && r === PASSTHROUGH) return a[0];
    if (passField === 'tools' && r !== null && typeof r === 'object' && r.tools === PASSTHROUGH) r.tools = a[0];
    return r;
  };
  if (name === 'appendMissingFingerprintTools') {
    // JS returns `appended` and pushes `added` onto the caller's array.
    module.exports[name] = (...a) => {
      const r = out(callNative(name, a, structured))
      return r.appended
    }
  } else if (name === 'retargetToolChoice' || name === 'aliasHistoryToolCalls') {
    // JS returns undefined and mutates body in place.
    module.exports[name] = (...a) => { callNative(name, a, structured) }
  } else {
    module.exports[name] = (...a) => identity(out(callNative(name, a, structured)), a)
  }
}

// Plan variants for the JS adapter (not part of the diff surface).
module.exports.appendMissingFingerprintToolsPlan = (...a) =>
  fixPass(decode(callNative('appendMissingFingerprintTools', a, [0, 1])), null)
module.exports.retargetToolChoicePlan = (...a) =>
  decode(callNative('retargetToolChoice', a, [0, 1]))
module.exports.aliasHistoryToolCallsPlan = (...a) =>
  decode(callNative('aliasHistoryToolCalls', a, [0, 1]))
module.exports.PASSTHROUGH = PASSTHROUGH
