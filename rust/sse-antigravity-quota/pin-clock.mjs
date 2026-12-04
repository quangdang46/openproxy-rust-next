// Pin Date.now() to RUST_ANYTHING_NOW_MS while rust-anything records this crate.
const now = Number(process.env.RUST_ANYTHING_NOW_MS);
if (Number.isFinite(now)) {
  Date.now = () => now;
}
