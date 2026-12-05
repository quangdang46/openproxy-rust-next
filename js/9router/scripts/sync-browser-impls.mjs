// Generates rust-runtime/browser/impl/** — baseline (pre-rust) copies of every
// open-sse/src file that (a) is reachable from client components and (b) was
// rewired to a rust-anything shim. The napi `.node` binaries cannot run in the
// browser, so client bundles get these JS implementations instead; the Rust
// crates remain authoritative on the server.
//
// For each impl file we restore the last pre-rust version (baseline commit
// cedb059) and rewrite its imports:
//   - specifiers resolving to another rust-delegating file -> the impl copy
//   - specifiers resolving to a plain JS file -> the real file (relative path)
//   - "@/..." and "open-sse/..." alias specifiers are kept verbatim unless the
//     target is rust-delegating (then rewritten to the impl copy)
//
// Then rust-runtime/browser/<crate>.js re-exports the union of the impl files
// that were ported into that crate.
//
// Run: node scripts/sync-browser-impls.mjs   (also run by hand after new ports)

import { execSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync, rmSync, readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const projectRoot = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const repoRoot = resolve(projectRoot, "..", "..");
const baselineCommit = "cedb059";
const implRoot = join(projectRoot, "rust-runtime", "browser", "impl");
const browserDir = join(projectRoot, "rust-runtime", "browser");

const SPEC_RE = /(["'`])([^"'`]*(?:rust-runtime\/[^/"'`]+\.js|rust\/[^/"'`]+\/index\.cjs))\1/g;
const IMP_RE = /((?:import|export)[^"'`;]*?\bfrom\s*|import\(\s*|(?:const|let|var)\s+[\w$]+\s*=\s*(?:[\w$]*[Rr]equire)\(\s*)["'`]([^"'`]+)["'`]/g;

// ---- 1. crates needed by the client bundle ---------------------------------
// Crate -> ported source files (files that import its shim).
function grepFiles(dir, re) {
  const out = [];
  const walk = (d) => {
    for (const e of readdirSync(d, { withFileTypes: true })) {
      const p = join(d, e.name);
      if (e.isDirectory()) { if (e.name !== "node_modules" && !e.name.startsWith(".")) walk(p); }
      else if (/\.(js|mjs|cjs)$/.test(e.name) && re.test(readFileSync(p, "utf8"))) out.push(p);
    }
  };
  walk(dir);
  return out;
}

const rel = (p) => relative(projectRoot, p).split(sep).join("/");
const hasRustRef = (text) => SPEC_RE.test(text) || /rust-runtime\/[^/"'`]+\.js|rust\/[^/"'`]+\/index\.cjs/.test(text);
SPEC_RE.lastIndex = 0;

const neededCrates = [
  "claude-cli-version", "model-markers", "nous", "open-sse-config",
  "provider-capabilities", "provider-models", "provider-pricing",
  "provider-registry", "thinking-levels", "translator-formats",
  // src/shared + src/i18n crates reached by client components via
  // src/shared/utils/cn.js, Avatar, i18n config, etc.
  "i18n", "shared-constants", "shared-utils",
];

const crateImporters = {};
for (const crate of neededCrates) {
  const re = new RegExp(`rust-runtime/${crate.replace(/-/g, "\\-")}\\.js|rust/${crate.replace(/-/g, "\\-")}/index\\.cjs`);
  crateImporters[crate] = grepFiles(join(projectRoot, "open-sse"), re)
    .concat(grepFiles(join(projectRoot, "src"), re))
    .map(rel);
}

// ---- 2. impl set: importer files + transitive rust-delegating deps ---------
const implSet = new Set(Object.values(crateImporters).flat());

function baselineOf(relPath) {
  try {
    return execSync(`git show ${baselineCommit}:js/9router/${relPath}`, { cwd: repoRoot, encoding: "utf8", maxBuffer: 32 * 1024 * 1024 });
  } catch { return null; }
}

function resolveSpec(spec, fromRel) {
  // returns project-relative posix path or null
  let p = null;
  if (spec.startsWith(".")) p = resolve(dirname(join(projectRoot, fromRel)), spec);
  else if (spec.startsWith("open-sse/")) p = join(projectRoot, spec);
  else if (spec.startsWith("@/")) p = join(projectRoot, "src", spec.slice(2));
  else return null;
  for (const ext of ["", ".js", ".mjs", ".cjs", ".jsx", "/index.js"]) {
    const cand = p + ext;
    try { if (existsSync(cand) && statSync(cand).isFile()) return rel(cand); } catch {}
  }
  return null;
}

// fixpoint: baseline imports of impl files that hit rust-delegating files
let grew = true;
while (grew) {
  grew = false;
  for (const f of [...implSet]) {
    const base = baselineOf(f);
    if (base == null) continue;
    for (const m of base.matchAll(IMP_RE)) {
      const t = resolveSpec(m[2], f);
      if (!t || implSet.has(t)) continue;
      const cur = join(projectRoot, t);
      try {
        if (hasRustRef(readFileSync(cur, "utf8"))) { implSet.add(t); grew = true; }
      } catch {}
    }
  }
}

// ---- 3. write impl files -----------------------------------------------------
function posixRel(fromDir, toFile) {
  let r = relative(fromDir, toFile).split(sep).join("/");
  if (!r.startsWith(".")) r = "./" + r;
  return r;
}

rmSync(implRoot, { recursive: true, force: true });
mkdirSync(implRoot, { recursive: true });

const missing = [];
for (const f of [...implSet].sort()) {
  const base = baselineOf(f);
  if (base == null) { missing.push(f); continue; }
  const implDir = join(implRoot, dirname(f));
  mkdirSync(implDir, { recursive: true });
  let out = base;
  out = out.replace(IMP_RE, (m, pre, spec) => {
    const t = resolveSpec(spec, f);
    if (!t) return m;
    if (implSet.has(t)) {
      return `${pre}"${posixRel(implDir, join(implRoot, t))}"`;
    }
    // plain JS target: point at the real file (impl dir is deeper, so always rewrite)
    const realAbs = join(projectRoot, t);
    return `${pre}"${posixRel(implDir, realAbs)}"`;
  });
  // node builtins have no browser equivalent — point them at the stubs in
  // rust-runtime/browser/ (node-os.js, node-module.js).
  for (const builtin of ["os", "module"]) {
    const stub = join(browserDir, `node-${builtin}.js`);
    const reFrom = new RegExp(`(from\\s+|require\\(\\s*)["']${builtin}["']`, "g");
    out = out.replace(reFrom, `$1"${posixRel(implDir, stub)}"`);
  }
  // node:crypto is not browser-safe. apiKey.js only uses
  // crypto.createHmac("sha256", k).update(m).digest("hex") — route it through
  // the pure-JS sha256.js helper that ships next to the browser/ fallbacks.
  if (/from\s+["']crypto["']|require\(\s*["']crypto["']\s*\)/.test(out)) {
    const shaRel = posixRel(implDir, join(browserDir, "sha256.js"));
    out = out.replace(/import\s+crypto\s+from\s+["']crypto["'];?/,
      `import _cryptoBrowser from "${shaRel}";\n` +
      `const _hmacSha256Hex = (k, m) => _cryptoBrowser.toHex(_cryptoBrowser.hmacSha256(k, m));`);
    out = out.replace(/crypto\s*\.\s*createHmac\(\s*["']sha256["']\s*,\s*([\s\S]*?)\)\s*\.\s*update\(\s*([\s\S]*?)\)\s*\.\s*digest\(\s*["']hex["']\s*\)/g,
      "_hmacSha256Hex($1, $2)");
  }
  writeFileSync(join(implRoot, f), out);
}
if (missing.length) console.log("[sync-browser-impls] WARN no baseline for:\n  " + missing.join("\n  "));

// ---- 4. browser/<crate>.js --------------------------------------------------
// Inline the app version into the node:module stub.
const pkgVersion = JSON.parse(readFileSync(join(projectRoot, "package.json"), "utf8")).version;
writeFileSync(join(browserDir, "node-module.js"),
  `// Generated by scripts/sync-browser-impls.mjs — do not edit.\n` +
  `// Browser stub for node:module's createRequire (package.json version only).\n\n` +
  `const VERSION = ${JSON.stringify(pkgVersion)};\n\n` +
  `export function createRequire() {\n` +
  `  return (specifier) => {\n` +
  `    if (specifier.endsWith("package.json")) return { version: VERSION };\n` +
  `    throw new Error(\`createRequire is not available in the browser (requested: \${specifier})\`);\n` +
  `  };\n` +
  `}\n`);

for (const entry of readdirSync(browserDir)) {
  if (entry === "impl" || entry === "sha256.js" || entry === "node-os.js" || entry === "node-module.js") continue;
  const base = entry.replace(/\.js$/, "");
  if (!neededCrates.includes(base)) rmSync(join(browserDir, entry));
}

for (const crate of neededCrates) {
  const files = (crateImporters[crate] || []).filter((f) => implSet.has(f));
  if (files.length === 0) { console.log(`[sync-browser-impls] WARN no impl files for ${crate}`); continue; }
  const imports = files.map((f, i) => `import * as _m${i} from "./impl/${f}";`).join("\n");
  const merged = files.map((_, i) => `_m${i}`).join(", ");
  const star = files.map((f) => `export * from "./impl/${f}";`).join("\n");
  const content =
    `// Generated by scripts/sync-browser-impls.mjs — do not edit.\n` +
    `// Browser fallback for rust/${crate}: baseline JS impls of the ported modules.\n` +
    imports + "\n" +
    `const _merged = Object.assign({}, ${merged});\n` +
    `export default _merged;\n` +
    star + "\n";
  writeFileSync(join(browserDir, `${crate}.js`), content);
}

console.log(`[sync-browser-impls] ${implSet.size} impl files, ${neededCrates.length} crate fallbacks`);
