import { createRequire } from "node:module";
import { DEFAULT_LANG } from "./languages";

const require = createRequire(import.meta.url);
const rustGitbookConstants = require("../../../../rust/gitbook-constants/index.cjs");

// Navigation structure, translations and slugs live inside the Rust port
// (rust/gitbook-constants); only the exported helpers below remain here.

// Translate one key for given language with fallback to default.
// Rust port: rust/gitbook-constants. The JS body is disabled; Rust errors propagate.
export function t(lang, key) {
  return rustGitbookConstants.t(lang, key);
}

// Build localized navigation for sidebar.
// Rust port: rust/gitbook-constants. The JS body is disabled; Rust errors propagate.
export function getNavigation(lang) {
  return rustGitbookConstants.getNavigation(lang);
}

// Static config (logo, urls, default English nav for backward compatibility).
export const DOCS_CONFIG = {
  title: "9Router Documentation",
  description: "Smart AI model router - Maximize subscriptions, minimize costs",
  logo: "9Router",
  appUrl: "https://9router.com",
  githubUrl: "https://github.com/decolua/9router",
  navigation: getNavigation(DEFAULT_LANG)
};
