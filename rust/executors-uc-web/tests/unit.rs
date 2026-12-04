//! Hand-written tests for the UC-Web model catalogs.

use executors_uc_web::{list_uc_image_models, list_uc_video_models};

#[test]
fn image_catalog_shape() {
    let models = list_uc_image_models();
    assert!(models.len() > 20);
    let v5 = models.iter().find(|m| m.id == "seedream-v5").unwrap();
    assert_eq!(v5.name, "Seedream v5");
    assert!(v5.aspects.contains(&"16:9".to_string()));
    assert!(v5.resolutions.is_none());
    // upstream alias row
    let alias = models.iter().find(|m| m.id == "wan-2.6-image").unwrap();
    assert_eq!(alias.upstream.as_deref(), Some("wan-2.6"));
    // qualities only on gpt-image rows
    let gpt = models.iter().find(|m| m.id == "gpt-image").unwrap();
    assert_eq!(
        gpt.qualities.as_deref(),
        Some(&["medium".to_string(), "high".to_string()][..])
    );
    // flux rows have empty aspects and no optionals
    let flux = models.iter().find(|m| m.id == "1.0").unwrap();
    assert!(flux.aspects.is_empty());
    assert!(flux.resolutions.is_none() && flux.qualities.is_none());
}

#[test]
fn video_catalog_shape() {
    let models = list_uc_video_models();
    assert!(models.len() > 25);
    let default = models.iter().find(|m| m.id == "default").unwrap();
    assert_eq!(default.t2v, Some(true));
    assert_eq!(default.i2v, Some(true));
    assert_eq!(default.audio, None);
    assert_eq!(default.seconds, Some(vec![5, 8]));
    // audio-capable row
    let wan3 = models.iter().find(|m| m.id == "wan-3.0").unwrap();
    assert_eq!(wan3.audio, Some(true));
    assert!(wan3.aspects.is_none());
    // t2v/i2v only row
    let ultra = models.iter().find(|m| m.id == "wan-2.6-ultra").unwrap();
    assert!(ultra.aspects.is_none() && ultra.seconds.is_none());
}

#[test]
fn to_value_roundtrip_shape() {
    let m = list_uc_image_models()
        .into_iter()
        .find(|m| m.id == "seedream-v5-flash")
        .unwrap();
    let v = m.to_value();
    assert_eq!(v["id"], "seedream-v5-flash");
    assert_eq!(v["name"], "Seedream v5 Flash");
    assert!(v.get("resolutions").is_some());
    assert!(v.get("qualities").is_none());
}
