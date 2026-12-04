//! Typed unit tests for `build_create_table_sql`.

use lib_db::{build_create_table_sql, TableDef};

fn cols(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

#[test]
fn basic_table() {
    let def = TableDef::new(cols(&[("id", "TEXT PRIMARY KEY"), ("data", "TEXT NOT NULL")]));
    assert_eq!(
        build_create_table_sql("t", &def),
        "CREATE TABLE IF NOT EXISTS t (id TEXT PRIMARY KEY, data TEXT NOT NULL)"
    );
}

#[test]
fn empty_columns_and_primary_key() {
    let def = TableDef {
        columns: cols(&[("a", "TEXT")]),
        primary_key: Some("PRIMARY KEY (a)".to_string()),
    };
    assert_eq!(
        build_create_table_sql("t", &def),
        "CREATE TABLE IF NOT EXISTS t (a TEXT, PRIMARY KEY (a))"
    );

    let empty = TableDef::new(Vec::new());
    assert_eq!(build_create_table_sql("t", &empty), "CREATE TABLE IF NOT EXISTS t ()");
}

#[test]
fn integer_index_keys_sort_first() {
    // JS Object.entries: canonical integer keys ascending, then strings.
    let def = TableDef::new(cols(&[
        ("b", "TEXT"),
        ("10", "TEXT"),
        ("a", "TEXT"),
        ("0", "TEXT"),
        ("2", "TEXT"),
    ]));
    assert_eq!(
        build_create_table_sql("t", &def),
        "CREATE TABLE IF NOT EXISTS t (0 TEXT, 2 TEXT, 10 TEXT, b TEXT, a TEXT)"
    );
}

#[test]
fn non_canonical_index_keys_keep_insertion_order() {
    // "01"/"4294967294"/"" are not canonical array indices → string keys.
    let def = TableDef::new(cols(&[("01", "TEXT"), ("x", "TEXT")]));
    assert_eq!(
        build_create_table_sql("t", &def),
        "CREATE TABLE IF NOT EXISTS t (01 TEXT, x TEXT)"
    );
}

#[test]
fn empty_primary_key_is_falsy() {
    let def = TableDef {
        columns: cols(&[("a", "TEXT")]),
        primary_key: Some(String::new()),
    };
    assert_eq!(
        build_create_table_sql("t", &def),
        "CREATE TABLE IF NOT EXISTS t (a TEXT)"
    );
}
