//! Typed unit tests for `isQoderPat` + `routableQoderModels`.

use qodermodels_rs::{QoderCatalog, RawConfigs, is_qoder_pat, routable_qoder_models};
use serde_json::{Map, Value, json};

fn ids(models: &[qodermodels_rs::RoutableModel]) -> Vec<Value> {
    models.iter().map(|m| m.id.clone()).collect()
}

#[test]
fn is_qoder_pat_prefix() {
    assert!(is_qoder_pat("pt-abc123"));
    assert!(!is_qoder_pat("pt"));
    assert!(!is_qoder_pat(""));
    assert!(!is_qoder_pat("xpt-1"));
    assert!(!is_qoder_pat("PT-1")); // case-sensitive
}

#[test]
fn falsy_catalog_yields_empty() {
    assert!(routable_qoder_models(None).unwrap().is_empty());
    // Empty catalog still emits the two static fallbacks.
    let out = routable_qoder_models(Some(&QoderCatalog::default())).unwrap();
    assert_eq!(
        out.iter().map(|m| m.to_value()).collect::<Vec<_>>(),
        vec![
            json!({"id": "smodel", "name": "Sonus", "hidden": false}),
            json!({"id": "cmodel", "name": "Cantus", "hidden": false}),
        ]
    );
}

#[test]
fn models_entries() {
    let models = vec![
        json!({"id": "m1", "name": "Model One"}),
        json!({"id": "m2"}),                    // name falls back to id
        json!({"id": ""}),                      // falsy id → skipped
        json!({"name": "no-id"}),               // no id → skipped
        json!("primitive"),                     // m?.id undefined → skipped
        json!({"id": "m1", "name": "dup"}),     // dup id → skipped
        json!({"id": 0}),                       // falsy numeric id → skipped
        json!({"id": 7, "name": "Seven"}),      // numeric id kept
    ];
    let cat = QoderCatalog {
        models: Some(&models),
        raw_configs: None,
    };
    let out = routable_qoder_models(Some(&cat)).unwrap();
    let got: Vec<Value> = out.iter().map(|m| m.to_value()).collect();
    assert_eq!(
        got,
        vec![
            json!({"id": "smodel", "name": "Sonus", "hidden": false}),
            json!({"id": "cmodel", "name": "Cantus", "hidden": false}),
            json!({"id": "m1", "name": "Model One", "hidden": false}),
            json!({"id": "m2", "name": "m2", "hidden": false}),
            json!({"id": 7, "name": "Seven", "hidden": false}),
        ]
    );
}

#[test]
fn static_fallbacks_suppressed_by_catalog_keys() {
    // A model with id "smodel" suppresses the static smodel entry.
    let models = vec![json!({"id": "smodel", "name": "Real Sonus"})];
    let cat = QoderCatalog {
        models: Some(&models),
        raw_configs: None,
    };
    let out = routable_qoder_models(Some(&cat)).unwrap();
    assert_eq!(ids(&out), vec![json!("cmodel"), json!("smodel")]);
    // rawConfigs key "cmodel" also suppresses the static entry.
    let mut map = Map::new();
    map.insert("cmodel".into(), json!({"display_name": "Hidden Cantus"}));
    let cat = QoderCatalog {
        models: None,
        raw_configs: Some(RawConfigs::Map(&map)),
    };
    let out = routable_qoder_models(Some(&cat)).unwrap();
    assert_eq!(ids(&out), vec![json!("smodel"), json!("cmodel")]);
    assert!(out[1].hidden);
    assert_eq!(out[1].name, json!("Hidden Cantus"));
}

#[test]
fn raw_configs_map_entries() {
    let mut map = Map::new();
    map.insert("k1".into(), json!({"display_name": "K1"}));
    map.insert("k2".into(), json!({})); // no display_name → name = key
    map.insert("k3".into(), json!({"display_name": ""})); // falsy → name = key
    map.insert("k4".into(), json!("str-cfg")); // non-object cfg → name = key
    map.insert("".into(), json!({"display_name": "EMPTY"})); // falsy key → skipped
    let cat = QoderCatalog {
        models: None,
        raw_configs: Some(RawConfigs::Map(&map)),
    };
    let out = routable_qoder_models(Some(&cat)).unwrap();
    let got: Vec<Value> = out.iter().map(|m| m.to_value()).collect();
    assert_eq!(
        got,
        vec![
            json!({"id": "smodel", "name": "Sonus", "hidden": false}),
            json!({"id": "cmodel", "name": "Cantus", "hidden": false}),
            json!({"id": "k1", "name": "K1", "hidden": true}),
            json!({"id": "k2", "name": "k2", "hidden": true}),
            json!({"id": "k3", "name": "k3", "hidden": true}),
            json!({"id": "k4", "name": "k4", "hidden": true}),
        ]
    );
}

#[test]
fn raw_configs_entries_array() {
    // JS Array semantics: keys() yields indices; items destructure [k, cfg].
    let entries = vec![
        json!(["a", {"display_name": "A"}]),
        json!(["b"]),                       // cfg undefined → name = key
        json!(["c", null, "extra"]),        // extra elements ignored
        json!("xy"),                        // string iterates → key "x"
        json!([5, {"display_name": "N5"}]), // numeric key kept
        json!(null),                        // not iterable → TypeError
    ];
    let cat = QoderCatalog {
        models: None,
        raw_configs: Some(RawConfigs::Entries(&entries)),
    };
    assert!(routable_qoder_models(Some(&cat)).is_err());
    // Without the non-iterable item it succeeds.
    let entries = &entries[..5];
    let cat = QoderCatalog {
        models: None,
        raw_configs: Some(RawConfigs::Entries(entries)),
    };
    let out = routable_qoder_models(Some(&cat)).unwrap();
    let got: Vec<Value> = out.iter().map(|m| m.to_value()).collect();
    assert_eq!(
        got,
        vec![
            json!({"id": "smodel", "name": "Sonus", "hidden": false}),
            json!({"id": "cmodel", "name": "Cantus", "hidden": false}),
            json!({"id": "a", "name": "A", "hidden": true}),
            json!({"id": "b", "name": "b", "hidden": true}),
            json!({"id": "c", "name": "c", "hidden": true}),
            json!({"id": "x", "name": "x", "hidden": true}),
            json!({"id": 5, "name": "N5", "hidden": true}),
        ]
    );
}

#[test]
fn dedup_across_sources() {
    // Same id in models and rawConfigs → first (model, hidden:false) wins.
    let models = vec![json!({"id": "shared", "name": "Shared"})];
    let mut map = Map::new();
    map.insert("shared".into(), json!({"display_name": "Hidden"}));
    map.insert("m2".into(), json!({}));
    let cat = QoderCatalog {
        models: Some(&models),
        raw_configs: Some(RawConfigs::Map(&map)),
    };
    let out = routable_qoder_models(Some(&cat)).unwrap();
    let got: Vec<Value> = out.iter().map(|m| m.to_value()).collect();
    assert_eq!(
        got,
        vec![
            json!({"id": "smodel", "name": "Sonus", "hidden": false}),
            json!({"id": "cmodel", "name": "Cantus", "hidden": false}),
            json!({"id": "shared", "name": "Shared", "hidden": false}),
            json!({"id": "m2", "name": "m2", "hidden": true}),
        ]
    );
}
