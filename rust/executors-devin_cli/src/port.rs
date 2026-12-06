//! The Rust port of `open-sse/executors/devin-cli.js` (pure helpers).
//!
//! Ported (verbatim semantics, recorded oracle = `oracle.mjs`, a staged copy of
//! the module-scope functions — the executor file exports only the class):
//!   `rpc`, `toMcpToolName`, `fromMcpToolName`, `extractClientToolResults`,
//!   `buildPromptText`, `extractResultText`.
//!
//! js_only (see rust-anything.json / fragment): `resolveDevinBin`,
//! `ensureClientToolsScript`, `buildClientToolsMcp` (fs write +
//! `process.execPath`), `resolveWorkspaceCwd` (`fs.existsSync`/`statSync`),
//! `DevinCliExecutor` (spawn/stdio/stream orchestration), `CLIENT_TOOLS_MCP_SCRIPT`
//! (static data consumed only by `ensureClientToolsScript`).

#![forbid(unsafe_code)]

use js_bridge::js::{
    content_string_or_json, is_undef, js_is_string, js_iterate, js_stringify, js_to_string,
    js_to_string_opt, js_trim, js_truthy, nullish, prop, results_set, same_key, strict_eq_str,
    string_text,
};
use serde_json::{Map, Value, json};

// ─── Ports ──────────────────────────────────────────────────────────────────

/// Port of `rpc` (`devin-cli.js:68`).
pub fn rpc(
    method: serde_json::Value,
    params: serde_json::Value,
    id: serde_json::Value,
) -> Result<serde_json::Value, String> {
    // { jsonrpc: "2.0", method, params } — undefined-valued keys are dropped
    // by JSON.stringify; `id` is only added when !== undefined.
    let mut out = String::from("{\"jsonrpc\":\"2.0\"");
    if let Some(s) = js_stringify(&method)? {
        out.push_str(",\"method\":");
        out.push_str(&s);
    }
    if let Some(s) = js_stringify(&params)? {
        out.push_str(",\"params\":");
        out.push_str(&s);
    }
    if !is_undef(&id)
        && let Some(s) = js_stringify(&id)?
    {
        out.push_str(",\"id\":");
        out.push_str(&s);
    }
    out.push_str("}\n");
    Ok(Value::String(out))
}

/// Port of `toMcpToolName` (`devin-cli.js:119`).
pub fn to_mcp_tool_name(name: serde_json::Value) -> Result<serde_json::Value, String> {
    const PREFIX: &str = "mcp_";
    if name.is_null() {
        return Err("Cannot read properties of null (reading 'startsWith')".into());
    }
    if is_undef(&name) {
        return Err("Cannot read properties of undefined (reading 'startsWith')".into());
    }
    let Some(units) = (if js_is_string(&name) {
        js_bridge::js::string_units(&name)
    } else {
        None
    }) else {
        return Err("name.startsWith is not a function".into());
    };
    let prefix_units = js_bridge::utf16::units(PREFIX);
    if units.starts_with(&prefix_units) {
        return Ok(name);
    }
    let mut joined = prefix_units;
    joined.extend_from_slice(&units);
    Ok(js_bridge::js::utf16_string(&joined))
}

/// Port of `fromMcpToolName` (`devin-cli.js:122`).
pub fn from_mcp_tool_name(name: serde_json::Value) -> Result<serde_json::Value, String> {
    const PREFIX: &str = "mcp_";
    if name.is_null() {
        return Err("Cannot read properties of null (reading 'startsWith')".into());
    }
    if is_undef(&name) {
        return Err("Cannot read properties of undefined (reading 'startsWith')".into());
    }
    let Some(units) = (if js_is_string(&name) {
        js_bridge::js::string_units(&name)
    } else {
        None
    }) else {
        return Err("name.startsWith is not a function".into());
    };
    let prefix_units = js_bridge::utf16::units(PREFIX);
    if units.starts_with(&prefix_units) {
        return Ok(js_bridge::js::utf16_string(&units[prefix_units.len()..]));
    }
    Ok(name)
}

/// `mcpName` result-object insert: `results[mcpName] = v` on a plain object.
/// Port of `extractClientToolResults` (`devin-cli.js:152`).
pub fn extract_client_tool_results(
    messages: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let items = js_iterate(&messages)?;
    // idToMcpName: JS Map, insertion order, SameValueZero keys.
    let mut id_to_mcp: Vec<(Value, Value)> = Vec::new();
    let mut results = Map::new();

    for m in &items {
        // m?.role — primitives box, null/undefined throw.
        if matches!(m, Value::Null) || is_undef(m) {
            // `m?.` optional chaining: null/undefined short-circuit, no throw.
            continue;
        }
        let role = prop(m, "role");
        let is_assistant = strict_eq_str(role, "assistant");
        let is_tool = strict_eq_str(role, "tool");
        let is_user = strict_eq_str(role, "user");

        if is_assistant {
            if let Some(Value::Array(tool_calls)) = prop(m, "tool_calls") {
                for tc in tool_calls {
                    if matches!(tc, Value::Null) || is_undef(tc) {
                        continue; // tc?.function?.name — optional chain
                    }
                    // tc?.function?.name || tc?.name
                    let fname = prop(tc, "function").and_then(|f| prop(f, "name"));
                    let tname = prop(tc, "name");
                    let name = match fname {
                        Some(v) if js_truthy(v) => v,
                        _ => match tname {
                            Some(v) if js_truthy(v) => v,
                            _ => continue,
                        },
                    };
                    let id = prop(tc, "id");
                    if let Some(idv) = id
                        && js_truthy(idv)
                    {
                        // toMcpToolName(name) may throw — propagate.
                        let mcp = to_mcp_tool_name(name.clone())?;
                        // Map.set — replace existing key.
                        if let Some(existing) = id_to_mcp.iter_mut().find(|(k, _)| same_key(k, idv))
                        {
                            existing.1 = mcp;
                        } else {
                            id_to_mcp.push((idv.clone(), mcp));
                        }
                    }
                }
            }
            // Claude-style tool_use blocks in content
            if let Some(Value::Array(content)) = prop(m, "content") {
                for b in content {
                    if matches!(b, Value::Null) || is_undef(b) {
                        continue;
                    }
                    if strict_eq_str(prop(b, "type"), "tool_use") {
                        let bid = prop(b, "id");
                        let bname = prop(b, "name");
                        if let (Some(idv), Some(namev)) = (bid, bname)
                            && js_truthy(idv)
                            && js_truthy(namev)
                        {
                            let mcp = to_mcp_tool_name(namev.clone())?;
                            if let Some(existing) =
                                id_to_mcp.iter_mut().find(|(k, _)| same_key(k, idv))
                            {
                                existing.1 = mcp;
                            } else {
                                id_to_mcp.push((idv.clone(), mcp));
                            }
                        }
                    }
                }
            }
        }
        if is_tool
            && let Some(tcid) = prop(m, "tool_call_id")
            && js_truthy(tcid)
            && let Some((_, mcp)) = id_to_mcp.iter().find(|(k, _)| same_key(k, tcid))
            && let Some(key) = string_text(mcp)
        {
            let val = content_string_or_json(prop(m, "content"))?;
            results_set(&mut results, &key, val);
        }
        if is_user && let Some(Value::Array(content)) = prop(m, "content") {
            for b in content {
                if matches!(b, Value::Null) || is_undef(b) {
                    continue;
                }
                if strict_eq_str(prop(b, "type"), "tool_result")
                    && let Some(tuid) = prop(b, "tool_use_id")
                    && js_truthy(tuid)
                    && let Some((_, mcp)) = id_to_mcp.iter().find(|(k, _)| same_key(k, tuid))
                    && let Some(key) = string_text(mcp)
                {
                    let val = content_string_or_json(prop(b, "content"))?;
                    results_set(&mut results, &key, val);
                }
            }
        }
    }
    Ok(Value::Object(results))
}

/// Port of `buildPromptText` (`devin-cli.js:252`).
pub fn build_prompt_text(messages: serde_json::Value) -> Result<serde_json::Value, String> {
    let items = js_iterate(&messages)?;
    let mut lines: Vec<String> = Vec::new();

    for m in &items {
        // m.role — null/undefined m throws (for..of can yield them).
        if matches!(m, Value::Null) || is_undef(m) {
            return Err(format!(
                "Cannot read properties of {} (reading 'role')",
                if matches!(m, Value::Null) {
                    "null"
                } else {
                    "undefined"
                }
            ));
        }
        let role_raw = prop(m, "role");
        let role = match role_raw {
            Some(v) if js_truthy(v) => js_to_string(v),
            _ => "user".to_string(),
        };
        let role: &str = &role;

        let mut text = String::new();
        let content = prop(m, "content");
        if let Some(c) = content {
            if js_is_string(c) {
                text = string_text(c).unwrap_or_default();
            } else if let Value::Array(parts) = c {
                for p in parts {
                    if matches!(p, Value::Null) || is_undef(p) {
                        continue;
                    }
                    if !matches!(p, Value::Object(_)) {
                        continue; // typeof p !== "object" (arrays ARE objects)
                    }
                    if strict_eq_str(prop(p, "type"), "text") {
                        let t = prop(p, "text");
                        let s = match t {
                            Some(v) if js_truthy(v) => js_to_string(v),
                            _ => String::new(),
                        };
                        text.push_str(&s);
                    } else if strict_eq_str(prop(p, "type"), "tool_use") {
                        let name = js_to_string_opt(prop(p, "name"));
                        let id = js_to_string_opt(prop(p, "id"));
                        let input = js_stringify(nullish(prop(p, "input"), &json!({})))?
                            .unwrap_or_else(|| "null".into());
                        text.push_str(&format!("\n[Tool call {} id={}]\n{}\n", name, id, input));
                    } else if strict_eq_str(prop(p, "type"), "tool_result") {
                        let cval = prop(p, "content");
                        let c = content_string_or_json(cval)?;
                        let c = match c {
                            Value::String(s) => s,
                            other => js_to_string(&other),
                        };
                        let tuid = js_to_string_opt(prop(p, "tool_use_id"));
                        text.push_str(&format!("\n[Tool result id={}]\n{}\n", tuid, c));
                    }
                }
            }
        }

        // OpenAI tool_calls on assistant messages
        if role == "assistant"
            && let Some(Value::Array(tool_calls)) = prop(m, "tool_calls")
            && !tool_calls.is_empty()
        {
            let mut parts: Vec<String> = Vec::new();
            for tc in tool_calls {
                // `tc.function?.name` — tc itself is NOT optional-chained:
                // null/undefined tc throws reading 'function'.
                if matches!(tc, Value::Null) || is_undef(tc) {
                    return Err(format!(
                        "Cannot read properties of {} (reading 'function')",
                        if matches!(tc, Value::Null) {
                            "null"
                        } else {
                            "undefined"
                        }
                    ));
                }
                // tc.function?.name || tc.name || "tool"
                let name = {
                    let f = prop(tc, "function");
                    let fn_name = f.and_then(|fv| prop(fv, "name"));
                    let t_name = prop(tc, "name");
                    let v = match fn_name {
                        Some(v) if js_truthy(v) => Some(v),
                        _ => match t_name {
                            Some(v) if js_truthy(v) => Some(v),
                            _ => None,
                        },
                    };
                    v.map(js_to_string).unwrap_or_else(|| "tool".to_string())
                };
                // tc.function?.arguments ?? tc.arguments ?? {}
                let args = {
                    let f = prop(tc, "function");
                    let fargs = f.and_then(|fv| prop(fv, "arguments"));
                    let targs = prop(tc, "arguments");
                    match fargs {
                        Some(v) if !matches!(v, Value::Null) && !is_undef(v) => v,
                        _ => match targs {
                            Some(v) if !matches!(v, Value::Null) && !is_undef(v) => v,
                            _ => &json!({}),
                        },
                    }
                };
                let arg_str = if js_is_string(args) {
                    string_text(args).unwrap_or_default()
                } else {
                    js_stringify(args)?.unwrap_or_else(|| "null".into())
                };
                let id = js_to_string_opt(prop(tc, "id"));
                parts.push(format!("[Tool call {} id={}]\n{}", name, id, arg_str));
            }
            // [text, ...parts].filter(Boolean).join("\n\n")
            let mut segs: Vec<String> = Vec::new();
            if !text.is_empty() {
                segs.push(std::mem::take(&mut text));
            }
            segs.extend(parts);
            text = segs.join("\n\n");
        }

        // OpenAI role=tool messages
        if role == "tool" {
            let cval = prop(m, "content");
            let c = match cval {
                Some(cv) if js_is_string(cv) => string_text(cv).unwrap_or_default(),
                Some(cv) => js_stringify(cv)?.unwrap_or_else(|| "null".into()),
                None => {
                    js_stringify(&Value::String(String::new()))?.unwrap_or_else(|| "null".into())
                }
            };
            let tcid = match prop(m, "tool_call_id") {
                Some(v) if js_truthy(v) => js_to_string(v),
                _ => String::new(),
            };
            text = format!("[Tool result id={}]\n{}", tcid, c);
        }

        if js_trim(&text).is_empty() {
            continue;
        }
        if role == "system" {
            lines.push(format!("[System]\n{}", text));
        } else if role == "assistant" {
            lines.push(format!("[Assistant]\n{}", text));
        } else if role == "tool" {
            lines.push(format!("[Tool]\n{}", text));
        } else {
            lines.push(format!("[User]\n{}", text));
        }
    }

    let joined = lines.join("\n\n");
    Ok(Value::String(if joined.is_empty() {
        "(empty)".to_string()
    } else {
        joined
    }))
}

/// Port of `extractResultText` (`devin-cli.js:828`).
pub fn extract_result_text(result: serde_json::Value) -> Result<serde_json::Value, String> {
    if matches!(result, Value::Null) || is_undef(&result) {
        return Err(format!(
            "Cannot read properties of {} (reading 'content')",
            if matches!(result, Value::Null) {
                "null"
            } else {
                "undefined"
            }
        ));
    }
    // typeof result.content === "string"
    if let Some(c) = prop(&result, "content")
        && js_is_string(c)
    {
        return Ok(c.clone());
    }
    if let Some(t) = prop(&result, "text")
        && js_is_string(t)
    {
        return Ok(t.clone());
    }
    // const msg = result.message; msg && typeof msg.content === "string"
    if let Some(msg) = prop(&result, "message")
        && js_truthy(msg)
        && let Some(mc) = prop(msg, "content")
        && js_is_string(mc)
    {
        return Ok(mc.clone());
    }
    if let Some(Value::Array(msgs)) = prop(&result, "messages") {
        let mut parts: Vec<String> = Vec::new();
        for m in msgs {
            if matches!(m, Value::Null) || is_undef(m) {
                return Err(format!(
                    "Cannot read properties of {} (reading 'role')",
                    if matches!(m, Value::Null) {
                        "null"
                    } else {
                        "undefined"
                    }
                ));
            }
            if strict_eq_str(prop(m, "role"), "assistant") {
                let content = prop(m, "content");
                let s = match content {
                    Some(v) if js_truthy(v) => js_to_string(v),
                    _ => String::new(),
                };
                parts.push(s);
            }
        }
        return Ok(Value::String(parts.join("\n")));
    }
    Ok(Value::String(String::new()))
}
