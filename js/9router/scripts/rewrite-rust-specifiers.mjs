// One-off codemod: point every `...rust/<crate>/index.cjs` specifier under
// src/ and open-sse/ at the generated `rust-runtime/<crate>.js` shims so
// webpack never sees the `.node`-loading index.cjs (see rust-runtime/load.js).
//
//   - `import x from "<rel>rust/<c>/index.cjs"`      -> specifier rewritten
//   - `const x = require("<rel>rust/<c>/index.cjs")` in CJS files -> specifier rewritten
//   - same in files using `createRequire(import.meta.url)` (webpack-invisible,
//     resolves relative to the output chunk) -> converted to `import x from "<rel2>rust-runtime/<c>.js"`
//
// Run: node scripts/rewrite-rust-specifiers.mjs [--check]

import { readdirSync, readFileSync, writeFileSync, existsSync } from "node:fs";
import { join, dirname, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const runtimeDir = join(projectRoot, "rust-runtime");
const SCAN_DIRS = ["src", "open-sse"];
const CHECK = process.argv.includes("--check");

const SPEC_RE = /((?:\.{1,2}\/|\/|[A-Za-z]:[\\/]|~[\\/])?[^"'`]*rust)\/([^/"'`]+)\/index\.cjs/g;

function* walk(dir) {
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, entry.name);
    if (entry.isDirectory()) {
      if (entry.name === "node_modules" || entry.name.startsWith(".")) continue;
      yield* walk(p);
    } else if (/\.(js|mjs|cjs)$/.test(entry.name)) yield p;
  }
}

// posix relative path from `fromDir` to `toFile`, always starting ./ or ../
function relSpec(fromDir, toFile) {
  let r = relative(fromDir, toFile).split(sep).join("/");
  if (!r.startsWith(".")) r = "./" + r;
  return r;
}

let changedFiles = 0;
let changedSites = 0;
const problems = [];

for (const dir of SCAN_DIRS) {
  const abs = join(projectRoot, dir);
  if (!existsSync(abs)) continue;
  for (const file of walk(abs)) {
    const text = readFileSync(file, "utf8");
    if (!text.includes("rust/") && !text.includes("rust\\")) continue;
    const fileDir = dirname(file);
    const hasCreateRequire = /createRequire\(\s*import\.meta\.url\s*\)/.test(text);
    // In ESM files `require`/`rustRequire` are createRequire-bound locals that
    // resolve relative to the bundled chunk — every rust require must become
    // a static import. In CJS files plain `require` is webpack/node require.
    const requireIsCreateRequire = /const (?:rust|node)?[Rr]equire = createRequire\(import\.meta\.url\)/.test(text);
    let out = text;
    let fileChanged = false;

    // 1) ESM import/export ... from "<spec>"
    out = out.replace(/(\b(?:import|export)\b[^"'`;]*?\bfrom\s*)["'`]([^"'`]*rust\/[^"'`]+\/index\.cjs)["'`]/g,
      (m, pre, spec) => {
        const crate = spec.match(/rust\/([^/]+)\/index\.cjs$/)?.[1];
        if (!crate) return m;
        fileChanged = true; changedSites++;
        return `${pre}"${relSpec(fileDir, join(runtimeDir, crate + ".js"))}"`;
      });

    // 2) const <id> = [callee]require("<spec>")  — whole-module only
    out = out.replace(/(^|\n)([ \t]*)const ([A-Za-z_$][\w$]*) = ((?:[A-Za-z_$][\w$]*[Rr]equire)|require)\(\s*["'`]([^"'`]*rust\/[^"'`]+\/index\.cjs)["'`]\s*\)(;?)/g,
      (m, nl, indent, id, callee, spec, semi) => {
        const crate = spec.match(/rust\/([^/]+)\/index\.cjs$/)?.[1];
        if (!crate) return m;
        const shim = relSpec(fileDir, join(runtimeDir, crate + ".js"));
        // `import` is only legal at top level — an indented const is inside a
        // function/block; leave it and report instead of emitting a syntax error.
        if (indent.trim() !== "") {
          problems.push(`${file}: SKIPPED indented require -> ${id} (${spec})`);
          return m;
        }
        fileChanged = true; changedSites++;
        // createRequire(import.meta.url)-bound require resolves relative to the
        // bundled chunk at runtime — must become a static import instead.
        if (requireIsCreateRequire) {
          problems.push(`${file}: converted createRequire require -> import (${id})`);
          return `${nl}${indent}import ${id} from "${shim}"`;
        }
        return `${nl}${indent}const ${id} = require("${shim}")${semi}`;
      });

    // 3) leftover dynamic import("<spec>")
    out = out.replace(/\bimport\(\s*["'`]([^"'`]*rust\/[^"'`]+\/index\.cjs)["'`]\s*\)/g,
      (m, spec) => {
        const crate = spec.match(/rust\/([^/]+)\/index\.cjs$/)?.[1];
        if (!crate) return m;
        fileChanged = true; changedSites++;
        return `import("${relSpec(fileDir, join(runtimeDir, crate + ".js"))}")`;
      });

    if (fileChanged) {
      changedFiles++;
      if (!CHECK) writeFileSync(file, out);
    }
  }
}

console.log(`[rewrite-rust-specifiers] ${changedSites} sites in ${changedFiles} files${CHECK ? " (check only)" : ""}`);
for (const p of problems.slice(0, 20)) console.log("  " + p);
if (problems.length > 20) console.log(`  ... and ${problems.length - 20} more`);
