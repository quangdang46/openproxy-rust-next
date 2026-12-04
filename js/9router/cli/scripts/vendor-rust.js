// Copies the rust-anything native artifacts the CLI shims require into
// cli/vendor/rust/<crate>/ so `npm pack` ships working .node binaries.
//
// In the monorepo the shims resolve <repo>/rust/<crate>/index.cjs; in the
// published tarball they resolve <pkg>/vendor/rust/<crate>/index.cjs (see
// cli/src/rust.js). This script keeps the vendored copy in sync at pack time.
//
// Run automatically via the `prepack` npm lifecycle script; also runnable
// directly: `node scripts/vendor-rust.js`

const fs = require("fs");
const path = require("path");

const cliDir = path.resolve(__dirname, "..");
const repoRoot = path.resolve(cliDir, "..", "..", "..");
const rustSrc = path.join(repoRoot, "rust");
const vendorDst = path.join(cliDir, "vendor", "rust");

// Crates required by cli/src/** and cli/hooks/** shims. Keep in sync with
// `require("../rust").loadRust("<crate>")` call sites.
const CRATES = [
  "cli-utils",
  "cli-hooks",
  "cli-cmd-connectTools",
  "cli-cmd-xaiVideo",
];

function copyCrate(crate) {
  const srcDir = path.join(rustSrc, crate);
  const dstDir = path.join(vendorDst, crate);

  const indexCjs = path.join(srcDir, "index.cjs");
  if (!fs.existsSync(indexCjs)) {
    throw new Error(`[vendor-rust] missing ${indexCjs} — run rust-anything build for ${crate} first`);
  }

  // index.cjs loads its sibling .node via require('./<name>.node'). Ship every
  // top-level *.node in the crate dir (exactly one per crate today).
  const nodeFiles = fs.readdirSync(srcDir).filter((f) => f.endsWith(".node"));
  if (nodeFiles.length === 0) {
    throw new Error(`[vendor-rust] no .node binary in ${srcDir} — run rust-anything build for ${crate} first`);
  }

  fs.rmSync(dstDir, { recursive: true, force: true });
  fs.mkdirSync(dstDir, { recursive: true });
  fs.copyFileSync(indexCjs, path.join(dstDir, "index.cjs"));
  for (const f of nodeFiles) {
    fs.copyFileSync(path.join(srcDir, f), path.join(dstDir, f));
  }
  console.log(`[vendor-rust] ${crate}: index.cjs + ${nodeFiles.join(", ")}`);
}

// Drop vendored crates that are no longer required so stale binaries never ship.
if (fs.existsSync(vendorDst)) {
  for (const entry of fs.readdirSync(vendorDst)) {
    if (!CRATES.includes(entry)) {
      fs.rmSync(path.join(vendorDst, entry), { recursive: true, force: true });
      console.log(`[vendor-rust] removed stale ${entry}`);
    }
  }
}

for (const crate of CRATES) copyCrate(crate);
console.log(`[vendor-rust] done -> ${path.relative(cliDir, vendorDst)}`);
