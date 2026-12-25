//! These tests read the sample railroad's locations from a file, then damage
//! the file the way a save in progress does.

use std::error::Error;
use std::path::Path;
use std::sync::mpsc;
use std::{fs, io, thread};

use dispatchrr_server_shell::last_good_copy::{LastGoodCopy, ReadError};
use jmri_records::{Location, RecordFileError, read_locations};

const SAMPLE: &str = include_str!(
    "../../jmri-records/tests/layouts/sample.jmri/operations/OperationsLocationRoster.xml"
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
    assert!(
        matches!(error.downcast_ref(), Some(ReadError::Unreadable(path, cause))
        if *path == file && cause.kind() == io::ErrorKind::NotFound)
    );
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
        assert!(matches!(error.downcast_ref(), Some(ReadError::Invalid(path, _)) if *path == file));
        assert!(error.to_string().starts_with(file.to_str().unwrap()));
        assert!(error.source().unwrap().is::<RecordFileError>());
    }
}

#[test]
fn the_error_clears_after_the_next_good_read() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("locations.xml");
    let mut copy = LastGoodCopy::default();
    fs::write(&file, "").unwrap();
    copy.read(&file, read_locations);
    assert!(copy.contents().is_none());
    assert!(copy.error().is_some());

    fs::write(&file, SAMPLE).unwrap();
    copy.read(&file, read_locations);

    assert!(copy.error().is_none());
    assert_eq!(copy.contents().unwrap()[0].name, "Pine Hollow");
}

#[test]
fn a_file_missing_from_the_start_is_an_empty_list_until_it_appears() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("locations.xml");
    let mut copy = LastGoodCopy::default();
    assert!(copy.contents().is_none());
    assert!(copy.error().is_none());

    copy.read(&file, read_locations);
    assert_eq!(copy.contents(), Some(&Vec::new()));
    assert!(copy.has_no_file());
    assert!(copy.error().is_none());

    fs::write(&file, "").unwrap();
    copy.read(&file, read_locations);
    assert!(copy.contents().is_none());
    assert!(!copy.has_no_file());
    assert!(copy.error().is_some());
}

// The path here is a folder. Reading a folder as a file always fails.
#[test]
fn a_file_that_is_there_but_cannot_be_read_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let mut copy = LastGoodCopy::default();

    copy.read(folder.path(), read_locations);

    assert!(copy.contents().is_none());
    assert!(
        matches!(copy.error().unwrap().downcast_ref(), Some(ReadError::Unreadable(path, _)) if path == folder.path())
    );
}

// The .bak file here is a link that points to itself. The system reports an
// error when we check if it exists.
#[cfg(unix)]
#[test]
fn a_backup_that_cannot_be_checked_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let backup = folder.path().join("locations.xml.bak");
    std::os::unix::fs::symlink(&backup, &backup).unwrap();
    let mut copy = LastGoodCopy::default();

    copy.read(&folder.path().join("locations.xml"), read_locations);

    assert!(copy.contents().is_none());
    assert!(
        matches!(copy.error().unwrap().downcast_ref(), Some(ReadError::Unreadable(_, cause))
        if cause.kind() != io::ErrorKind::NotFound)
    );
}

// This test saves a file 100 times. Each save starts without a .bak. The test
// renames the file, then waits for a read to finish before it writes the new
// file.
#[test]
fn a_file_is_never_taken_for_no_file_during_a_save() {
    for _ in 0..100 {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("locations.xml");
        fs::write(&file, SAMPLE).unwrap();

        let (read_ended, reads) = mpsc::channel();
        let save = thread::spawn({
            let file = file.clone();
            move || {
                fs::rename(&file, file.with_extension("xml.bak"))?;
                reads.try_iter().for_each(drop);
                reads.recv().map_err(io::Error::other)?;
                fs::write(&file, SAMPLE)
            }
        });

        // Once the save is done, the send fails and the loop ends.
        loop {
            let mut copy = LastGoodCopy::default();
            copy.read(&file, read_locations);
            assert!(!copy.has_no_file());

            if read_ended.send(()).is_err() {
                break;
            }
        }

        save.join().unwrap().unwrap();
    }
}

#[test]
fn a_new_path_does_not_show_the_contents_of_the_old_one() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("locations.xml");
    let empty = folder.path().join("empty.xml");
    let missing = folder.path().join("missing.xml");
    fs::write(&empty, "").unwrap();
    let mut copy = read_sample(&file).unwrap();

    copy.read(&empty, read_locations);
    assert!(copy.contents().is_none());
    assert!(
        matches!(copy.error().unwrap().downcast_ref(), Some(ReadError::Invalid(path, _)) if *path == empty)
    );

    copy.read(&file, read_locations);
    assert_eq!(copy.contents().unwrap()[0].name, "Pine Hollow");

    copy.read(&missing, read_locations);
    assert!(copy.has_no_file());
    assert!(copy.error().is_none());
}
