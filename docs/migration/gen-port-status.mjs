#!/usr/bin/env node
// Generates docs/migration/PORT-STATUS.md — a per-crate port-status table for
// every crate under rust/, complementing rust/PORT_MAP.md (which only counts
// oracle-backed rust-anything units — currently ~4 of 300+).
//
// For each rust/<crate>/rust-anything.json this script extracts:
//   - unit:        the JS source unit the crate ports ("unit" field)
//   - fragment:    Status column of docs/migration/incoming/<crate>.md
//                  (VERIFIED / PARTIAL / UNKNOWN / MISMATCH /
//                  INTENTIONAL_CHANGE / RUST_PASS / BLOCKED; "—" if no fragment)
//   - ms_status:   Status column of the matching row in
//                  docs/migration/module-status.md ("—" if no row matches the
//                  crate's unit path). Used as the status source when no
//                  incoming fragment exists.
//   - typed_api:   true when src/lib.rs has no #[napi] attribute — i.e. the
//                  crate exposes a typed Rust API and the N-API surface lives
//                  in a thin shim (napi.rs / napi-compat), the shape produced
//                  by the "convert to real API" migration step
//   - napi_compat: true when Cargo.toml depends on napi-compat
//   - node_bin:    true when a compiled *.node binary exists in the crate dir
//
// Crates under rust/ without rust-anything.json (support crates such as
// js-bridge / openai-types) are listed separately.
//
// Usage:  node docs/migration/gen-port-status.mjs
// Output: docs/migration/PORT-STATUS.md (rewritten in place)

import { readdirSync, readFileSync, existsSync, writeFileSync, statSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const repoRoot = join(here, "..", "..");
const rustDir = join(repoRoot, "rust");
const incomingDir = join(here, "incoming");
const moduleStatusFile = join(here, "module-status.md");
const outFile = join(here, "PORT-STATUS.md");

const VALID_STATUSES = new Set([
  "VERIFIED",
  "PARTIAL",
  "UNKNOWN",
  "MISMATCH",
  "INTENTIONAL_CHANGE",
  "RUST_PASS",
  "BLOCKED",
  "js_only",
  "UNCOVERED",
]);

function readJsonSafe(path) {
  try {
    return JSON.parse(readFileSync(path, "utf8"));
  } catch {
    return null;
  }
}

// Extract the Status column (last cell) from the first table row of an
// incoming fragment. Fragments use `| ... | STATUS |` rows; the status word is
// one of VALID_STATUSES.
function fragmentStatus(crate) {
  const file = join(incomingDir, `${crate}.md`);
  if (!existsSync(file)) return null;
  const text = readFileSync(file, "utf8");
  for (const line of text.split(/\r?\n/)) {
    if (!line.trimStart().startsWith("|")) continue;
    if (/^\|[\s-|]+\|?$/.test(line.trim())) continue; // separator row
    const cells = line.split("|").map((c) => c.trim());
    // cells[0] is "" before the leading |; last meaningful cell is the status
    for (let i = cells.length - 1; i >= 1; i--) {
      const cell = cells[i].replace(/`/g, "");
      if (VALID_STATUSES.has(cell)) return cell;
    }
  }
  return null;
}

// Parse docs/migration/module-status.md into [{path, status}] rows. The first
// cell's first backticked span is the JS unit path; the last cell is the
// status word.
function parseModuleStatus() {
  if (!existsSync(moduleStatusFile)) return [];
  const rows = [];
  for (const line of readFileSync(moduleStatusFile, "utf8").split(/\r?\n/)) {
    const t = line.trim();
    if (!t.startsWith("|") || /^\|[\s-|]+\|?$/.test(t)) continue;
    const cells = t.split("|").map((c) => c.trim());
    const first = cells[1] || "";
    const m = first.match(/`([^`]+)`/);
    if (!m) continue;
    const last = (cells[cells.length - 2] || "").replace(/`/g, "");
    if (!VALID_STATUSES.has(last)) continue;
    rows.push({ path: m[1], status: last });
  }
  return rows;
}

const normPath = (p) =>
  p
    .replace(/`/g, "")
    .replace(/\s*\(.*$/, "")
    .trim()
    .replace(/[\\/]+$/, "")
    .replace(/\.(js|jsx|ts|tsx|mjs|cjs)$/i, "")
    .toLowerCase();

// Match a crate unit to a module-status row. Normalized exact match, or the
// row path sitting *under* the unit directory (e.g. unit `open-sse/lib/` vs
// row `open-sse/lib/deepseek-pow{,-hash}.js`). The reverse — inheriting a
// parent dir row — is rejected: module-status rows are per-unit (the
// parenthetical names the ported exports), so `src/app/api/cli-tools/`
// (`resolveCliApiKey`) must NOT be inherited by sibling `codex-profiles`.
function moduleStatusFor(unit, msRows) {
  if (!unit || unit === "—") return null;
  const u = normPath(unit);
  if (!u) return null;
  let prefix = null;
  let prefixLen = -1;
  for (const r of msRows) {
    const p = normPath(r.path);
    if (!p) continue;
    if (p === u) return r.status; // exact wins immediately
    if (p.startsWith(u + "/") && p.length > prefixLen) {
      prefixLen = p.length;
      prefix = r.status;
    }
  }
  return prefix;
}

function hasNapiInLib(crateDir) {
  const lib = join(crateDir, "src", "lib.rs");
  if (!existsSync(lib)) return null; // unknown
  return readFileSync(lib, "utf8").includes("#[napi");
}

function hasNapiCompat(crateDir) {
  const toml = join(crateDir, "Cargo.toml");
  if (!existsSync(toml)) return false;
  return /napi[-_]compat/.test(readFileSync(toml, "utf8"));
}

function hasNodeBin(crateDir) {
  try {
    return readdirSync(crateDir).some((f) => f.endsWith(".node"));
  } catch {
    return false;
  }
}

function tierOf({ status, typedApi, nodeBin }) {
  if (status === "RUST_PASS") {
    if (typedApi === true && nodeBin) return "ported";
    if (typedApi === true) return "rust-pass-no-binary";
    if (nodeBin) return "rust-pass-scaffold";
    return "rust-pass-scaffold-no-binary";
  }
  if (status === "PARTIAL") return "partial";
  if (status === "BLOCKED") return "blocked";
  if (status) return status.toLowerCase().replace(/_/g, "-");
  return "no-status";
}

const TIER_ORDER = [
  "ported",
  "rust-pass-scaffold",
  "rust-pass-no-binary",
  "rust-pass-scaffold-no-binary",
  "partial",
  "blocked",
  "js-only",
  "uncovered",
  "no-status",
  "verified",
  "unknown",
  "mismatch",
  "intentional-change",
];

const msRows = parseModuleStatus();

const crates = [];
const supportCrates = [];

for (const name of readdirSync(rustDir).sort()) {
  const crateDir = join(rustDir, name);
  let isDir = false;
  try {
    isDir = statSync(crateDir).isDirectory();
  } catch {
    isDir = false;
  }
  const jsonPath = join(crateDir, "rust-anything.json");
  if (!isDir || !existsSync(jsonPath)) {
    if (isDir) supportCrates.push(name);
    continue;
  }
  const meta = readJsonSafe(jsonPath) || {};
  const unit = meta.unit ?? "—";
  const fragment = fragmentStatus(name);
  const msStatus = moduleStatusFor(unit, msRows);
  // effective status: incoming fragment wins; fall back to module-status row
  const status = fragment ?? msStatus;
  const napiInLib = hasNapiInLib(crateDir);
  const typedApi = napiInLib === null ? null : !napiInLib;
  const nodeBin = hasNodeBin(crateDir);
  crates.push({
    crate: name,
    unit,
    kind: meta.kind ?? "—",
    jsOnly: Array.isArray(meta.js_only) ? meta.js_only.length : 0,
    exports: Array.isArray(meta.exports) ? meta.exports.length : 0,
    fragment: fragment ?? "—",
    msStatus: msStatus ?? "—",
    status: status ?? "—",
    typedApi,
    napiCompat: hasNapiCompat(crateDir),
    nodeBin,
    tier: tierOf({ status, typedApi, nodeBin }),
  });
}

// Sort: tier order, then crate name
const rank = (t) => {
  const i = TIER_ORDER.indexOf(t);
  return i === -1 ? TIER_ORDER.length : i;
};
crates.sort((a, b) => rank(a.tier) - rank(b.tier) || a.crate.localeCompare(b.crate));

const counts = {};
for (const c of crates) counts[c.tier] = (counts[c.tier] || 0) + 1;

const yes = (v) => (v === null ? "?" : v ? "yes" : "no");

let md = `# PORT-STATUS — per-crate port status

Generated by \`node docs/migration/gen-port-status.mjs\` — do not edit by hand.
Regenerate after adding/converting crates.

This complements \`rust/PORT_MAP.md\`: \`rust-anything map\` only counts
oracle-backed units (recorded cases), which misses the converted real-API /
napi-compat crates that were verified by manual parity instead. This table
covers **every crate under \`rust/\`** regardless of oracle coverage.

## Summary

| Tier | Count | Meaning |
|------|------:|---------|
`;

const TIER_DESC = {
  ported: "status RUST_PASS + typed API + built .node — fully migrated",
  "rust-pass-scaffold":
    "status RUST_PASS but lib.rs still carries #[napi] — verified scaffold, not yet converted to a typed API",
  "rust-pass-no-binary":
    "status RUST_PASS + typed API but no .node binary — likely just not built locally",
  "rust-pass-scaffold-no-binary":
    "status RUST_PASS, scaffold-shaped, and no .node binary",
  partial: "status PARTIAL — some exports ported, rest js_only/blocked",
  blocked: "status BLOCKED — nothing portable (IO-bound js_only)",
  "js-only": "status js_only — verified nothing portable; JS remains the implementation",
  uncovered: "status UNCOVERED — assessed as not yet covered",
  "no-status": "no incoming fragment and no module-status row — untracked",
  verified: "status VERIFIED",
  unknown: "status UNKNOWN",
  mismatch: "status MISMATCH",
  "intentional-change": "status INTENTIONAL_CHANGE",
};
for (const t of TIER_ORDER) {
  if (!counts[t]) continue;
  md += `| \`${t}\` | ${counts[t]} | ${TIER_DESC[t] ?? t} |\n`;
}
md += `| **total crates** | **${crates.length}** | |\n\n`;
md += `Support crates without \`rust-anything.json\` (not port units): ${supportCrates.length} — ${supportCrates.join(", ") || "none"}.\n\n`;

// Discrepancies: incoming fragment status vs module-status row status.
const discrepancies = crates.filter(
  (c) => c.fragment !== "—" && c.msStatus !== "—" && c.fragment !== c.msStatus
);

md += `## Crates

| Crate | Unit | Kind | Exports | js_only | Fragment | Module-status | Typed API | napi-compat | .node | Tier |
|-------|------|------|--------:|--------:|----------|---------------|-----------|-------------|-------|------|
`;
for (const c of crates) {
  md += `| \`${c.crate}\` | \`${c.unit}\` | ${c.kind} | ${c.exports} | ${c.jsOnly} | ${c.fragment} | ${c.msStatus} | ${yes(c.typedApi)} | ${yes(c.napiCompat)} | ${yes(c.nodeBin)} | ${c.tier} |\n`;
}

md += `
## Column notes

- **Fragment** — last-column Status of \`docs/migration/incoming/<crate>.md\`
  (the per-crate behavioral-spec fragment). \`—\` = no fragment exists.
- **Module-status** — Status of the \`docs/migration/module-status.md\` row
  matching the crate's \`unit\` (normalized: case, trailing slashes,
  \`.js\`-style extensions and parenthetical notes ignored; a row path under
  the unit directory also matches, e.g. \`open-sse/lib/deepseek-pow*.js\` for
  unit \`open-sse/lib/\`). \`—\` = no matching row.
- **Status used for Tier** — Fragment when present, else Module-status.
- **Typed API** — \`no\` means \`src/lib.rs\` still carries \`#[napi]\`
  attributes (JS-semantics scaffold shape); \`yes\` means the N-API surface was
  moved to a thin shim and the crate exposes a typed Rust API. \`?\` = no
  \`src/lib.rs\` found.
- **napi-compat** — Cargo.toml depends on \`napi-compat\` (the compat bridge
  used by converted crates).
- **.node** — a compiled N-API binary (\`*.node\`) exists in the crate dir.
- **Tier** — see Summary. \`rust-pass-scaffold*\` rows are verified but still
  carry the generated \`#[napi]\` bindings in \`lib.rs\`; \`ported\` rows are
  the converted real-API crates.

## Fragment vs module-status discrepancies

Crates where the incoming fragment and the module-status row disagree
(${discrepancies.length}):

`;

if (discrepancies.length === 0) {
  md += `None.\n`;
} else {
  md += `| Crate | Unit | Fragment | Module-status |\n|-------|------|----------|---------------|\n`;
  for (const c of discrepancies) {
    md += `| \`${c.crate}\` | \`${c.unit}\` | ${c.fragment} | ${c.msStatus} |\n`;
  }
}

// Curated next-port-candidate analysis for the `partial` tier. Portable-LOC
// is the plan-unit LOC from rust-anything-plan.json (file-level crates use
// measured `wc -l` of the JS unit). Re-rank when the partial tier changes
// materially; regenerate this block by hand, the generator only re-emits it.
md += `
## Next candidates (partial tier, by portable-LOC)

Curated 2026-12-04 from the \`partial\` tier (${counts.partial ?? 0} crates). "Portable-LOC" is
the plan-unit LOC from \`docs/migration/rust-anything-plan.json\` (file-level
crates use measured \`wc -l\` of the JS unit). Ranked by size, then filtered
for units where remaining work is actually portable — most partial rows are
0-export route handlers or all-\`js_only\` IO units that cannot cross the
JSON bridge (see \`dod-audit-2026-12.md\` §4).

| # | Crate | Unit | Portable-LOC | Exports (ported/js_only) | Why it is (or isn't) a candidate |
|--:|-------|------|-------------:|--------------------------|----------------------------------|
| 1 | \`lib-db-repos\` | \`src/lib/db/repos/\` | 1,893 | 1 / 65 | Largest portable-in-principle mass: async SQLite CRUD. Only movable via a real Rust DB layer (final-architecture work), not the bridge. \`mergeWithDefaults\` already ported — but now duplicated by \`settings-repo\` (see its fragment). |
| 2 | \`lib-db\` | \`src/lib/db/\` | 789 | 1 / 14 | Driver-selection chain, fs, adapter lifecycle — same real-Rust DB front as #1. Pair them. |
| 3 | \`tailscale\` | \`src/lib/tunnel/tailscale/\` | 920 | 0 / 23 | Daemon control: execSync/spawn/sudo/fs probes — real-Rust only. Previously assessed js_only; stays JS until tunnel logic is rewritten. |
| 4 | \`tunnel-cloudflare\` | \`src/lib/tunnel/cloudflare/\` | 573 | 0 / 19 | Same as #3 (binary download, pid files, spawn). Bundle with tailscale/shared as one tunnel front. |
| 5 | \`executors-opencode\` | \`open-sse/executors/opencode.js\` | 546 | 0 / 5 | Executor class + module session Maps — js_only via class rule, but the \`executors-kiro\`/\`executors-devin_cli\` oracle pattern can extract pure helpers. Cheapest next executor-helper port. |
| 6 | \`hermes-settings\` | \`src/app/api/cli-tools/hermes-settings/\` | 676 | 26 / 6 | Mostly done (26 exports ported); remainder is fs.stat/readdir + Next route glue — low remaining value, finish or leave. |
| 7 | \`sse-antigravity-quota\` | \`src/sse/services/antigravityQuota.js\` | 318 | 2 / 4 | Quota-cache module state + async proxy/strike paths — partially portable with injected state; small. |
| 8 | \`i18n\` | \`src/i18n/\` | 356 | 2 / 5 | Locale getters/setters mutate module state (\`currentLocale\`) — portable only with a state-injection design; small win. |
| 9 | \`executors-commandcode\` | \`open-sse/executors/commandcode.js\` | 266 | 1 / 2 | 1 export ported; remainder is class + Response stream — same oracle-extraction pattern as #5. |
| 10 | \`mitm-dns\` | \`src/mitm/dns/\` | 244 | 0 / 10 | HOSTS-file + sudo/exec IO — real-Rust only; ties to the mitm/handlers front. |

Explicitly NOT candidates despite large portable-LOC:

- \`provider-registry-data\` (7,756 LOC, 149 js_only) — pure data literals
  (\`export default {…}\`); stays JS or becomes a generated data asset, not
  a port.
- \`cli-menus\` / \`cli-terminal-ui\` / \`cli-api\` (~3.1k LOC combined) —
  interactive TUI + HTTP client wrapper; CLI surface, out of backend
  scope per dod-audit §4.
- All \`api-*\` route-handler crates with 0 exports — \`next/server\`
  \`Response\` objects are unbridgeable (ADR-0003); they resolve only when
  the Rust backend replaces the Next server.
- \`stream\`, \`stream-handler\`, \`request-logger\`, \`debug-log\`,
  \`ollama-transform\` — TransformStream/fs/console-bound; js_only by
  nature.

Recommended order: (a) \`executors-opencode\` + \`executors-commandcode\`
pure-helper extraction (bridge-compatible, small, proven pattern);
(b) \`i18n\` + \`sse-antigravity-quota\` (small state-injection ports);
(c) \`src/lib/db/\` + \`src/lib/db/repos/\` as one real-Rust DB-layer front —
the single largest remaining portable mass and a hard DoD dependency.
`;

writeFileSync(outFile, md);
console.log(`wrote ${outFile}`);
console.log(`crates: ${crates.length}, support crates: ${supportCrates.length}`);
for (const t of TIER_ORDER) {
  if (counts[t]) console.log(`  ${t}: ${counts[t]}`);
}
