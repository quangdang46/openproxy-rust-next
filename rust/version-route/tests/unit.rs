//! Expectations derived from the JS original
//! (`js/9router/src/app/api/version/route.js:33`): split on `.`,
//! map `Number`, compare first three components; NaN components
//! compare false both ways and the loop continues.

use version_route::compare_versions;

#[test]
fn numeric_component_compare() {
    assert_eq!(compare_versions("1.2.3", "1.2.4"), -1);
    assert_eq!(compare_versions("1.2.4", "1.2.3"), 1);
    assert_eq!(compare_versions("2.0.0", "1.9.9"), 1);
    assert_eq!(compare_versions("1.0.0", "1.0.0"), 0);
    // Only the first three components participate.
    assert_eq!(compare_versions("1.0.0.9", "1.0.0.1"), 0);
    // Missing components are undefined -> NaN comparisons are false.
    assert_eq!(compare_versions("1.2", "1.2.0"), 0);
    // Non-numeric component -> NaN -> skipped, later components decide.
    assert_eq!(compare_versions("1.x.5", "1.x.3"), 1);
}
