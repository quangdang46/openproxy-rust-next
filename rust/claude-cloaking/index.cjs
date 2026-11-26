// Loads the native module built by `cargo build --release` + copy DLL -> .node.
const native = require('./claude_cloaking_rs.node')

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

module.exports = { ...native }
const specs = {
  extractClaudeSessionIdFromUserId: [[0], 'json', false],
  cloakClaudeTools: [[0], 'json', false],
  decloakToolNames: [[0, 1], 'json', false],
  decloakStreamChunk: [[0, 1], 'json', false],
}
// Identity passthrough: the port emits {"$passthrough":true} where the JS
// original returns its input object itself. Substitute a shared sentinel the
// JS adapter swaps for the original argument (only at the result root and
// result.body — deeper occurrences are genuine user data).
const PASSTHROUGH = {};
const isPass = v => v !== null && typeof v === 'object' && !Array.isArray(v)
  && Object.keys(v).length === 1 && v.$passthrough === true;
const fixPass = v => {
  if (isPass(v)) return PASSTHROUGH;
  if (v !== null && typeof v === 'object' && !Array.isArray(v) && isPass(v.body)) v.body = PASSTHROUGH;
  return v;
};
module.exports.PASSTHROUGH = PASSTHROUGH
const convert = result => result === 'json' ? v => fixPass(decode(v)) : result === 'units' ? fromUnits : x => x
// An omitted structured argument is `undefined`, not a missing value.
// `needsNow` fns take a trailing `now` (epoch ms): callers may pass it
// explicitly (the JS adapter injects Date.now()); when omitted, the wrapper
// supplies Date.now() so recorded single-arg cases still work.
const prepare = (a, structured, needsNow) => {
  const args = a.slice()
  if (needsNow && args.length < structured.length) {
    while (args.length < structured.length - 1) args.push(undefined)
    args.push(Date.now())
  }
  return Array.from({ length: Math.max(args.length, structured.length) }, (_, i) => structured.includes(i) ? encode(args[i]) : args[i])
}
for (const [name, [structured, result, isAsync, needsNow]] of Object.entries(specs)) {
  const call = (...a) => {
    try {
      return native[name](...a)
    } catch (e) {
      restoreError(e)
    }
  }
  const out = convert(result)
  // Substitute the identity-passthrough sentinel with the original argument
  // (the raw pre-encode value — preserves both value and object identity).
  const identity = (r, a) => {
    if (r === PASSTHROUGH) return a[0];
    if (r !== null && typeof r === 'object' && !Array.isArray(r) && r.body === PASSTHROUGH) r.body = a[0];
    return r;
  };
  module.exports[name] = isAsync
    ? async (...a) => identity(out(await call(...prepare(a, structured, needsNow))), a)
    : (...a) => identity(out(call(...prepare(a, structured, needsNow))), a)
}
