use pxpipe_health::{check, error_body, fail_body, healthy_body};
use serde_json::{json, Value};

#[test]
fn shapes() {
    let c = vec![check("installed", "PXPIPE installed", true, Some("v1.2.3"))];
    assert_eq!(c[0], json!({"id": "installed", "label": "PXPIPE installed", "ok": true, "detail": "v1.2.3"}));
    assert_eq!(check("module", "Transform module loads", false, None)["detail"], Value::Null);
    assert_eq!(fail_body(&c, "pxpipe not installed"), json!({"healthy": false, "checks": c, "error": "pxpipe not installed"}));
    assert_eq!(healthy_body(&[]), json!({"healthy": true, "checks": [], "error": null}));
    assert_eq!(error_body("down"), (500, json!({"healthy": false, "checks": [], "error": "down"})));
}
