//! Expectations from the JS data table
//! (`src/shared/constants/mitmToolHosts.js:5-10`): key order
//! antigravity, copilot, kiro, cursor.

use mitm_dns::tool_hosts;

#[test]
fn tool_hosts_table_matches_source() {
    let hosts = tool_hosts();
    let obj = hosts.as_object().unwrap();
    let keys: Vec<&str> = obj.keys().map(String::as_str).collect();
    assert_eq!(keys, ["antigravity", "copilot", "kiro", "cursor"]);
    assert_eq!(obj["copilot"].as_array().unwrap().len(), 1);
    assert_eq!(obj["kiro"].as_array().unwrap().len(), 3);
    assert_eq!(obj["cursor"][0], serde_json::json!("api2.cursor.sh"));
}
