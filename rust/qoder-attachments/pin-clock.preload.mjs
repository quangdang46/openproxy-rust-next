// Test-harness clock pinning for `rust-anything record` (the installed
// rust-anything 2.1.0 has no --pin-clock). Loaded via
// NODE_OPTIONS="--import file:///.../pin-clock.preload.mjs" so the spawned
// `node record.mjs` sees a deterministic Date/Math.random. Values match
// pinned.json: now_ms=1700000000000, seed=1 (mulberry32, same as
// rust/chat-core/src/port/pinned.rs).
const PIN_NOW_MS = 1700000000000;

const RealDate = Date;
class PinDate extends RealDate {
  constructor(...args) {
    super(...(args.length === 0 ? [PIN_NOW_MS] : args));
  }
  static now() {
    return PIN_NOW_MS;
  }
}
globalThis.Date = PinDate;

// mulberry32(seed=1) — mirrors src/port/pinned.rs entropy.
let s = 1 >>> 0;
const next = () => {
  s = (s + 0x6d2b79f5) >>> 0;
  let t = s;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
Math.random = next;
globalThis.__resetPinnedRandom = () => { s = 1 >>> 0; };
