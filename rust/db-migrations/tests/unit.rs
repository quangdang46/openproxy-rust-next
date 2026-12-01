//! Typed unit tests for the migration registry.

use migrations_rs::{MIGRATIONS, Migration, latest_version};

#[test]
fn latest_version_is_max_registered() {
    assert_eq!(latest_version(), 1);
}

#[test]
fn migrations_are_sorted_and_unique() {
    assert!(!MIGRATIONS.is_empty());
    for w in MIGRATIONS.windows(2) {
        assert!(w[0].version < w[1].version, "versions must increase");
    }
    for m in MIGRATIONS {
        assert!(!m.name.is_empty());
    }
}

#[test]
fn empty_registry_yields_zero() {
    // Mirrors the port's `sorted.last().map(|m| m.0).unwrap_or(0)`.
    let empty: &[Migration] = &[];
    assert_eq!(empty.iter().map(|m| m.version).max().unwrap_or(0), 0);
}
