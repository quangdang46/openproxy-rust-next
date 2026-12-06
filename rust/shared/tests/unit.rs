//! Expectations from `state.js:8,9,33-38`.
//! chars[floor(u*31)]: u=0 -> 'a', u=0.5 -> index 15 'r'.

use shared::short_id_from_units;

#[test]
fn index_rule() {
    assert_eq!(short_id_from_units(&[0.0, 0.0, 0.0, 0.0, 0.0, 0.0]), "aaaaaa");
    assert_eq!(short_id_from_units(&[0.5]), "r");
    assert_eq!(short_id_from_units(&[0.999]), "9");
    assert_eq!(short_id_from_units(&[]), "");
    assert_eq!(short_id_from_units(&[0.0; 8]).len(), 6);
}
