import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const rustI18n = require("../../../../rust/i18n/index.cjs");

export const LOCALES = [
  "en",
  "vi",
  "zh-CN",
  "zh-TW",
  "ja",
  "pt-BR",
  "pt-PT",
  "ko",
  "es",
  "de",
  "fr",
  "he",
  "ar",
  "ru",
  "pl",
  "cs",
  "nl",
  "tr",
  "uk",
  "tl",
  "id",
  "km",
  "th",
  "hi",
  "bn",
  "ur",
  "ro",
  "sv",
  "it",
  "el",
  "hu",
  "fi",
  "da",
  "no",
  "fa",
];
export const DEFAULT_LOCALE = "en";
export const LOCALE_COOKIE = "locale";

export const LOCALE_NAMES = {
  en: "English",
  vi: "Tiếng Việt",
  "zh-CN": "简体中文",
  "zh-TW": "繁體中文",
  ja: "日本語",
  "pt-BR": "Português (Brasil)",
  "pt-PT": "Português (Portugal)",
  ko: "한국어",
  es: "Español",
  de: "Deutsch",
  fr: "Français",
  he: "עברית",
  ar: "العربية",
  ru: "Русский",
  pl: "Polski",
  cs: "Čeština",
  nl: "Nederlands",
  tr: "Türkçe",
  uk: "Українська",
  tl: "Tagalog",
  id: "Indonesia",
  th: "ไทย",
  km: "ខ្មែរ",
  hi: "हिन्दी",
  bn: "বাংলা",
  ur: "اردو",
  ro: "Română",
  sv: "Svenska",
  it: "Italiano",
  el: "Ελληνικά",
  hu: "Magyar",
  fi: "Suomi",
  da: "Dansk",
  no: "Norsk",
  fa: "فارسی",
};

// Rust port: rust/i18n. The JS body is disabled; Rust errors propagate.
export function normalizeLocale(locale) {
  return rustI18n.normalizeLocale(locale);
}

// Rust port: rust/i18n. The JS body is disabled; Rust errors propagate.
export function isSupportedLocale(locale) {
  return rustI18n.isSupportedLocale(locale);
}
