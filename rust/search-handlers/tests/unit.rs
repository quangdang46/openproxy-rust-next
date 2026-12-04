//! Typed unit tests for the search-handler helpers.

use search_handlers::{DomainFilter, normalize_search_response, parse_domain_filter, to_page_number};
use serde_json::{Value, json};

#[test]
fn domain_filter_splits_includes_and_excludes() {
    let f = parse_domain_filter(Some(vec![
        "example.com".into(),
        "-ads.example.com".into(),
        "ns:key.path".into(),
        "-".into(),
    ]))
    .unwrap();
    assert_eq!(
        f,
        DomainFilter {
            includes: vec!["example.com".into(), "ns:key.path".into()],
            excludes: vec!["ads.example.com".into(), String::new()],
        }
    );
}

#[test]
fn domain_filter_empty_inputs() {
    for input in [None, Some(vec![])] {
        let f = parse_domain_filter(input).unwrap();
        assert_eq!(f, DomainFilter::default());
    }
}

#[test]
fn page_number_math() {
    assert_eq!(to_page_number(Some(10.0), 42.0).unwrap(), Some(1.0));
    assert_eq!(to_page_number(Some(1000.0), 1000.0).unwrap(), Some(2.0));
    assert_eq!(to_page_number(Some(0.0), 10.0).unwrap(), None);
    assert_eq!(to_page_number(None, 10.0).unwrap(), None);
    assert_eq!(to_page_number(Some(5.0), 0.0).unwrap(), None);
    assert_eq!(to_page_number(Some(5.0), -3.0).unwrap(), None);
    // NaN offset: `NaN <= 0` is false in IEEE, so it flows into the
    // computation and yields NaN — matching JS.
    let nan = to_page_number(Some(f64::NAN), 10.0).unwrap().unwrap();
    assert!(nan.is_nan());
}

#[test]
fn normalize_search_response_unknown_provider_is_empty() {
    let out = normalize_search_response(&Value::Null, &json!({}), &json!("q"), &json!("web"))
        .unwrap();
    assert_eq!(out, json!({"results": [], "totalResults": null}));
}
