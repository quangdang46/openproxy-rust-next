//! Replay the rust-anything `cases.jsonl` corpus through the real
//! typed API.

use hermes_settings::*;
use serde_json::Value;

const CASES: &str = include_str!("../cases.jsonl");

fn norm(v: &Value) -> Value {
    // Corpus was recorded on Windows (home `C:\\Users\\dang.tran`);
    // this machine's home differs. Normalise the home prefix in any
    // string value so path-shape behaviour is still compared.
    fn dehome(v: &Value) -> Value {
        match v {
            Value::String(s) => Value::String(
                s.replace("C:\\Users\\dang.tran", "HOME")
                    .replace("/Users/tranquangdang21", "HOME")
                    .replace("\\Users\\tranquangdang21", "HOME"),
            ),
            Value::Array(a) => Value::Array(a.iter().map(dehome).collect()),
            Value::Object(o) => {
                Value::Object(o.iter().map(|(k, x)| (k.clone(), dehome(x))).collect())
            }
            _ => v.clone(),
        }
    }
    let v = dehome(v);
    match &v {
        Value::Number(n) => match n.as_f64() {
            Some(f) if f.fract() == 0.0 && f.abs() < 9.0e15 => Value::from(f as i64),
            _ => v.clone(),
        },
        Value::Array(a) => Value::Array(a.iter().map(norm).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), norm(x))).collect()),
        _ => v.clone(),
    }
}

fn norm_err(e: &str) -> &str {
    e.strip_prefix("TypeError: ").unwrap_or(e)
}

#[test]
fn recorded_cases_replay() {
    let mut total = 0usize;
    let mut ran = 0usize;
    let mut skipped = 0usize;
    let mut mismatches = Vec::new();
    for line in CASES.lines() {
        if line.trim().is_empty() { continue; }
        total += 1;
        let case: Value = serde_json::from_str(line).expect("valid JSON case line");
        let Some(args) = case["args"].as_array() else { skipped += 1; continue; };
        let a = |i: usize| args.get(i).cloned().unwrap_or_else(|| serde_json::json!({"$undefined": true}));
        let result = match case["fn"].as_str().unwrap_or_default() {
            "getHermesRoot" => get_hermes_root(&a(0)),
            "getProfilesRoot" => get_profiles_root(&a(0)),
            "isValidProfileName" => is_valid_profile_name(&a(0)),
            "resolveHermesHome" => resolve_hermes_home(&a(0), &a(1)),
            "auxRoleRe" => aux_role_re(&a(0)),
            "buildModelBlock" => build_model_block(&a(0), &a(1)),
            "buildDelegationBlock" => build_delegation_block(&a(0), &a(1)),
            "buildAuxRoleBlock" => build_aux_role_block(&a(0), &a(1), &a(2)),
            "parseModelBlock" => parse_model_block(&a(0)),
            "upsertModelBlock" => upsert_model_block(&a(0), &a(1)),
            "upsertDelegationBlock" => upsert_delegation_block(&a(0), &a(1)),
            "removeDelegationBlock" => remove_delegation_block(&a(0)),
            "upsertAuxRole" => upsert_aux_role(&a(0), &a(1), &a(2)),
            "removeAuxRole" => remove_aux_role(&a(0), &a(1)),
            "parseAuxRoles" => parse_aux_roles(&a(0)),
            "parseDelegationBlock" => parse_delegation_block(&a(0)),
            "removeModelBlock" => remove_model_block(&a(0)),
            "upsertEnvVar" => upsert_env_var(&a(0), &a(1), &a(2)),
            "removeEnvVar" => remove_env_var(&a(0), &a(1)),
            "has9RouterConfig" => has9_router_config(&a(0)),
            "isCustomBlock" => is_custom_block(&a(0)),
            "parseSttBlock" => parse_stt_block(&a(0)),
            "is9RouterStt" => is9_router_stt(&a(0)),
            "buildSttBlock" => build_stt_block(&a(0), &a(1)),
            "upsertStt9Router" => upsert_stt9_router(&a(0), &a(1), &a(2)),
            "removeStt9Router" => remove_stt9_router(&a(0)),
            _ => { skipped += 1; continue; }
        };
        ran += 1;
        match (case.get("ok"), case.get("error")) {
            (Some(expected), _) => match result {
                Ok(actual) if norm(&actual) == norm(expected) => {}
                Ok(actual) => mismatches.push(format!("{}: expected {expected}, got {actual}", case["fn"])),
                Err(e) => mismatches.push(format!("{}: expected ok {expected}, got error {e}", case["fn"])),
            },
            (_, Some(expected)) => match result {
                Err(e) if norm_err(&e) == expected.as_str().unwrap_or_default() || e == expected.as_str().unwrap_or_default() => {}
                Err(e) => mismatches.push(format!("{}: expected error {expected}, got error {e}", case["fn"])),
                Ok(actual) => mismatches.push(format!("{}: expected error {expected}, got ok {actual}", case["fn"])),
            },
            _ => { ran -= 1; skipped += 1; }
        }
    }
    assert!(mismatches.is_empty(), "divergences: {}", mismatches.join("\n"));
    assert!(ran >= 1700, "only {ran}/{total} cases replayed (skipped {skipped})");
    eprintln!("total={total} ran={ran} skipped={skipped} mismatches=0");
}
