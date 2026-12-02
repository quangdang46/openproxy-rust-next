//! Hand-written typed tests for the membership/plan-window domain —
//! label formatting, status skips, error paths, Unicode case mapping.

use minimax_code_usage_rs::{parse_membership, parse_plan_windows};
use serde_json::json;

#[test]
fn membership_fields_and_fallbacks() {
    // e[k] ?? e.data[k] — top-level wins, data fills gaps.
    let m = parse_membership(&json!({
        "has_token_plan": true,
        "data": {
            "op_group_id": "  grp-1  ",
            "token_plan_tier": "pro",
            "token_plan_expires_at": 1893456000,
            "opcredit_balance": 12.5
        }
    }));
    assert_eq!(m.has_token_plan, Some(true));
    assert_eq!(m.op_group_id.as_deref(), Some("grp-1"));
    assert_eq!(m.tier.as_deref(), Some("pro"));
    assert_eq!(m.expires_at, Some(1893456000.0));
    assert_eq!(m.balance.as_deref(), Some("12.5"));

    // op_credit_summary.total_remaining_amount beats opcredit_balance.
    let m = parse_membership(&json!({
        "op_credit_summary": {"total_remaining_amount": "  7.25 "},
        "opcredit_balance": "999"
    }));
    assert_eq!(m.balance.as_deref(), Some("7.25"));

    // Non-boolean has_token_plan / non-positive expiry are dropped.
    let m = parse_membership(&json!({
        "has_token_plan": "yes",
        "token_plan_expires_at": -5,
        "op_group_id": "   "
    }));
    assert_eq!(m, Default::default());
    assert_eq!(m.to_value(), json!({}));
}

#[test]
fn plan_windows_labels_and_rows() {
    let body = json!({
        "model_remains": [{
            "model_name": "general",
            "current_interval_remaining_percent": 50,
            "current_interval_status": 1,
            "start_time": 1699999900,
            "end_time": 1700018000,
            "current_weekly_remaining_percent": 80,
            "current_weekly_status": 1,
            "weekly_start_time": 1699999000,
            "weekly_end_time": 1700604800
        }]
    });
    let ws = parse_plan_windows(&body).unwrap();
    assert_eq!(ws.len(), 2);
    assert_eq!(ws[0].name, "301 minutes");
    assert_eq!(ws[0].used, 50.0);
    assert_eq!(ws[0].remaining, 50.0);
    assert_eq!(ws[0].reset_at.as_deref(), Some("2023-11-15T03:13:20.000Z"));
    assert_eq!(ws[1].name, "7 days");
    assert_eq!(ws[1].remaining, 80.0);
}

#[test]
fn plan_windows_model_prefix_and_case() {
    // Non-general models get `<UpperFirst(name)> · <label>`; ß → SS.
    let body = json!({"model_remains": [{
        "model_name": "ßeta",
        "current_weekly_remaining_percent": 25,
        "current_weekly_status": 1,
        "weekly_start_time": 0,
        "weekly_end_time": 0
    }]});
    let ws = parse_plan_windows(&body).unwrap();
    assert_eq!(ws.len(), 1);
    assert_eq!(ws[0].name, "SSeta · 7 days"); // status!=3, week → 7d span
    assert_eq!(ws[0].reset_at, None);
}

#[test]
fn plan_windows_skips() {
    // status 3 window skipped; status 2 → remaining 0; left absent +
    // status != 2 → skipped; both-3-and-zero-totals row skipped.
    let body = json!({"model_remains": [
        {"model_name": "a",
         "current_interval_status": 3, "current_interval_remaining_percent": 10,
         "current_weekly_status": 2, "current_weekly_remaining_percent": 55,
         "start_time": 0, "end_time": 0, "weekly_start_time": 0, "weekly_end_time": 0},
        {"model_name": "b",
         "current_interval_status": 3, "current_weekly_status": 3,
         "current_interval_total_count": 0, "current_weekly_total_count": 0},
        {"model_name": "",
         "current_interval_remaining_percent": 1}
    ]});
    let ws = parse_plan_windows(&body).unwrap();
    assert_eq!(ws.len(), 1);
    assert_eq!(ws[0].name, "A · 7 days"); // week spec → always "7 days"
    assert_eq!(ws[0].remaining, 0.0); // status 2 → forced 0
    assert_eq!(ws[0].used, 100.0);
}

#[test]
fn plan_windows_errors() {
    // base_resp.status_code !== 0 → status_msg or "MiniMax said N".
    let err = parse_plan_windows(&json!({"base_resp": {"status_code": 2, "status_msg": "bad"}}))
        .unwrap_err();
    assert_eq!(err, "bad");
    let err = parse_plan_windows(&json!({"base_resp": {"status_code": 3}})).unwrap_err();
    assert_eq!(err, "MiniMax said 3");
    // Neither base_resp nor model_remains → "no plan in the reply".
    let err = parse_plan_windows(&json!({})).unwrap_err();
    assert_eq!(err, "no plan in the reply");
    // model_remains alone (no base_resp) is fine.
    assert!(parse_plan_windows(&json!({"model_remains": []})).is_ok());
}

#[test]
fn plan_windows_hour_and_allowance_labels() {
    // Whole-hour spans → "N hours"; zero span → "Allowance"; the week
    // spec always labels "7 days".
    let body = json!({"model_remains": [
        {"model_name": "general",
         "current_interval_remaining_percent": 10,
         "current_interval_status": 1,
         "start_time": 1700000000,
         "end_time": 1700000000 + 7200, // +2h (<1e12 → seconds→ms)
         "current_weekly_remaining_percent": 20,
         "current_weekly_status": 4,
         "weekly_start_time": 0,
         "weekly_end_time": 0},
        {"model_name": "solo",
         "current_interval_remaining_percent": 5,
         "current_interval_status": 1,
         "start_time": 0,
         "end_time": 0}
    ]});
    let ws = parse_plan_windows(&body).unwrap();
    assert_eq!(ws[0].name, "2 hours");
    assert_eq!(ws[1].name, "7 days"); // weekly spec of row 1
    assert_eq!(ws[2].name, "Solo · Allowance"); // row 2 interval, span 0
}
