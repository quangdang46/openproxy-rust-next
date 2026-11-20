// Migration registry — append new entries when schema changes.
// Each migration: { version: number, name: string, up(db): void }
// Versions MUST be unique and monotonically increasing.
import { createRequire } from "node:module";
import m001 from "./001-initial.js";

const require = createRequire(import.meta.url);
const rustMigrations = require("../../../../../../rust/db-migrations/index.cjs");

export const MIGRATIONS = [m001].sort((a, b) => a.version - b.version);

// latestVersion is ported to Rust (rust/db-migrations). The JS
// implementation is disabled; errors from Rust propagate to callers.
export function latestVersion() {
  return rustMigrations.latestVersion();
}
