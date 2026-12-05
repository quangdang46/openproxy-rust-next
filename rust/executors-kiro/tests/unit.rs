//! Typed smoke tests for the real Kiro executor helpers.

use executors_kiro::{
    Disposition, RepairKind, concat_chunks, is_ellipsis_only, merge_stop_reason_str,
    normalize_stop_reason_str, stop_disposition,
};

#[test]
fn concat_and_reason_helpers() {
    assert_eq!(concat_chunks(&[vec![1, 2], vec![3]]), vec![1, 2, 3]);
    assert_eq!(normalize_stop_reason_str("end_turn").as_str(), Some("end_turn"));
    assert!(is_ellipsis_only("..."));
    assert!(!is_ellipsis_only("done"));
}

#[test]
fn stop_disposition_and_merge() {
    let d = stop_disposition(Some("refusal"), false);
    assert!(matches!(d, Disposition::TerminalRefusal | Disposition::UnknownFailure));
    assert_eq!(merge_stop_reason_str(Some(""), Some("length")), Some("length"));
    assert_eq!(std::mem::size_of::<RepairKind>(), 1);
}
