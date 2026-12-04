//! SQLite schema DDL helpers — `buildCreateTableSql`.
//!
//! Real-Rust port of the one pure export of 9router `src/lib/db/`
//! (`schema.js:167` `buildCreateTableSql`), migrated off the
//! rust-anything JS-semantics scaffold. Reference behavior:
//! `js/9router/src/lib/db/schema.js` (which delegates to this crate's
//! `napi-compat` bridge).
//!
//! Semantics (`schema.js`):
//! `CREATE TABLE IF NOT EXISTS ${name} (${cols.join(", ")})` where `cols`
//! is `Object.entries(def.columns).map(([k, v]) => `${k} ${v}`)` — i.e.
//! each column *name* (the entry key) followed by the *ToString'd* column
//! definition value — plus `def.primaryKey` appended when truthy.
//! `indexes` on the def are ignored by this function (they are emitted
//! separately by the migration runner).
//!
//! Everything else in `src/lib/db/` — the adapter fallback chain
//! (`driver.js`), path constants + `ensureDirs` (`paths.js`),
//! `runMigrationOnce`/`MigrationAborted` (`migrate.js`), all of
//! `backup.js`, `exportDb`/`importDb`/`initDb` (`index.js`),
//! `getAppVersion`/`timestampSlug` (`version.js`) — is SQLite/fs/env/clock
//! IO and stays JS-only (`js_only` in `rust-anything.json`).
//!
//! API boundary: [`TableDef`] mirrors the `{columns, primaryKey}` shape
//! the `TABLES` registry uses; column *values* are `ToString`'d with JS
//! semantics only at the `&str` level — see divergences.
//!
//! Recorded-case verification: `tests/recorded.rs` replays the
//! rust-anything `cases.jsonl` corpus (120 cases, mostly JS-throw fuzz)
//! through the typed API.
//!
//! Documented divergences (`INTENTIONAL_CHANGE` candidates — see
//! docs/migration/real-crate-migration.md):
//! - **Typed, infallible API.** JS throws `TypeError` for `null`/
//!   `undefined` `def`/`columns` (`Cannot read properties of null
//!   (reading 'columns')`, `Cannot convert undefined or null to
//!   object`). Those shapes are unrepresentable in [`TableDef`]; real
//!   callers always pass `{columns: {...}}`. Primitive `columns` values
//!   (`"ab"` → indexed chars, `["TEXT"]` → `0 TEXT`, `5`/`true` → `()`)
//!   are likewise unrepresentable — `columns` is a name→SQL map.
//! - **Column values are `String`.** JS `ToString`s them (`5` → `"5"`,
//!   `[1,2]` → `"1,2"`, `{}` → `"[object Object]"`); real `TABLES` defs
//!   are always strings, so callers store the SQL text directly.
//! - **`primaryKey` `Option<&str>`; empty string skipped** (JS `""` is
//!   falsy). Non-string truthy `primaryKey`s (`5`, `[1,2]`, `{}`) are
//!   unrepresentable.
//! - **`name` is `&str`** — JS `ToString(name)` (`5` → `"5"`,
//!   `["t"]` → `"t"`) is the caller's job.
//! - **Wire markers** (`$utf16`, `$bytes`, `$num`, …) and lone-surrogate
//!   strings are unrepresentable in plain Rust `String`/`&str`.
//! - **`columns` ordering.** JS `Object.entries` emits canonical
//!   integer-index keys (`"0"`, `"2"`, `"10"`) ascending *before* string
//!   keys, regardless of insertion order. [`build_create_table_sql`]
//!   reproduces that ordering from the `Vec` (which callers fill in
//!   object-insertion order).
//!
//! ## Transition artifacts
//!
//! `src/{js,utf16,wire,port}.rs` + `src/napi.rs` are the rust-anything
//! port-format scaffold, compiled only under the non-default
//! `napi-compat` feature so `index.cjs` /
//! `js/9router/src/lib/db/schema.js` keep working during the JS→Rust
//! transition. Slated for deletion — see `Cargo.toml`.

/// A `{columns, primaryKey}` table definition — the shape `TABLES`
/// entries in `schema.js` take.
///
/// `columns` is `(name, definition)` pairs in JS object-insertion order;
/// the builder applies `Object.entries` ordering itself (integer-index
/// keys first, ascending). `primary_key` is appended verbatim when
/// `Some` and non-empty (JS truthiness).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TableDef {
    /// Column definitions: `(column_name, column_sql)` pairs, e.g.
    /// `("id", "TEXT PRIMARY KEY")`.
    pub columns: Vec<(String, String)>,
    /// `def.primaryKey` — e.g. `"PRIMARY KEY (scope, key)"`.
    pub primary_key: Option<String>,
}

impl TableDef {
    /// Convenience constructor for the common `{columns}`-only def.
    pub fn new(columns: Vec<(String, String)>) -> Self {
        Self {
            columns,
            primary_key: None,
        }
    }
}

/// Canonical array-index key: `ToString(ToUint32(s)) === s` and `< 2^32-1`
/// (JS `Object.entries` ordering rule).
fn array_index(s: &str) -> Option<u64> {
    if s.is_empty() || (s.len() > 1 && s.starts_with('0')) {
        return None;
    }
    if !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = s.parse().ok()?;
    (n < 4_294_967_295).then_some(n)
}

/// Port of `buildCreateTableSql` (`src/lib/db/schema.js:167`).
///
/// ```text
/// CREATE TABLE IF NOT EXISTS <name> (<col def>, <col def>, [primaryKey])
/// ```
pub fn build_create_table_sql(name: &str, def: &TableDef) -> String {
    // Object.entries order: canonical integer-index keys ascending, then
    // remaining keys in insertion order.
    let mut indexed: Vec<(u64, usize)> = Vec::new();
    let mut rest: Vec<usize> = Vec::new();
    for (i, (k, _)) in def.columns.iter().enumerate() {
        match array_index(k) {
            Some(n) => indexed.push((n, i)),
            None => rest.push(i),
        }
    }
    indexed.sort_by_key(|(n, _)| *n);

    let mut cols: Vec<String> = Vec::with_capacity(def.columns.len() + 1);
    for (_, i) in indexed.into_iter().chain(rest.into_iter().map(|i| (u64::MAX, i))) {
        let (k, v) = &def.columns[i];
        cols.push(format!("{k} {v}"));
    }

    // `if (def.primaryKey)` — truthy check; `""` is falsy in JS.
    if let Some(pk) = &def.primary_key
        && !pk.is_empty()
    {
        cols.push(pk.clone());
    }

    format!("CREATE TABLE IF NOT EXISTS {name} ({})", cols.join(", "))
}

// ---- transition-only NAPI bridge (feature `napi-compat`) --------------------

#[cfg(feature = "napi-compat")]
pub mod js;
#[cfg(feature = "napi-compat")]
mod napi;
#[cfg(feature = "napi-compat")]
pub mod port;
#[cfg(feature = "napi-compat")]
pub mod utf16;
#[cfg(feature = "napi-compat")]
pub(crate) mod wire;
