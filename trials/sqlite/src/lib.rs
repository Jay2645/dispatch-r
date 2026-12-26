//! This crate opens a database on a local disk. SQLite's WAL mode does not work
//! on a network share. See https://www.sqlite.org/wal.html for the reasons.

use std::path::Path;

use rusqlite::Connection;
use rusqlite_migration::{M, Migrations};

/// Opens the database at `path` and brings old data up to date with `steps`.
///
/// # Errors
///
/// Returns an error if a newer program wrote the database, or if SQLite cannot
/// read or write the file.
pub fn open(path: &Path, steps: &[M<'static>]) -> rusqlite_migration::Result<Connection> {
    let mut database = Connection::open(path)?;
    // If `fullfsync` is off, a Mac can report that data is on the disk before
    // the disk has written it.
    database.execute_batch("PRAGMA synchronous = FULL; PRAGMA fullfsync = ON;")?;
    Migrations::new(steps.to_vec()).to_latest(&mut database)?;
    database.execute_batch("PRAGMA journal_mode = WAL;")?;

    Ok(database)
}
