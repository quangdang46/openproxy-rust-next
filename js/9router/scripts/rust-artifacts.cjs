// Shared helper: locate rust-anything crates referenced by JS shims and copy
// their runtime artifacts (index.cjs + *.node) next to a standalone server.
// Used by scripts/copy-standalone-assets.mjs (postbuild) and
// cli/scripts/build-cli.js. The monorepo keeps crates at <repo>/rust/<crate>;
// webpack cannot bundle .node binaries (see rust-runtime/load.js), so the
// artifacts are copied verbatim and resolved at runtime.

const fs = require("fs");
const path = require("path");

// Matches both canonical `...rust-runtime/<crate>.js` shim specifiers and
// legacy `...rust/<crate>/index.cjs` specifiers.
const REQUIRE_RE = /["'`]([^"'`]*(?:rust-runtime\/[^/"'`]+\.js|rust\/[^/"'`]+\/index\.cjs))["'`]/g;
const CRATE_RE = /(?:rust-runtime\/([^/"'`]+)\.js|rust\/([^/"'`]+)\/index\.cjs)$/;

function* walk(dir) {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === "node_modules" || entry.name.startsWith(".")) continue;
      yield* walk(p);
    } else if (/\.(js|mjs|cjs)$/.test(entry.name)) {
      yield p;
    }
  }
}

// Returns sorted crate names referenced anywhere under <projectRoot>/{src,open-sse}.
function findRustCrates(projectRoot) {
  const crates = new Set();
  for (const dir of ["src", "open-sse"]) {
    const abs = path.join(projectRoot, dir);
    if (!fs.existsSync(abs)) continue;
    for (const file of walk(abs)) {
      const text = fs.readFileSync(file, "utf8");
      for (const m of text.matchAll(REQUIRE_RE)) {
        const hit = m[1].match(CRATE_RE);
        const crate = hit?.[1] || hit?.[2];
        if (crate) crates.add(crate);
      }
    }
  }
  return [...crates].sort();
}

// Copies <repoRoot>/rust/<crate>/{index.cjs,*.node} into <destDir>/rust/<crate>/.
// Missing crates are skipped with a warning (some may be platform-optional);
// a crate dir with no .node is skipped too.
function copyRustArtifacts({ projectRoot, repoRoot, destDir, log = console.log }) {
  const rustSrc = path.join(repoRoot || path.resolve(projectRoot, "..", ".."), "rust");
  const crates = findRustCrates(projectRoot);
  const dest = path.join(destDir, "rust");
  let copied = 0;
  for (const crate of crates) {
    const srcDir = path.join(rustSrc, crate);
    const indexCjs = path.join(srcDir, "index.cjs");
    if (!fs.existsSync(indexCjs)) {
      log(`[rust-artifacts] WARN missing ${indexCjs} — skipped`);
      continue;
    }
    const nodeFiles = fs.readdirSync(srcDir).filter((f) => f.endsWith(".node"));
    if (nodeFiles.length === 0) {
      log(`[rust-artifacts] WARN no .node in ${srcDir} — skipped`);
      continue;
    }
    const dstDir = path.join(dest, crate);
    fs.mkdirSync(dstDir, { recursive: true });
    fs.copyFileSync(indexCjs, path.join(dstDir, "index.cjs"));
    for (const f of nodeFiles) fs.copyFileSync(path.join(srcDir, f), path.join(dstDir, f));
    copied++;
  }
  log(`[rust-artifacts] copied ${copied}/${crates.length} crates -> ${dest}`);
  return copied;
}

module.exports = { findRustCrates, copyRustArtifacts };
