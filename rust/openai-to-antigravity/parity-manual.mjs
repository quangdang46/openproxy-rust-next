// Parity: rust/openai-to-antigravity/index.cjs (3-arg staged contract) vs the
// preserved pre-adapter original (.openai-to-antigravity.orig.js, 2-arg +
// in-place state mutation). Date.now is normalized (resp_<digits> → resp_T)
// because the original reads the real clock and the port takes entropy.now.
import { openaiToAntigravityResponse as rustFn } from "./index.cjs";
import { openaiToAntigravityResponse as origFn } from "../../js/9router/open-sse/translator/response/.openai-to-antigravity.orig.js";
import { readFileSync } from "node:fs";

const NOW = 1700000000000;

// inputs.jsonl carries $-markers; revive to real JS values — index.cjs
// re-encodes for the wire, the original needs real Maps/Dates/etc.
function revive(v) {
  if (Array.isArray(v)) return v.map(revive);
  if (v && typeof v === "object") {
    const keys = Object.keys(v);
    if (keys.length === 1) {
      const k = keys[0];
      if (k === "$map") return new Map(v.$map.map(([a, b]) => [revive(a), revive(b)]));
      if (k === "$set") return new Set(v.$set.map(revive));
      if (k === "$num") return Number(v.$num);
      if (k === "$bigint") return BigInt(v.$bigint);
      if (k === "$date") return new Date(v.$date === "Invalid" ? NaN : v.$date);
      if (k === "$utf16") return String.fromCharCode(...v.$utf16);
      if (k === "$bytes") return Uint8Array.from(v.$bytes);
      if (k === "$buffer") return Buffer.from(v.$buffer);
      if (k === "$undefined") return undefined;
    }
    return Object.fromEntries(keys.map((k) => [k, revive(v[k])]));
  }
  return v;
}

// Canonical serialization: sorts keys, renders Map/Set/undefined/function/Date
// so revived wire values compare equal to real JS values.
function canon(v, seen = new Set()) {
  if (v === undefined) return "«undef»";
  if (typeof v === "function") return "«fn»";
  if (typeof v === "bigint") return `«bigint:${v}»`;
  if (typeof v === "number") return Object.is(v, -0) ? "«-0»" : JSON.stringify(v);
  if (v === null || typeof v !== "object") return JSON.stringify(v);
  if (seen.has(v)) return "«cycle»";
  seen.add(v);
  let out;
  if (v instanceof Map) {
    out = `Map{${[...v.entries()].map(([k, x]) => `${canon(k, seen)}=>${canon(x, seen)}`).sort().join(",")}}`;
  } else if (v instanceof Set) {
    out = `Set{${[...v].map((x) => canon(x, seen)).sort().join(",")}}`;
  } else if (v instanceof Date) {
    out = `Date(${v.getTime()})`;
  } else if (Array.isArray(v)) {
    out = `[${v.map((x) => (x === undefined || typeof x === "function" ? "null" : canon(x, seen))).join(",")}]`;
  } else if (ArrayBuffer.isView(v)) {
    out = `Bytes(${Array.from(v).join(",")})`;
  } else {
    // JSON.stringify drops undefined/function-valued props — the wire cannot
    // carry them, so both sides compare without them.
    out = `{${Object.keys(v).sort().filter((k) => v[k] !== undefined && typeof v[k] !== "function").map((k) => `${JSON.stringify(k)}:${canon(v[k], seen)}`).join(",")}}`;
  }
  seen.delete(v);
  return out;
}

const norm = (s) => s.replace(/resp_\d+/g, "resp_T");
const eq = (a, b) => norm(canon(a)) === norm(canon(b));

const cases = readFileSync(new URL("./inputs.jsonl", import.meta.url), "utf8")
  .trim().split("\n").map((l) => JSON.parse(l));

let pass = 0, fail = 0;
for (const [chunk, state, entropy] of cases) {
  const chunkV = revive(chunk);
  const stateV = revive(state);
  const chunkO = structuredClone(chunkV ?? null);
  const stateO = structuredClone(chunkV === undefined ? stateV : stateV) ?? null;
  const stateO2 = structuredClone(stateV ?? null);
  const chunkR = structuredClone(chunkV ?? null);
  const stateR = structuredClone(stateV ?? null);
  let got, want, gotErr = null, wantErr = null;
  try {
    const r = rustFn(chunkR, stateR, { now: NOW });
    got = { response: r.response, state: r.state };
  } catch (e) { gotErr = e.message; }
  try {
    const resp = origFn(chunkO, stateO2);
    want = { response: resp, state: stateO2 };
  } catch (e) { wantErr = e.message; }
  const ok = gotErr !== null || wantErr !== null
    ? gotErr === wantErr
    : eq(got, want);
  if (ok) pass++;
  else {
    fail++;
    if (fail <= 10) {
      console.log("FAIL", JSON.stringify([chunk, state]).slice(0, 200));
      console.log("  want:", wantErr ?? norm(canon(want)).slice(0, 300));
      console.log("  got :", gotErr ?? norm(canon(got)).slice(0, 300));
    }
  }
}
console.log(`parity-manual: ${pass} pass / ${fail} fail`);
process.exit(fail ? 1 : 0);
