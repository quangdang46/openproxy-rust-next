//! OpenCode free-tier client-fingerprint helpers — real Rust port of the pure
//! slice of 9router `open-sse/utils/opencodeFingerprint.js`:
//! `fingerprintToolKey`, `concealFingerprintToolNames`,
//! `appendMissingFingerprintTools`, `retargetToolChoice`,
//! `aliasHistoryToolCalls`, `restoreToolNames`.
//!
//! Reference behavior: the preserved original behind the JS wrapper
//! (`js/9router/open-sse/utils/opencodeFingerprint.js` →
//! `rust/opencode-fingerprint/index.cjs`).
//!
//! Request/response flow (see the JS module header): free-tier upstream gates
//! on OpenCode's own `read`/`shell` tool declarations plus a `<env>` system
//! marker. [`conceal_fingerprint_tool_names`] renames caller tools that
//! collide with a fingerprint name (or match `/terminal/i`) under aliases and
//! returns the [`ToolAliasMap`] needed to restore them; the `retarget` /
//! `alias_history` helpers rewrite `tool_choice` and prior-turn tool calls to
//! the sent (aliased) names; [`restore_tool_names`] maps response payloads
//! back to the caller's original names.
//!
//! ## JS-semantics port
//!
//! `src/port.rs` is the always-compiled implementation: it reproduces the JS
//! originals' coercion semantics (`String(name ?? "")`, `js_truthy`, UTF-16
//! code-unit comparisons, `$map`/`$utf16`/`$passthrough` wire markers) on
//! plain `serde_json::Value`s. The typed API below is a thin, honest layer
//! over it — see "Documented divergences".
//!
//! ## Documented divergences (`INTENTIONAL_CHANGE` candidates)
//!
//! - **`fingerprint_tool_key` takes `&str`.** JS accepts any value and runs
//!   `String(name ?? "")` (numbers, booleans, arrays, objects, lone-surrogate
//!   `$utf16` strings). The typed API is for tool *names*; non-string JS
//!   inputs collapse to `""`-equivalent results in recorded replay and are
//!   skipped there. Returns `None` where JS returns `""`.
//! - **`flat` is `bool`.** JS truthiness (`js_truthy`) applies to arbitrary
//!   values; real callers pass booleans. `true` = Responses-style flat tools.
//! - **`ToolAliasMap` is an ordered pair list**, not a `HashMap`: JS `Map`
//!   keys may be non-strings (numbers, `$utf16` strings) and `Map.set`
//!   last-wins semantics are preserved. Lookups inside the port use the
//!   scaffold's SameValueZero comparison.
//! - **Identity is `Option`, not reference equality.** Where the JS original
//!   returns its input unchanged (`conceal` passthrough tools, `restore`
//!   no-change), the typed API returns `None`/empty fields so the caller keeps
//!   its own value — there is no shared-mutation channel.
//! - **Mutation plans are values.** `append_missing_fingerprint_tools`
//!   returns `{ appended, added }` (the JS adapter pushes `added` onto the
//!   caller's array); `alias_history_tool_calls` returns `{ input, messages }`
//!   with `None` for untouched keys (the adapter assigns non-`None` fields);
//!   `retarget_tool_choice` returns `Some(new_tool_choice)` or `None`.
//! - **js_only exports stay JS-side** (unchanged from the scaffold):
//!   `applyEnvFingerprint` (process.env/os-bound `<env>` prompt),
//!   `applyFingerprintTools` (orchestrator + `WeakMap`),
//!   `recordRenamedToolNames`/`takeRenamedToolNames` (identity-keyed
//!   `WeakMap`), `OPENCODE_FINGERPRINT_TOOLS`, `GATED_TOOL_NAME_RE`.
//! - **Plain JSON only inside `Value`s.** Wire markers that appear *inside*
//!   body arguments (`$utf16` strings, `$undefined` fields, …) are honored by
//!   the port exactly as in the scaffold; a typed caller holding ordinary
//!   JSON simply never produces them.
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,napi}.rs` + `index.cjs` are the rust-anything
//! JS-semantics scaffold, compiled only under the non-default `napi-compat`
//! feature so the JS wrapper keeps working during the transition.
//! `src/port.rs` is shared: it is the real implementation used by both the
//! typed API and the scaffold.

use serde_json::{Map, Value};

// `js`/`port` are pure (serde_json + js-bridge only) and always compiled —
// the typed API is built on `port`.
mod js;
mod port;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod utf16;

// ---- ToolAliasMap -------------------------------------------------------------

/// Rename map produced by [`conceal_fingerprint_tool_names`] and consumed by
/// [`retarget_tool_choice`], [`alias_history_tool_calls`] and
/// [`restore_tool_names`].
///
/// Mirrors the JS `Map` built during request-side tool concealment:
/// insertion-ordered `[(sent_name, original_name), …]` pairs. `insert`
/// overwrites an existing key like `Map.set` (first position kept, value
/// replaced). Keys/values are arbitrary JSON values because JS `Map` keys
/// are not restricted to strings (the port compares them with
/// SameValueZero semantics).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolAliasMap {
    entries: Vec<(Value, Value)>,
}

impl ToolAliasMap {
    /// Empty map — equivalent to passing `null`/`undefined`/empty `Map` to
    /// the JS functions (they all early-return on size 0).
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// `true` when empty.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Look up `key` (plain-JSON equality; the port's internal lookups use
    /// the JS SameValueZero comparison on the wire form).
    pub fn get(&self, key: &Value) -> Option<&Value> {
        self.entries
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    /// `Map.set` semantics: overwrite the value when `key` is already
    /// present (keeping its original position), else append.
    pub fn insert(&mut self, key: Value, value: Value) {
        if let Some(slot) = self.entries.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = value;
        } else {
            self.entries.push((key, value));
        }
    }

    /// Iterate `(key, value)` pairs in insertion order.
    pub fn iter(&self) -> impl Iterator<Item = (&Value, &Value)> {
        self.entries.iter().map(|(k, v)| (k, v))
    }

    /// Build from `(key, value)` pairs; later duplicates overwrite earlier
    /// ones like repeated `Map.set` calls.
    pub fn from_pairs<I>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (Value, Value)>,
    {
        let mut map = Self::new();
        for (k, v) in pairs {
            map.insert(k, v);
        }
        map
    }

    /// Wire form consumed by `src/port.rs` (`{"$map":[[k,v],…]}`).
    fn to_wire(&self) -> Value {
        let entries: Vec<Value> = self
            .entries
            .iter()
            .map(|(k, v)| Value::Array(vec![k.clone(), v.clone()]))
            .collect();
        let mut o = Map::new();
        o.insert("$map".into(), Value::Array(entries));
        Value::Object(o)
    }

    /// Decode the `{"$map":[[k,v],…]}` wire form (used by the typed wrappers
    /// and by recorded-case replay).
    pub(crate) fn from_wire(v: &Value) -> Option<Self> {
        let entries = v
            .as_object()
            .filter(|o| o.len() == 1)
            .and_then(|o| o.get("$map"))?
            .as_array()?;
        let mut map = Self::new();
        for pair in entries {
            let arr = pair.as_array()?;
            if arr.len() != 2 {
                return None;
            }
            map.insert(arr[0].clone(), arr[1].clone());
        }
        Some(map)
    }
}

impl TryFrom<&Value> for ToolAliasMap {
    type Error = ();
    /// Decode the `{"$map":[[k,v],…]}` wire form produced by the JS bridge.
    fn try_from(v: &Value) -> Result<Self, Self::Error> {
        Self::from_wire(v).ok_or(())
    }
}

// ---- shared decode helpers -----------------------------------------------------

/// The port's identity-passthrough sentinel (`{"$passthrough":true}`).
fn is_passthrough(v: &Value) -> bool {
    v.as_object()
        .is_some_and(|o| o.len() == 1 && o.contains_key("$passthrough"))
}

fn null_to_none(v: &Value) -> Option<Value> {
    (!v.is_null()).then(|| v.clone())
}

// ---- typed API -----------------------------------------------------------------

/// `fingerprintToolKey(name)` — the fingerprint name (`"read"`/`"shell"`)
/// when `name` is exactly one, `None` otherwise.
///
/// JS: `String(name ?? "")`, trimmed, compared on UTF-16 code units.
pub fn fingerprint_tool_key(name: &str) -> Option<String> {
    match port::fingerprint_tool_key(&Value::String(name.to_string())) {
        Ok(Value::String(s)) if !s.is_empty() => Some(s),
        _ => None,
    }
}

/// Result of [`conceal_fingerprint_tool_names`].
pub struct ConcealedTools {
    /// Replacement `tools` array, or `None` when the JS original returns the
    /// input unchanged (non-array or empty input).
    pub tools: Option<Value>,
    /// Rename map: sent (aliased) name → caller's original name. Empty when
    /// nothing was renamed.
    pub map: ToolAliasMap,
}

/// `concealFingerprintToolNames(tools)` → `{ tools, map }`.
///
/// Renames caller tools that collide with a fingerprint name
/// (`read`/`shell`, adopting OpenCode's exact definition in place when the
/// schema allows) or whose name matches `/terminal/i` (gated upstream with
/// 429). Returns `tools: None` + empty map for non-array/empty input.
pub fn conceal_fingerprint_tool_names(tools: &Value) -> Result<ConcealedTools, String> {
    let out = port::conceal_fingerprint_tool_names(tools)?;
    let o = out.as_object().ok_or("conceal: non-object result")?;
    let tools = match o.get("tools") {
        Some(v) if is_passthrough(v) => None,
        Some(v) => Some(v.clone()),
        None => None,
    };
    let map = o
        .get("map")
        .and_then(ToolAliasMap::from_wire)
        .unwrap_or_default();
    Ok(ConcealedTools { tools, map })
}

/// Result of [`append_missing_fingerprint_tools`].
pub struct AppendedFingerprintTools {
    /// Names of the OpenCode tools appended, in declaration order.
    pub appended: Vec<String>,
    /// Tool definition objects to append (flat Responses shape when `flat`,
    /// chat `{type:"function",function:{…}}` shape otherwise).
    pub added: Vec<Value>,
}

/// `appendMissingFingerprintTools(tools, flat)` → `{ appended, added }`.
///
/// JS mutates: the adapter pushes `added` onto the caller's `tools` array
/// and returns `appended`. Non-array `tools` yields empty lists.
pub fn append_missing_fingerprint_tools(
    tools: &Value,
    flat: bool,
) -> Result<AppendedFingerprintTools, String> {
    let out = port::append_missing_fingerprint_tools(tools, &Value::Bool(flat))?;
    let o = out.as_object().ok_or("append: non-object result")?;
    let appended = o
        .get("appended")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let added = o
        .get("added")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    Ok(AppendedFingerprintTools { appended, added })
}

/// `retargetToolChoice(body, map)` → the new `tool_choice` value, or `None`
/// when JS leaves `body.tool_choice` untouched (non-object body, empty map,
/// or no aliased name to point at).
///
/// JS mutates: the adapter assigns the returned value to `body.tool_choice`.
pub fn retarget_tool_choice(
    body: &Value,
    map: &ToolAliasMap,
) -> Result<Option<Value>, String> {
    match port::retarget_tool_choice(body, &map.to_wire())? {
        Value::Null => Ok(None),
        v => Ok(Some(v)),
    }
}

/// Result of [`alias_history_tool_calls`].
pub struct AliasedHistory {
    /// Replacement `body.input` (Responses `function_call` items), or `None`
    /// when untouched.
    pub input: Option<Value>,
    /// Replacement `body.messages` (chat `tool_calls`), or `None` when
    /// untouched.
    pub messages: Option<Value>,
}

/// `aliasHistoryToolCalls(body, map)` → `{ input, messages }`.
///
/// JS mutates: the adapter assigns each non-null field onto `body`.
pub fn alias_history_tool_calls(
    body: &Value,
    map: &ToolAliasMap,
) -> Result<AliasedHistory, String> {
    let out = port::alias_history_tool_calls(body, &map.to_wire())?;
    let o = out.as_object().ok_or("alias: non-object result")?;
    Ok(AliasedHistory {
        input: o.get("input").and_then(null_to_none),
        messages: o.get("messages").and_then(null_to_none),
    })
}

/// `restoreToolNames(payload, map)` → the payload with caller tool names
/// restored, or `None` when nothing changed (JS returns the input unchanged).
///
/// Handles Claude `content_block_start`/`content[]`, OpenAI chat
/// `choices[].delta|message.tool_calls[].function.name`, and Responses
/// `output[]`/`item` `function_call` shapes, recursively.
pub fn restore_tool_names(
    payload: &Value,
    map: &ToolAliasMap,
) -> Result<Option<Value>, String> {
    match port::restore_tool_names(payload, &map.to_wire())? {
        v if is_passthrough(&v) => Ok(None),
        v => Ok(Some(v)),
    }
}
