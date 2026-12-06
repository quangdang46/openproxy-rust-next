use cli_cmd_show::{has_error, inspect_record, mask_key, parse_args, print_record};
use serde_json::json;

fn argv(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }

#[test]
fn mask() {
    assert_eq!(mask_key(""), "****");
    assert_eq!(mask_key("short"), "****");
    assert_eq!(mask_key("sk-1234567890abcd"), "sk-123\u{2026}abcd");
}

#[test]
fn parse() {
    let o = parse_args(&argv(&["claude", "--json"])).unwrap();
    assert_eq!(o.tools, ["claude"]);
    assert!(o.json);
    let o = parse_args(&argv(&["--tools", "claude,codex", "-h"])).unwrap();
    assert_eq!(o.tools, ["claude", "codex"]);
    assert!(o.help);
    assert_eq!(parse_args(&argv(&["--tools"])).unwrap_err(), "Missing value for --tools");
    assert_eq!(parse_args(&argv(&["--bogus"])).unwrap_err(), "Unknown option: --bogus");
    assert!(parse_args(&argv(&[])).unwrap().tools.is_empty());
}

#[test]
fn inspect_and_print() {
    let ok = inspect_record("claude", "Claude Code", &["/p/settings.json".into()],
        &Ok(json!({"baseUrl": "http://x:20128", "apiKey": "sk-1234567890abcd", "models": {"opus": "m1"}})));
    assert_eq!(ok["configured"], json!(true));
    assert_eq!(ok["apiKey"], json!("sk-123\u{2026}abcd"));
    let lines = print_record(&ok);
    assert!(lines[0].starts_with("\u{2705} Claude Code"));
    assert!(lines.iter().any(|l| l.contains("opus")));
    let err = inspect_record("codex", "Codex", &["/p".into()], &Err("read fail".into()));
    assert_eq!(print_record(&err), vec!["\u{274c} Codex: read fail"]);
    assert!(has_error(&[ok.clone(), err]));
    let none = inspect_record("pi", "Pi", &["/p/pi.json".into()], &Ok(json!({})));
    assert_eq!(print_record(&none), vec!["\u{2022} Pi: not configured for 9router (/p/pi.json)"]);
}
