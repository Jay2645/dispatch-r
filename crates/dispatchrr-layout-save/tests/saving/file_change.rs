//! Each test puts one file in place in a pretend folder. The expected results
//! come from section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

use dispatchrr_layout_save::{FileChange, FileFingerprint, Outcome};

use crate::folder::{FAULTS, Fault, Folder, NAME, Write};

const NEW_FILE: &str = "cars.xml.new";
const KEPT_FILE: &str = "cars.xml.kept";
/// The number of steps that a change tries before it starts to put the old file
/// back. The crate has the same number.
const TRIES: usize = 6;
/// More steps than any change takes.
const EVERY_STEP: usize = 30;

fn change(old: Option<&str>, new: Option<&str>) -> FileChange {
    let fingerprint = |contents: &str| FileFingerprint::of(contents.as_bytes());
    FileChange {
        name: NAME.into(),
        new_file: NEW_FILE.into(),
        kept_file: KEPT_FILE.into(),
        old: old.map(fingerprint),
        new: new.map(fingerprint),
    }
}

fn replace() -> FileChange {
    change(Some("old"), Some("new"))
}

fn both_files(can_exchange: bool) -> Folder {
    Folder::new(&[(NAME, "old"), (NEW_FILE, "new")], can_exchange)
}

#[test]
fn a_replaced_file_is_never_missing_if_the_disk_can_exchange_files() {
    let folder = both_files(true);

    assert_eq!(replace().make(&folder), Outcome::Done);
    assert_eq!(folder.contents(NAME).unwrap(), "new");
    assert_eq!(folder.contents(KEPT_FILE).unwrap(), "old");
    assert_eq!(folder.contents(NEW_FILE), None);
    assert!(!folder.was_missing.get());
}

#[test]
fn the_old_file_is_kept_if_the_disk_cannot_exchange_files() {
    let folder = both_files(false);

    assert_eq!(replace().make(&folder), Outcome::Done);
    assert_eq!(folder.contents(NAME).unwrap(), "new");
    assert_eq!(folder.contents(KEPT_FILE).unwrap(), "old");
    assert_eq!(folder.contents(NEW_FILE), None);
}

#[test]
fn the_new_file_gets_the_kept_name_if_another_program_changed_the_old_file() {
    for can_exchange in [true, false] {
        let mut folder = both_files(can_exchange);
        folder.write = Some((0, Write::IntoTheOpenFile("theirs")));

        let outcome = replace().make(&folder);

        assert_eq!(outcome, Outcome::ChangedByAnotherProgram);
        assert_eq!(folder.contents(NAME).unwrap(), "theirs");
        assert_eq!(folder.contents(KEPT_FILE).unwrap(), "new");
        assert_eq!(folder.contents(NEW_FILE), None);
    }
}

#[test]
fn a_late_write_is_reported_even_if_the_old_file_cannot_get_its_name() {
    let mut folder = both_files(true);
    folder.write = Some((1, Write::IntoTheOpenFile("theirs")));
    folder.fails = Some((1..usize::MAX, Fault::BeforeTheStep));

    let outcome = replace().make(&folder);

    assert_eq!(outcome, Outcome::ChangedFileNotReturned("refused"));
    assert_eq!(folder.contents(NEW_FILE).unwrap(), "theirs");
}

#[test]
fn a_changed_old_file_that_cannot_go_back_to_its_name_is_reported() {
    let mut folder = both_files(true);
    folder.write = Some((0, Write::IntoTheOpenFile("theirs")));
    folder.fails = Some((2..usize::MAX, Fault::BeforeTheStep));

    let outcome = replace().make(&folder);

    assert_eq!(outcome, Outcome::ChangedFileNotReturned("refused"));
    assert_eq!(folder.contents(KEPT_FILE).unwrap(), "theirs");
}

#[test]
fn the_old_file_that_cannot_go_back_to_its_name_stays_under_the_kept_name() {
    let mut folder = both_files(false);
    folder.fails = Some((2..usize::MAX, Fault::BeforeTheStep));

    let outcome = replace().make(&folder);

    assert_eq!(outcome, Outcome::GaveUp("refused"));
    assert_eq!(folder.contents(NAME), None);
    assert_eq!(folder.contents(KEPT_FILE).unwrap(), "old");
}

#[test]
fn the_caller_is_told_if_the_old_file_keeps_the_new_files_temporary_name() {
    let mut folder = both_files(true);
    folder.fails = Some((1..usize::MAX, Fault::BeforeTheStep));

    let outcome = replace().make(&folder);

    assert_eq!(outcome, Outcome::DoneWithoutCleanup("refused"));
    assert_eq!(folder.contents(NEW_FILE).unwrap(), "old");
}

#[test]
fn the_caller_is_told_if_the_files_cannot_be_read_any_more() {
    for can_exchange in [true, false] {
        for write in [None, Some((0, Write::IntoTheOpenFile("theirs")))] {
            let mut folder = both_files(can_exchange);
            folder.write = write;
            folder.unreadable_from = Some((1, usize::MAX));

            let outcome = replace().make(&folder);

            assert_eq!(outcome, Outcome::StateUnknown("no answer"));
        }
    }
}

#[test]
fn a_file_that_goes_back_with_two_names_loses_the_spare_name() {
    // The last step that failed was a read of the file with two names.
    for (write, expected) in [
        (None, Outcome::GaveUp("cannot be read yet")),
        (
            Some((0, Write::IntoTheOpenFile("theirs"))),
            Outcome::ChangedByAnotherProgram,
        ),
    ] {
        let mut folder = both_files(false);
        folder.write = write;
        folder.fails = Some((2..2 + TRIES, Fault::BeforeTheStep));
        folder.also_fails = Some((2 + TRIES, Fault::HalfwayThroughAMove));

        let outcome = replace().make(&folder);

        assert_eq!(outcome, expected);
        assert_eq!(folder.contents(KEPT_FILE), None);
    }
}

#[test]
fn a_spare_name_that_cannot_be_removed_does_not_hide_how_the_file_was_left() {
    for (write, expected) in [
        (None, Outcome::GaveUp("refused")),
        (
            Some((0, Write::IntoTheOpenFile("theirs"))),
            Outcome::ChangedByAnotherProgram,
        ),
    ] {
        let mut folder = both_files(false);
        folder.write = write;
        folder.fails = Some((2..usize::MAX, Fault::BeforeTheStep));
        folder.also_fails = Some((2 + TRIES, Fault::HalfwayThroughAMove));

        let outcome = replace().make(&folder);

        assert_eq!(outcome, expected);
        assert_eq!(folder.contents(NAME), folder.contents(KEPT_FILE));
    }
}

#[test]
fn the_files_are_read_once_more_after_the_last_try() {
    for (write, expected) in [
        (None, Outcome::Done),
        // Another program wrote the same contents as Dispatch-R.
        (
            Some((0, Write::IntoTheOpenFile("new"))),
            Outcome::ChangedByAnotherProgram,
        ),
    ] {
        let mut folder = both_files(false);
        folder.write = write;
        folder.unreadable_from = Some((1, 2 * TRIES - 1));

        assert_eq!(replace().make(&folder), expected);
    }
}

#[test]
fn a_leftover_file_is_not_moved_to_the_name_of_a_new_file() {
    let folder = Folder::new(&[(NEW_FILE, "new"), (KEPT_FILE, "older")], true);

    let outcome = change(None, Some("new")).make(&folder);

    assert_eq!(outcome, Outcome::KeptNameInUse);
    assert_eq!(folder.contents(NAME), None);
    assert_eq!(folder.contents(KEPT_FILE).unwrap(), "older");

    let folder = Folder::new(&[(NAME, "new"), (KEPT_FILE, "older")], true);

    assert_eq!(change(None, Some("new")).make(&folder), Outcome::Done);
    assert_eq!(folder.contents(NAME).unwrap(), "new");
}

#[test]
fn no_file_is_read_while_the_name_is_missing() {
    let folder = both_files(false);

    assert_eq!(replace().make(&folder), Outcome::Done);
    assert!(folder.was_missing.get());
    assert!(!folder.read_while_missing.get());
}

#[test]
fn a_late_write_is_reported_even_if_the_contents_match_the_new_file() {
    for can_exchange in [true, false] {
        let mut folder = both_files(can_exchange);
        folder.write = Some((0, Write::IntoTheOpenFile("new")));

        let outcome = replace().make(&folder);

        assert_eq!(outcome, Outcome::ChangedByAnotherProgram);
        assert_eq!(folder.contents(NAME).unwrap(), "new");
    }
}

#[test]
fn nothing_moves_if_another_program_removed_the_kept_file() {
    let folder = Folder::new(&[(NAME, "new")], true);

    assert_eq!(replace().make(&folder), Outcome::ChangedByAnotherProgram);
    assert_eq!(folder.contents(NAME).unwrap(), "new");
}

#[test]
fn one_failed_step_does_not_stop_a_change() {
    for (can_exchange, fault, step) in every_failure() {
        let mut folder = both_files(can_exchange);
        folder.fails = Some((step..step + 1, fault));

        assert_eq!(replace().make(&folder), Outcome::Done);
        assert_eq!(folder.contents(NAME).unwrap(), "new");
        assert!(folder.holds("old"), "{fault:?} at step {step}");
    }
}

#[test]
fn the_name_is_not_missing_after_steps_that_keep_failing_for_a_while() {
    for (can_exchange, fault, step) in every_failure() {
        let mut folder = both_files(can_exchange);
        folder.fails = Some((step..step + TRIES, fault));

        let outcome = replace().make(&folder);

        let expected = match outcome {
            Outcome::Done | Outcome::DoneWithoutCleanup(_) => "new",
            Outcome::GaveUp(_) => "old",
            other => panic!("{other:?}: {fault:?} at step {step}"),
        };

        assert_eq!(folder.contents(NAME).unwrap(), expected);
        assert!(folder.holds("old"), "{fault:?} at step {step}");
    }
}

#[test]
fn another_programs_write_is_never_lost() {
    let mut writes = 0;

    for (can_exchange, fault, failed_step) in every_failure() {
        for (write, step) in every_write() {
            let mut folder = both_files(can_exchange);
            folder.fails = Some((failed_step..failed_step + 1, fault));
            folder.write = Some((step, write));

            let outcome = replace().make(&folder);

            if folder.steps_taken.get() <= step {
                continue;
            }

            writes += 1;

            let case = format!("{write:?} at {step}, {fault:?} at {failed_step}");
            assert_eq!(outcome, Outcome::ChangedByAnotherProgram, "{case}");
            assert_eq!(folder.contents(NAME).unwrap(), "theirs", "{case}");
        }
    }

    assert!(writes > 0, "another program wrote during the change");
}

#[test]
fn a_file_that_already_has_the_kept_name_is_not_lost() {
    for can_exchange in [true, false] {
        let files = [(NAME, "old"), (NEW_FILE, "new"), (KEPT_FILE, "older")];
        let folder = Folder::new(&files, can_exchange);

        assert_eq!(replace().make(&folder), Outcome::KeptNameInUse);
        assert_eq!(folder.contents(NAME).unwrap(), "old");
        assert_eq!(folder.contents(KEPT_FILE).unwrap(), "older");
    }
}

#[test]
fn a_kept_name_in_use_is_reported_even_if_every_try_fails() {
    let files = [(NAME, "old"), (NEW_FILE, "new"), (KEPT_FILE, "older")];
    let mut folder = Folder::new(&files, true);
    folder.unreadable_from = Some((0, 2 * TRIES));

    assert_eq!(replace().make(&folder), Outcome::KeptNameInUse);
}

#[test]
fn the_old_file_still_exists_if_no_step_ever_works_again() {
    for (can_exchange, fault, step) in every_failure() {
        let mut folder = both_files(can_exchange);
        folder.fails = Some((step..usize::MAX, fault));

        let outcome = replace().make(&folder);

        assert!(
            !matches!(outcome, Outcome::ChangedFileNotReturned(_)),
            "{fault:?} at step {step}"
        );
        assert!(folder.holds("old"), "{fault:?} at step {step}");
        assert!(folder.holds("new"), "{fault:?} at step {step}");
    }
}

#[test]
fn a_new_file_never_replaces_a_file_of_another_program() {
    let mut folder = Folder::new(&[(NEW_FILE, "new")], true);
    folder.write = Some((0, Write::AtTheName));

    let outcome = change(None, Some("new")).make(&folder);

    assert_eq!(outcome, Outcome::ChangedByAnotherProgram);
    assert_eq!(folder.contents(NAME).unwrap(), "theirs");
}

#[test]
fn a_file_that_another_program_removed_stays_removed() {
    let mut folder = Folder::new(&[(NEW_FILE, "new")], true);

    assert_eq!(replace().make(&folder), Outcome::ChangedByAnotherProgram);

    folder.fails = Some((0..usize::MAX, Fault::BeforeTheStep));

    assert_eq!(replace().make(&folder), Outcome::ChangedByAnotherProgram);
    assert_eq!(folder.contents(NAME), None);
}

#[test]
fn the_old_file_stays_if_the_new_file_is_really_gone() {
    for fails in [None, Some((0..usize::MAX, Fault::BeforeTheStep))] {
        let mut folder = Folder::new(&[(NAME, "old")], true);
        folder.fails = fails;

        assert_eq!(replace().make(&folder), Outcome::ChangedByAnotherProgram);

        assert_eq!(folder.names(), [NAME]);
        assert_eq!(folder.contents(NAME).unwrap(), "old");
        assert_eq!(folder.steps_taken.get(), 0);
    }
}

#[test]
fn a_changed_old_file_gets_its_name_back_if_the_name_is_missing() {
    let mut folder = both_files(true);
    folder.fails = Some((1..2, Fault::BeforeTheStep));
    folder.write = Some((1, Write::IntoTheOpenFileAndRemoveTheName));

    let outcome = replace().make(&folder);

    assert_eq!(outcome, Outcome::ChangedByAnotherProgram);
    assert_eq!(folder.contents(NAME).unwrap(), "theirs");
}

#[test]
fn a_file_is_created_even_if_one_step_fails() {
    for (can_exchange, fault, step) in every_failure() {
        let mut folder = Folder::new(&[(NEW_FILE, "new")], can_exchange);
        folder.fails = Some((step..step + 1, fault));

        assert_eq!(change(None, Some("new")).make(&folder), Outcome::Done);
        assert_eq!(folder.contents(NAME).unwrap(), "new");
        assert_eq!(folder.contents(NEW_FILE), None);
    }
}

#[test]
fn a_file_is_not_created_if_the_steps_keep_failing() {
    let mut folder = Folder::new(&[(NEW_FILE, "new")], true);
    folder.fails = Some((0..TRIES, Fault::BeforeTheStep));

    let outcome = change(None, Some("new")).make(&folder);

    assert_eq!(outcome, Outcome::GaveUp("refused"));
    assert_eq!(folder.contents(NAME), None);
}

#[test]
fn a_removed_file_is_kept_even_if_one_step_fails() {
    for (can_exchange, fault, step) in every_failure() {
        let mut folder = Folder::new(&[(NAME, "old")], can_exchange);
        folder.fails = Some((step..step + 1, fault));

        assert_eq!(change(Some("old"), None).make(&folder), Outcome::Done);
        assert_eq!(folder.contents(NAME), None);
        assert_eq!(folder.contents(KEPT_FILE).unwrap(), "old");
    }
}

#[test]
fn a_removed_file_comes_back_if_another_program_was_writing_it() {
    let mut folder = Folder::new(&[(NAME, "old")], false);
    folder.write = Some((0, Write::IntoTheOpenFile("theirs")));

    let outcome = change(Some("old"), None).make(&folder);

    assert_eq!(outcome, Outcome::ChangedByAnotherProgram);
    assert_eq!(folder.contents(NAME).unwrap(), "theirs");
}

/// Returns every fault at every step. Each case is in the list twice, first for
/// a disk that can swap files and then for a disk that cannot.
fn every_failure() -> impl Iterator<Item = (bool, Fault, usize)> {
    [true, false].into_iter().flat_map(|can_exchange| {
        FAULTS
            .into_iter()
            .flat_map(move |fault| (0..EVERY_STEP).map(move |step| (can_exchange, fault, step)))
    })
}

fn every_write() -> impl Iterator<Item = (Write, usize)> {
    [Write::IntoTheOpenFile("theirs"), Write::AtTheName]
        .into_iter()
        .flat_map(|write| (0..EVERY_STEP).map(move |step| (write, step)))
}

/// Returns a change that swaps two files, one that moves two files, one that
/// creates a file, and one that removes a file.
fn each_kind_of_change() -> [(FileChange, Folder); 4] {
    [
        (replace(), both_files(true)),
        (replace(), both_files(false)),
        (
            change(None, Some("new")),
            Folder::new(&[(NEW_FILE, "new")], true),
        ),
        (
            change(Some("old"), None),
            Folder::new(&[(NAME, "old")], true),
        ),
    ]
}

#[test]
fn a_change_is_done_only_after_its_folder_is_flushed() {
    for (change, folder) in each_kind_of_change() {
        folder.failed_flushes.set(2);

        assert_eq!(change.make(&folder), Outcome::Done);
        assert_eq!(folder.failed_flushes.get(), 0);
    }
}

#[test]
fn a_change_is_not_done_if_its_folder_cannot_be_flushed() {
    for (change, folder) in each_kind_of_change() {
        folder.failed_flushes.set(usize::MAX);

        assert_eq!(change.make(&folder), Outcome::StateUnknown("not flushed"));
    }
}

#[test]
fn a_leftover_file_does_not_hide_that_the_folder_cannot_be_flushed() {
    let mut folder = both_files(true);
    folder.fails = Some((1..usize::MAX, Fault::BeforeTheStep));
    folder.failed_flushes.set(usize::MAX);

    let outcome = replace().make(&folder);

    assert_eq!(outcome, Outcome::StateUnknown("not flushed"));
}
