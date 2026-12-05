import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustGitbookConstants = require("../../../../rust/gitbook-constants/index.cjs");

export const DEFAULT_LANG = "en";

export const LANGUAGES = [
  { code: "en", name: "English", native: "English", flag: "🇺🇸" },
  { code: "vi", name: "Vietnamese", native: "Tiếng Việt", flag: "🇻🇳" },
  { code: "zh-CN", name: "Chinese (Simplified)", native: "简体中文", flag: "🇨🇳" },
  { code: "es", name: "Spanish", native: "Español", flag: "🇪🇸" },
  { code: "ja", name: "Japanese", native: "日本語", flag: "🇯🇵" }
];

export const LANG_CODES = LANGUAGES.map(l => l.code);

// Rust port: rust/gitbook-constants. The JS body is disabled; Rust errors propagate.
export function isValidLang(code) {
  return rustGitbookConstants.isValidLang(code);
}

// Rust port: rust/gitbook-constants. The JS body is disabled; Rust errors propagate.
export function getLanguage(code) {
  return rustGitbookConstants.getLanguage(code);
}
