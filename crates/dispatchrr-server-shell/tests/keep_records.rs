//! A made-up storage module supplies the records for these tests.

use std::error::Error;
use std::io;
use std::path::Path;
use std::sync::Arc;

use dispatchrr_server_shell::last_good_copy::{LastGoodCopy, NoLongerThere, UnknownFolder};

const SHELF: &str = "train-room/shelf";

type Reason = Arc<dyn Error + Send + Sync>;

type KeptRecords = LastGoodCopy<Vec<&'static str>>;

fn good_copy() -> KeptRecords {
    let mut copy = KeptRecords::default();
    copy.update(Some(Path::new(SHELF)), Ok(Some(vec!["PHW 10"])));
    copy
}

fn cannot_read(copy: &mut KeptRecords, folder: Option<&str>) {
    let reason = Arc::new(io::Error::other("the drive is not connected"));
    copy.update(folder.map(Path::new), Err(reason));
}

#[test]
fn each_good_read_replaces_the_records() {
    let mut copy = good_copy();
    assert_eq!(copy.contents().unwrap(), &["PHW 10"]);
    assert!(!copy.has_no_file());
    assert!(copy.error().is_none());

    copy.update(Some(Path::new(SHELF)), Ok(Some(vec!["PHW 11"])));
    assert_eq!(copy.contents().unwrap(), &["PHW 11"]);
}

#[test]
fn records_stay_while_they_cannot_be_read() {
    let mut copy = good_copy();

    for folder in [Some(SHELF), None] {
        cannot_read(&mut copy, folder);
        assert_eq!(copy.contents().unwrap(), &["PHW 10"]);
        assert!(copy.error().unwrap().is::<io::Error>());
    }

    copy.update(Some(Path::new(SHELF)), Ok(Some(vec![])));
    assert_eq!(copy.contents().unwrap(), &[""; 0]);
    assert!(copy.error().is_none());
}

// Acts as if the storage module looked in the folder and found no records. The
// old records must stay, and the error must name the folder.
fn read_no_records(copy: &mut KeptRecords, records: &[&str]) {
    copy.update(Some(Path::new(SHELF)), Ok(None));

    assert_eq!(copy.contents().map(Vec::as_slice), Some(records));
    let error = copy.error();
    let is_expected =
        |error: &Reason| error.is::<NoLongerThere>() && error.to_string().starts_with(SHELF);
    assert!(error.is_some_and(is_expected));
}

#[test]
fn the_last_records_stay_if_a_new_read_finds_no_records() {
    for records in [vec!["PHW 10"], vec![]] {
        let mut copy = KeptRecords::default();
        copy.update(Some(Path::new(SHELF)), Ok(Some(records.clone())));

        read_no_records(&mut copy, &records);
        read_no_records(&mut copy, &records);
        cannot_read(&mut copy, Some(SHELF));
        read_no_records(&mut copy, &records);

        copy.update(Some(Path::new(SHELF)), Ok(Some(records.clone())));
        assert_eq!(copy.contents(), Some(&records));
        assert!(copy.error().is_none());
    }
}

#[test]
fn a_type_that_was_never_there_is_an_empty_list() {
    let mut copy = KeptRecords::default();
    assert_eq!(copy.contents(), None);
    assert!(copy.error().is_none());

    for _ in 0..2 {
        copy.update(Some(Path::new(SHELF)), Ok(None));
        assert_eq!(copy.contents(), Some(&vec![]));
        assert!(copy.has_no_file());
        assert!(copy.error().is_none());
    }

    // Someone may have added records since the last read. An empty list would
    // hide them.
    cannot_read(&mut copy, Some(SHELF));
    assert_eq!(copy.contents(), None);
    assert!(copy.error().is_some());

    copy.update(Some(Path::new(SHELF)), Ok(None));
    assert_eq!(copy.contents(), Some(&vec![]));
    assert!(copy.error().is_none());
}

#[test]
fn no_folder_and_no_records_is_an_error() {
    for mut copy in [KeptRecords::default(), good_copy()] {
        let before = copy.contents().cloned();

        copy.update(None, Ok(None));

        assert_eq!(copy.contents().cloned(), before);

        let error = copy.error().unwrap();
        assert!(error.is::<UnknownFolder>());
        assert_eq!(
            error.to_string(),
            "the storage module cannot find the folder for these records"
        );
    }
}

#[test]
fn a_new_folder_does_not_show_the_records_of_the_old_folder() {
    let mut copy = good_copy();
    cannot_read(&mut copy, None);
    cannot_read(&mut copy, Some("train-room/cabinet"));
    assert_eq!(copy.contents(), None);
    assert!(copy.error().is_some());

    let mut copy = good_copy();
    copy.update(Some(Path::new("train-room/cabinet")), Ok(None));
    assert_eq!(copy.contents(), Some(&vec![]));
    assert!(copy.error().is_none());
}

// The records were read before the storage module could name the folder.
#[test]
fn the_first_known_folder_does_not_drop_the_records() {
    let failure: Reason = Arc::new(io::Error::other("the drive is not connected"));

    for result in [Ok(None), Err(failure)] {
        let mut copy = KeptRecords::default();
        copy.update(None, Ok(Some(vec!["PHW 10"])));

        copy.update(Some(Path::new(SHELF)), result);

        assert_eq!(copy.contents().unwrap(), &["PHW 10"]);
        assert!(copy.error().is_some());
    }
}

#[test]
fn new_records_replace_the_old_records_if_the_folder_is_unknown() {
    let mut records = good_copy();
    cannot_read(&mut records, None);

    records.update(None, Ok(Some(vec!["PHW 11"])));

    assert_eq!(records.contents().unwrap(), &["PHW 11"]);
    assert!(records.error().is_none());
}

// We do not know which folder the new records came from. It may be the folder
// named `cabinet`.
#[test]
fn records_read_with_no_folder_stay_if_a_new_folder_has_no_records() {
    let mut copy = good_copy();
    copy.update(None, Ok(Some(vec!["PHW 11"])));

    copy.update(Some(Path::new("train-room/cabinet")), Ok(None));

    assert_eq!(copy.contents().unwrap(), &["PHW 11"]);
    assert!(copy.error().unwrap().is::<NoLongerThere>());
}
