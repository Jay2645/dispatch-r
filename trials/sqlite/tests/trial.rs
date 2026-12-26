//! These tests show whether SQLite (https://www.sqlite.org/) works on this
//! computer. The database is on a local disk.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use rusqlite::{ErrorCode, params};
use rusqlite_migration::{Error, M, MigrationDefinitionError};
use sqlite_trial::open;
use tempfile::tempdir;

const FIRST: M<'static> =
    M::up("CREATE TABLE log(request TEXT PRIMARY KEY, value TEXT NOT NULL) STRICT;");
const SECOND: M<'static> = M::up("ALTER TABLE log ADD COLUMN sender TEXT;");
const LOG_LINES: i64 = 100_000;
const STOPPED_LINES: i64 = 10_000;

#[test]
fn old_data_is_updated_and_newer_data_is_refused() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("Étagère.sqlite3");
    let old = open(&path, &[FIRST]).unwrap();
    old.execute("INSERT INTO log VALUES('a', 'shelf 3')", [])
        .unwrap();
    drop(old);

    let new = open(&path, &[FIRST, SECOND]).unwrap();
    let value: String = new
        .query_row("SELECT value FROM log WHERE sender IS NULL", [], |row| {
            row.get(0)
        })
        .unwrap();
    drop(new);

    assert_eq!(value, "shelf 3");
    let refused = open(&path, &[FIRST]).unwrap_err();
    assert_eq!(
        refused,
        Error::MigrationDefinition(MigrationDefinitionError::DatabaseTooFarAhead)
    );
}

#[test]
fn a_request_that_arrives_twice_is_refused() {
    let folder = tempdir().unwrap();
    let database = open(&folder.path().join("live"), &[FIRST]).unwrap();
    let insert = "INSERT INTO log VALUES('a', 'shelf 3')";
    database.execute(insert, []).unwrap();

    let refused = database.execute(insert, []).unwrap_err();
    assert_eq!(
        refused.sqlite_error_code(),
        Some(ErrorCode::ConstraintViolation)
    );
}

#[test]
fn a_copy_in_one_file_has_everything() {
    let folder = tempdir().unwrap();
    let mut live = open(&folder.path().join("live"), &[FIRST]).unwrap();
    let change = live.transaction().unwrap();

    for line in 0..LOG_LINES {
        let request = format!("request {line}");
        change
            .execute(
                "INSERT INTO log VALUES(?1, ?2)",
                params![request, "shelf 3"],
            )
            .unwrap();
    }

    change.commit().unwrap();
    let start = Instant::now();
    live.execute("INSERT INTO log VALUES('single', 'shelf 3')", [])
        .unwrap();
    println!("one save took {:?}", start.elapsed());

    let copy = folder.path().join("copy");
    let start = Instant::now();
    live.execute("VACUUM INTO ?1", [copy.to_str().unwrap()])
        .unwrap();
    println!("the copy took {:?}", start.elapsed());

    let lines: i64 = open(&copy, &[FIRST])
        .unwrap()
        .query_row("SELECT count(*) FROM log", [], |row| row.get(0))
        .unwrap();
    assert_eq!(lines, LOG_LINES + 1);
}

/// The test `a_change_that_stopped_partway_is_gone` starts a second process,
/// which runs only `stop_partway` and ends in the middle of a change.
#[test]
fn stop_partway() {
    let Ok(path) = std::env::var("TRIAL_DATABASE") else {
        return;
    };
    let mut database = open(Path::new(&path), &[FIRST]).unwrap();
    database
        .execute("INSERT INTO log VALUES('finished', 'shelf 3')", [])
        .unwrap();
    // With a small cache, SQLite writes a part of the change to the disk before
    // the change is finished.
    database.execute_batch("PRAGMA cache_size = 10;").unwrap();
    let change = database.transaction().unwrap();

    for line in 0..STOPPED_LINES {
        let request = format!("stopped {line}");
        change
            .execute("INSERT INTO log VALUES(?1, 'shelf 4')", [request])
            .unwrap();
    }

    std::process::abort();
}

#[test]
fn a_change_that_stopped_partway_is_gone() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("live");
    let status = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "stop_partway"])
        .env("TRIAL_DATABASE", &path)
        .status()
        .unwrap();
    assert!(!status.success());

    let written = fs::metadata(folder.path().join("live-wal")).unwrap().len();
    assert!(written > 100_000, "only {written} bytes were on the disk");

    let database = open(&path, &[FIRST]).unwrap();
    let request: String = database
        .query_row("SELECT group_concat(request) FROM log", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(request, "finished");
}
