// Resolves rust-anything native shims (`index.cjs` + sibling `.node`).
//
// Two layouts must work with the same source:
//   monorepo checkout : <repo>/rust/<crate>/index.cjs
//   published tarball : <pkg>/vendor/rust/<crate>/index.cjs
//                       (populated by scripts/vendor-rust.js via `prepack`)
//
// Usage: const rustX = require("../rust").loadRust("cli-utils");

const fs = require("fs");
const path = require("path");

// __dirname is <pkg>/src in the tarball and <repo>/js/9router/cli/src in dev.
const CLI_DIR = path.resolve(__dirname, "..");
const CANDIDATES = [
  path.join(CLI_DIR, "vendor", "rust"), // packaged
  path.join(CLI_DIR, "..", "..", "..", "rust"), // monorepo: <repo>/rust
];

function loadRust(crate) {
  const tried = [];
  for (const base of CANDIDATES) {
    const entry = path.join(base, crate, "index.cjs");
    tried.push(entry);
    if (fs.existsSync(entry)) return require(entry);
  }
  throw new Error(
    `9router: rust module "${crate}" not found. Looked in:\n  ${tried.join("\n  ")}`
  );
}

module.exports = { loadRust };
