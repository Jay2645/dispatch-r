//! These tests read the sample railroad's locations from a file, then damage
//! the file the way a save in progress does.

use std::error::Error;
use std::path::Path;
use std::{fs, io};

use dispatchrr_server_shell::last_good_copy::{LastGoodCopy, ReadError};
use model_railroad_records::{Location, RecordFileError, read_locations};

const SAMPLE: &str = include_str!(
    "../../model-railroad-records/tests/layouts/sample.jmri/operations/OperationsLocationRoster.xml"
);

fn read_sample(file: &Path) -> io::Result<LastGoodCopy<Vec<Location>>> {
    let mut copy = LastGoodCopy::default();
    fs::write(file, SAMPLE)?;
    copy.read(file, read_locations);
    Ok(copy)
}

#[test]
fn a_good_read_gives_the_contents() {
    let folder = tempfile::tempdir().unwrap();
    let copy = read_sample(&folder.path().join("locations.xml")).unwrap();

    let expected = read_locations(SAMPLE.as_bytes()).unwrap();
    assert_eq!(copy.contents(), Some(&expected));
    assert!(copy.error().is_none());
}

#[test]
fn a_later_good_read_replaces_the_contents() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("locations.xml");
    let mut copy = read_sample(&file).unwrap();

    fs::write(&file, SAMPLE.replace("Pine Hollow", "Pine Ridge")).unwrap();
    copy.read(&file, read_locations);

    assert_eq!(copy.contents().unwrap()[0].name, "Pine Ridge");
}

#[test]
fn a_missing_file_keeps_the_earlier_contents() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("locations.xml");
    let mut copy = read_sample(&file).unwrap();

    fs::remove_file(&file).unwrap();
    copy.read(&file, read_locations);

    let error = copy.error().unwrap();
    assert_eq!(copy.contents().unwrap()[0].name, "Pine Hollow");
    assert!(matches!(error, ReadError::Unreadable(path, cause)
        if *path == file && cause.kind() == io::ErrorKind::NotFound));
    assert!(error.to_string().starts_with(file.to_str().unwrap()));
    assert!(error.source().unwrap().is::<io::Error>());
}

#[test]
fn an_empty_or_cut_short_file_keeps_the_earlier_contents() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("locations.xml");
    let first_half = &SAMPLE.as_bytes()[..SAMPLE.len() / 2];

    for unfinished in [b"", first_half] {
        let mut copy = read_sample(&file).unwrap();

        fs::write(&file, unfinished).unwrap();
        copy.read(&file, read_locations);

        let error = copy.error().unwrap();
        assert_eq!(copy.contents().unwrap()[0].name, "Pine Hollow");
        assert!(matches!(error, ReadError::Invalid(path, _) if *path == file));
        assert!(error.to_string().starts_with(file.to_str().unwrap()));
        assert!(error.source().unwrap().is::<RecordFileError>());
    }
}

#[test]
fn the_error_clears_after_the_next_good_read() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("locations.xml");
    let mut copy = LastGoodCopy::default();
    copy.read(&file, read_locations);
    assert!(copy.error().is_some());

    fs::write(&file, SAMPLE).unwrap();
    copy.read(&file, read_locations);

    assert!(copy.error().is_none());
    assert_eq!(copy.contents().unwrap()[0].name, "Pine Hollow");
}

#[test]
fn a_file_missing_from_the_start_has_no_contents() {
    let folder = tempfile::tempdir().unwrap();
    let mut copy = LastGoodCopy::default();
    assert!(copy.contents().is_none());
    assert!(copy.error().is_none());

    copy.read(&folder.path().join("locations.xml"), read_locations);

    assert!(copy.contents().is_none());
    assert!(copy.error().is_some());
}
