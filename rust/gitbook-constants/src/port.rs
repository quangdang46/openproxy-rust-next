//! The Rust port of `gitbook/constants/`.
//!
//! Replace each `unimplemented!` with the port of the source function. Return `Err` where
//! the source throws or raises: the caller gets an error there too. After changing a
//! signature, run `rust-anything refresh` to regenerate the bindings. `rust-anything diff` checks
//! behavior against what the source recorded.

#![forbid(unsafe_code)]

use serde_json::{Map, Value, json};

const DEFAULT_LANG: &str = "en";

// ---------------------------------------------------------------------------
// Embedded data (gitbook/constants/languages.js, docsConfig.js NAV_STRUCTURE
// and TRANSLATIONS). Const exports (`LANGUAGES`, `LANG_CODES`, `DEFAULT_LANG`,
// `DOCS_CONFIG`) are not function exports; their data lives here.
// ---------------------------------------------------------------------------

fn languages() -> &'static Value {
    static LANGS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    LANGS.get_or_init(|| {
        json!([
            { "code": "en", "name": "English", "native": "English", "flag": "🇺🇸" },
            { "code": "vi", "name": "Vietnamese", "native": "Tiếng Việt", "flag": "🇻🇳" },
            { "code": "zh-CN", "name": "Chinese (Simplified)", "native": "简体中文", "flag": "🇨🇳" },
            { "code": "es", "name": "Spanish", "native": "Español", "flag": "🇪🇸" },
            { "code": "ja", "name": "Japanese", "native": "日本語", "flag": "🇯🇵" }
        ])
    })
}

fn lang_codes() -> Vec<String> {
    languages()
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|l| l.get("code").and_then(Value::as_str).map(str::to_string))
                .collect()
        })
        .unwrap_or_default()
}

fn nav_structure() -> &'static Value {
    static NAV: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    NAV.get_or_init(|| {
        json!([
            {
                "key": "gettingStarted",
                "items": [
                    { "key": "introduction", "slug": "" },
                    { "key": "quickStart", "slug": "getting-started/quick-start" },
                    { "key": "installation", "slug": "getting-started/installation" }
                ]
            },
            {
                "key": "providers",
                "items": [
                    { "key": "subscription", "slug": "providers/subscription" },
                    { "key": "cheap", "slug": "providers/cheap" },
                    { "key": "free", "slug": "providers/free" }
                ]
            },
            {
                "key": "features",
                "items": [
                    { "key": "smartRouting", "slug": "features/smart-routing" },
                    { "key": "combos", "slug": "features/combos" },
                    { "key": "quotaTracking", "slug": "features/quota-tracking" }
                ]
            },
            {
                "key": "integration",
                "items": [
                    { "key": "claudeCode", "slug": "integration/claude-code" },
                    { "key": "codex", "slug": "integration/codex" },
                    { "key": "cursor", "slug": "integration/cursor" },
                    { "key": "cline", "slug": "integration/cline" },
                    { "key": "roo", "slug": "integration/roo" },
                    { "key": "continue", "slug": "integration/continue" },
                    { "key": "otherTools", "slug": "integration/other-tools" }
                ]
            },
            {
                "key": "deployment",
                "items": [
                    { "key": "localhost", "slug": "deployment/localhost" },
                    { "key": "cloud", "slug": "deployment/cloud" }
                ]
            },
            {
                "key": "help",
                "items": [
                    { "key": "troubleshooting", "slug": "troubleshooting" },
                    { "key": "faq", "slug": "faq" }
                ]
            }
        ])
    })
}

fn translations() -> &'static Value {
    static T: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        json!({
            "en": {
                "gettingStarted": "Getting Started",
                "introduction": "Introduction",
                "quickStart": "Quick Start",
                "installation": "Installation",
                "providers": "Providers",
                "subscription": "Subscription (Maximize)",
                "cheap": "Cheap (Backup)",
                "free": "Free (Fallback)",
                "features": "Features",
                "smartRouting": "Smart Routing",
                "combos": "Combos & Fallback",
                "quotaTracking": "Quota Tracking",
                "integration": "Integration",
                "claudeCode": "Claude Code",
                "codex": "OpenAI Codex",
                "cursor": "Cursor",
                "cline": "Cline",
                "roo": "Roo",
                "continue": "Continue",
                "otherTools": "Other Tools",
                "deployment": "Deployment",
                "localhost": "Localhost",
                "cloud": "Cloud (VPS/Docker)",
                "help": "Help",
                "troubleshooting": "Troubleshooting",
                "faq": "FAQ",
                "goToApp": "Go to App",
                "selectLanguage": "Select Language",
                "onThisPage": "On this page"
            },
            "vi": {
                "gettingStarted": "Bắt đầu",
                "introduction": "Giới thiệu",
                "quickStart": "Bắt đầu nhanh",
                "installation": "Cài đặt",
                "providers": "Nhà cung cấp",
                "subscription": "Subscription (Tối đa hóa)",
                "cheap": "Giá rẻ (Dự phòng)",
                "free": "Miễn phí (Phương án cuối)",
                "features": "Tính năng",
                "smartRouting": "Định tuyến thông minh",
                "combos": "Combo & Fallback",
                "quotaTracking": "Theo dõi Quota",
                "integration": "Tích hợp",
                "claudeCode": "Claude Code",
                "codex": "OpenAI Codex",
                "cursor": "Cursor",
                "cline": "Cline",
                "roo": "Roo",
                "continue": "Continue",
                "otherTools": "Công cụ khác",
                "deployment": "Triển khai",
                "localhost": "Localhost",
                "cloud": "Cloud (VPS/Docker)",
                "help": "Trợ giúp",
                "troubleshooting": "Khắc phục sự cố",
                "faq": "Câu hỏi thường gặp",
                "goToApp": "Vào ứng dụng",
                "selectLanguage": "Chọn ngôn ngữ",
                "onThisPage": "Trên trang này"
            },
            "zh-CN": {
                "gettingStarted": "开始使用",
                "introduction": "简介",
                "quickStart": "快速开始",
                "installation": "安装",
                "providers": "提供商",
                "subscription": "订阅 (最大化)",
                "cheap": "低价 (备用)",
                "free": "免费 (兜底)",
                "features": "功能",
                "smartRouting": "智能路由",
                "combos": "组合与回退",
                "quotaTracking": "配额跟踪",
                "integration": "集成",
                "claudeCode": "Claude Code",
                "codex": "OpenAI Codex",
                "cursor": "Cursor",
                "cline": "Cline",
                "roo": "Roo",
                "continue": "Continue",
                "otherTools": "其他工具",
                "deployment": "部署",
                "localhost": "本地",
                "cloud": "云端 (VPS/Docker)",
                "help": "帮助",
                "troubleshooting": "故障排查",
                "faq": "常见问题",
                "goToApp": "前往应用",
                "selectLanguage": "选择语言",
                "onThisPage": "本页内容"
            },
            "es": {
                "gettingStarted": "Comenzar",
                "introduction": "Introducción",
                "quickStart": "Inicio rápido",
                "installation": "Instalación",
                "providers": "Proveedores",
                "subscription": "Suscripción (Maximizar)",
                "cheap": "Económico (Respaldo)",
                "free": "Gratis (Alternativa)",
                "features": "Funciones",
                "smartRouting": "Enrutamiento inteligente",
                "combos": "Combos y Fallback",
                "quotaTracking": "Seguimiento de cuota",
                "integration": "Integración",
                "claudeCode": "Claude Code",
                "codex": "OpenAI Codex",
                "cursor": "Cursor",
                "cline": "Cline",
                "roo": "Roo",
                "continue": "Continue",
                "otherTools": "Otras herramientas",
                "deployment": "Despliegue",
                "localhost": "Localhost",
                "cloud": "Nube (VPS/Docker)",
                "help": "Ayuda",
                "troubleshooting": "Solución de problemas",
                "faq": "Preguntas frecuentes",
                "goToApp": "Ir a la app",
                "selectLanguage": "Seleccionar idioma",
                "onThisPage": "En esta página"
            },
            "ja": {
                "gettingStarted": "はじめに",
                "introduction": "概要",
                "quickStart": "クイックスタート",
                "installation": "インストール",
                "providers": "プロバイダー",
                "subscription": "サブスクリプション (最大化)",
                "cheap": "格安 (バックアップ)",
                "free": "無料 (フォールバック)",
                "features": "機能",
                "smartRouting": "スマートルーティング",
                "combos": "コンボとフォールバック",
                "quotaTracking": "クォータ追跡",
                "integration": "連携",
                "claudeCode": "Claude Code",
                "codex": "OpenAI Codex",
                "cursor": "Cursor",
                "cline": "Cline",
                "roo": "Roo",
                "continue": "Continue",
                "otherTools": "その他のツール",
                "deployment": "デプロイ",
                "localhost": "ローカル",
                "cloud": "クラウド (VPS/Docker)",
                "help": "ヘルプ",
                "troubleshooting": "トラブルシューティング",
                "faq": "よくある質問",
                "goToApp": "アプリへ",
                "selectLanguage": "言語を選択",
                "onThisPage": "このページ"
            }
        })
    })
}

// ---------------------------------------------------------------------------
// JS semantics helpers
// ---------------------------------------------------------------------------

fn is_undefined(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.get("$undefined") == Some(&Value::Bool(true)))
}

/// JS `ToString` for the elements of `Array.prototype.join`/template use:
/// null and undefined become "", objects "[object Object]" (markers excepted).
fn elem_to_string(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(_) => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        Value::String(s) => s.clone(),
        Value::Array(a) => a.iter().map(elem_to_string).collect::<Vec<_>>().join(","),
        Value::Object(o) => {
            if is_undefined(v) {
                String::new()
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if o.len() == 1 {
                if let Some(n) = js_bridge::js::as_number(v) {
                    js_bridge::js::number_to_string(n)
                } else {
                    "[object Object]".to_string()
                }
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS `ToPropertyKey` for `obj[key]` bracket access (hint-string ToPrimitive).
fn prop_key(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Number(_) => js_bridge::js::as_number(v)
            .map(js_bridge::js::number_to_string)
            .unwrap_or_default(),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".to_string(),
        Value::Array(a) => a.iter().map(elem_to_string).collect::<Vec<_>>().join(","),
        Value::Object(o) => {
            if is_undefined(v) {
                "undefined".to_string()
            } else if let Some(units) = js_bridge::js::string_units(v) {
                String::from_utf16_lossy(&units)
            } else if o.len() == 1 {
                if let Some(n) = js_bridge::js::as_number(v) {
                    js_bridge::js::number_to_string(n)
                } else {
                    "[object Object]".to_string()
                }
            } else {
                "[object Object]".to_string()
            }
        }
    }
}

/// JS truthiness (`||`, `&&`, `!`).
fn js_truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(_) => js_bridge::js::as_number(v).is_some_and(|n| n != 0.0 && !n.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Object(_) => !is_undefined(v),
        Value::Array(_) => true,
    }
}

/// `LANG_CODES.includes(code)`: `Array.prototype.includes` uses SameValueZero —
/// no coercion, only an actual string equal to a code matches.
fn strict_string_eq(v: &Value, s: &str) -> bool {
    match v {
        Value::String(x) => x == s,
        Value::Object(_) => {
            js_bridge::js::string_units(v).is_some_and(|u| u == s.encode_utf16().collect::<Vec<u16>>())
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// Ports
// ---------------------------------------------------------------------------

/// Port of `t` (`gitbook/constants/docsConfig.js:217`).
pub fn t(lang: serde_json::Value, key: serde_json::Value) -> Result<serde_json::Value, String> {
    let tr = translations();
    let lang_key = prop_key(&lang);
    let key_key = prop_key(&key);

    // TRANSLATIONS[lang]?.[key]
    let first = tr
        .get(&lang_key)
        .filter(|v| !v.is_null() && !is_undefined(v))
        .and_then(|o| o.get(&key_key));
    if first.is_some_and(js_truthy) {
        // SAFETY-free: first is Option<&Value>; clone the matched value.
        return Ok(first.cloned().unwrap_or(Value::Null));
    }

    // TRANSLATIONS[DEFAULT_LANG][key]
    let fallback = tr.get(DEFAULT_LANG).and_then(|o| o.get(&key_key));
    if fallback.is_some_and(js_truthy) {
        return Ok(fallback.cloned().unwrap_or(Value::Null));
    }

    Ok(key)
}

/// Port of `getNavigation` (`gitbook/constants/docsConfig.js:222`).
pub fn get_navigation(lang: serde_json::Value) -> Result<serde_json::Value, String> {
    let nav = nav_structure();
    let sections = nav.as_array().cloned().unwrap_or_default();
    let mut out = Vec::with_capacity(sections.len());
    for section in &sections {
        let s_key = section.get("key").cloned().unwrap_or(Value::Null);
        let title = t(lang.clone(), s_key.clone())?;
        let items = section
            .get("items")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let mut mapped = Vec::with_capacity(items.len());
        for item in &items {
            let i_key = item.get("key").cloned().unwrap_or(Value::Null);
            let slug = item.get("slug").cloned().unwrap_or(Value::Null);
            let i_title = t(lang.clone(), i_key.clone())?;
            let mut m = Map::new();
            m.insert("key".to_string(), i_key);
            m.insert("slug".to_string(), slug);
            m.insert("title".to_string(), i_title);
            mapped.push(Value::Object(m));
        }
        let mut m = Map::new();
        m.insert("key".to_string(), s_key);
        m.insert("title".to_string(), title);
        m.insert("items".to_string(), Value::Array(mapped));
        out.push(Value::Object(m));
    }
    Ok(Value::Array(out))
}

/// Port of `isValidLang` (`gitbook/constants/languages.js:13`).
pub fn is_valid_lang(code: serde_json::Value) -> Result<serde_json::Value, String> {
    let ok = lang_codes().iter().any(|c| strict_string_eq(&code, c));
    Ok(Value::Bool(ok))
}

/// Port of `getLanguage` (`gitbook/constants/languages.js:17`).
pub fn get_language(code: serde_json::Value) -> Result<serde_json::Value, String> {
    let langs = languages();
    let arr = langs.as_array().cloned().unwrap_or_default();
    let found = arr
        .iter()
        .find(|l| {
            l.get("code")
                .and_then(Value::as_str)
                .is_some_and(|c| strict_string_eq(&code, c))
        })
        .or_else(|| arr.first());
    Ok(found.cloned().unwrap_or(Value::Null))
}
