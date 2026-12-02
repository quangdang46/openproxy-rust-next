// Revives wire marker objects (`{"$map": [[k,v]]}`, `{"$set": [...]}`,
// `{"$undefined": true}`, `{"$num": ...}`, `{"$utf16": [...]}`,
// `{"$bigint": ...}`, `{"$date": ...}`, `{"$bytes": [...]}`,
// `{"$buffer": [...]}`) into real JS values. Same single-key rule as
// index.cjs's `revive` — needed on the binary-wire path, whose `rDyn`
// decoder has no marker tags and returns them as plain objects.

const single = (v, key) => Object.keys(v).length === 1 && key in v;
const fromUnits = (units) => {
  let out = "";
  for (let i = 0; i < units.length; i += 8192)
    out += String.fromCharCode.apply(null, Array.prototype.slice.call(units, i, i + 8192));
  return out;
};

export const revive = (v) =>
  Array.isArray(v)
    ? v.map(revive)
    : v !== null && typeof v === "object"
      ? v instanceof Map || v instanceof Set || v instanceof Date || ArrayBuffer.isView(v)
        ? v
        : single(v, "$undefined")
          ? undefined
          : single(v, "$utf16")
            ? fromUnits(v.$utf16)
            : single(v, "$num")
              ? Number(v.$num)
              : single(v, "$bigint")
                ? BigInt(v.$bigint)
                : single(v, "$date")
                  ? new Date(v.$date)
                  : single(v, "$bytes")
                    ? Uint8Array.from(v.$bytes)
                    : single(v, "$buffer")
                      ? Buffer.from(v.$buffer)
                      : single(v, "$map")
                        ? new Map(v.$map.map(([k, x]) => [revive(k), revive(x)]))
                        : single(v, "$set")
                          ? new Set(v.$set.map(revive))
                          : Object.fromEntries(Object.entries(v).map(([k, x]) => [k, revive(x)]))
      : v;
