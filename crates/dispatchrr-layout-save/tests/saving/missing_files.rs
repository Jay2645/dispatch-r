//! These tests check that a lost file of the extras gets its name back and that
//! a removed file stays removed. The expected results come from section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;
use dispatchrr_layout_save::{
    FailureReason, FileFingerprint, MissingFile, OldFile, PutBackFailure, Recovered, SaveFailure,
    SaveJob, SaveStep, put_extras_back, recover, save,
};

use crate::folder::{FAULTS, Fault, Folder, Write};
use crate::save::{LOG, NOTE};

pub const LAYOUT: &str = "extras/layout.json";

type Missing = MissingFile<&'static str>;

/// Every save in these tests has an ID made from this digit.
const SAVE: u8 = 7;
/// This number is larger than the number of steps that any test needs to save a
/// file or to put files back.
const EVERY_STEP: usize = 100;
const FOREVER: usize = 100_000;

/// Makes the ID of a write from one digit. The digit is from 2 to 7.
pub fn id(digit: u8) -> PermanentId {
    digit.to_string().repeat(13).parse().unwrap()
}

/// Returns the temporary name that a write gives the file `name`. The digit
/// shows which write made the name.
pub fn temporary(name: &str, digit: u8, mark: &str) -> String {
    format!("{name}.{}.dispatch-r-{mark}", id(digit))
}

fn put_back(folder: &Folder) -> Result<Vec<Missing>, PutBackFailure<&'static str>> {
    let folders = ["extras", "extras/backups"].map(PathBuf::from);
    put_extras_back(folder, &folders.into(), Path::new(NOTE))
}

fn extras(files: &[(&str, &str)]) -> Folder {
    Folder::with_target(LAYOUT, files, true)
}

/// Describes a missing file. The listed temporary files are all that is left of
/// it.
fn missing(name: &str, put_back: Option<&str>, files: &[&str]) -> Missing {
    MissingFile {
        name: name.into(),
        put_back: put_back.map(PathBuf::from),
        temporary_files: files.iter().map(PathBuf::from).collect(),
        left_behind: Vec::new(),
    }
}

fn step(path: &str, old: &str, new: Option<&str>) -> SaveStep {
    let copy = format!("extras/backups/{}", path.trim_start_matches("extras/"));
    SaveStep {
        path: path.into(),
        old: Some(OldFile {
            fingerprint: FileFingerprint::of(old.as_bytes()),
            copy: copy.into(),
            is_kept: false,
        }),
        new: new.map(|new| new.as_bytes().to_vec()),
    }
}

/// Saves a new change log and then removes the layout file.
fn removal() -> SaveJob {
    SaveJob {
        id: id(SAVE),
        used: Vec::new(),
        steps: vec![
            step(LOG, "old log", Some("new log")),
            step(LAYOUT, "old", None),
        ],
        changes: serde_json::Value::Null,
    }
}

fn remove_layout(folder: &Folder) -> Result<Vec<(PathBuf, &'static str)>, SaveFailure<&str>> {
    save(folder, Path::new(NOTE), &removal())
}

/// Returns a folder that is ready for a test to remove the layout file. An
/// earlier write of that file has left an old file in the folder.
fn before_removal(can_exchange: bool) -> Folder {
    let older = temporary(LAYOUT, 2, "old");
    let files = [(LAYOUT, "old"), (LOG, "old log"), (older.as_str(), "older")];
    Folder::with_target(LAYOUT, &files, can_exchange)
}

/// Checks that the removed layout file stays removed when Dispatch-R starts
/// again.
fn assert_stays_removed(folder: &Folder, case: &str) {
    assert_eq!(folder.contents(LAYOUT), None, "{case}");
    put_back(folder).unwrap();
    assert_eq!(folder.contents(LAYOUT), None, "{case}");
}

#[test]
fn nothing_happens_if_no_file_is_missing() {
    let older = temporary(LAYOUT, 2, "old");
    let folder = extras(&[(LAYOUT, "now"), (&older, "older")]);

    assert_eq!(put_back(&folder).unwrap(), []);

    assert_eq!(folder.steps_taken.get(), 0);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "now");
}

#[test]
fn an_old_file_goes_back_and_is_reported_with_every_other_leftover() {
    let old = temporary(LAYOUT, 2, "old");
    let new = temporary(LAYOUT, 2, "new");
    let swapped = temporary(LAYOUT, 3, "new");
    let removed = temporary(LAYOUT, 4, "removed");
    let folder = extras(&[
        (&old, "old"),
        (&new, "new"),
        (&swapped, "older"),
        (&removed, "oldest"),
    ]);

    let result = put_back(&folder).unwrap();

    let expected = missing(LAYOUT, Some(&old), &[&new, &old, &swapped]);
    assert_eq!(result, [expected]);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
    let names = [LAYOUT, &new, &swapped, &removed].map(str::to_owned);
    assert_eq!(folder.names(), names);
}

#[test]
fn an_old_file_without_a_new_file_beside_it_goes_back() {
    let old = temporary(LAYOUT, 2, "old");
    let folder = extras(&[(&old, "old")]);

    let result = put_back(&folder).unwrap();

    assert_eq!(result, [missing(LAYOUT, Some(&old), &[&old])]);
    assert_eq!(folder.names(), [LAYOUT]);
}

#[test]
fn a_new_file_alone_is_reported_and_stays() {
    let new = temporary(LAYOUT, 2, "new");
    let folder = extras(&[(&new, "new")]);

    let result = put_back(&folder).unwrap();

    assert_eq!(result, [missing(LAYOUT, None, &[&new])]);
    assert_eq!(folder.names(), [new]);
}

#[test]
fn a_removed_file_is_not_put_back_or_reported() {
    let removed = temporary(LAYOUT, 2, "removed");
    let folder = extras(&[(&removed, "old")]);

    assert_eq!(put_back(&folder).unwrap(), []);
    assert_eq!(folder.names(), [removed]);
}

/// Each case lists the writes that left an old file and the writes that left a
/// new file. The last value is the digit of the write whose old file should be
/// put back.
#[test]
fn only_one_old_file_with_its_own_new_file_is_chosen() {
    let cases: [(&[u8], &[u8], Option<u8>); 5] = [
        (&[2, 3], &[3], Some(3)),
        (&[2, 3], &[2], Some(2)),
        (&[2, 3], &[], None),
        (&[2, 3], &[4], None),
        (&[2, 3, 4], &[2, 3], None),
    ];

    for (old, new, chosen) in cases {
        let folder = extras(&[]);
        let mut names = BTreeSet::new();

        for (digits, mark) in [(old, "old"), (new, "new")] {
            for digit in digits {
                let name = temporary(LAYOUT, *digit, mark);
                folder.set(&name, Some(&format!("{mark} {digit}")));
                names.insert(name);
            }
        }

        let result = put_back(&folder).unwrap();

        let chosen_file = chosen.map(|digit| temporary(LAYOUT, digit, "old"));
        let names: Vec<_> = names.iter().map(String::as_str).collect();
        let expected = missing(LAYOUT, chosen_file.as_deref(), &names);
        assert_eq!(result, [expected]);
        let contents = chosen.map(|digit| format!("old {digit}"));
        assert_eq!(folder.contents(LAYOUT), contents, "{old:?}, {new:?}");
    }
}

#[test]
fn a_file_whose_name_only_looks_temporary_stays() {
    for name in [
        "extras/layout.json.dispatch-r-old",
        "extras/layout.json.222222222222.dispatch-r-old",
        "extras/layout.json.zzzzzzzzzzzzz.dispatch-r-old",
        "extras/layout.json.2222222222222.dispatch-r-OLD",
        "extras/layout.json.2222222222222.dispatch-r-old.txt",
        "extras/layout.json2222222222222.dispatch-r-old",
        "extras/2222222222222.dispatch-r-old",
        "extras/.2222222222222.dispatch-r-old",
        "extras/..2222222222222.dispatch-r-old",
        "extras/...2222222222222.dispatch-r-old",
        "extras/a.2222222222222.dispatch-r-removed.3333333333333.dispatch-r-old",
    ] {
        let folder = extras(&[(name, "a person's file")]);

        assert_eq!(put_back(&folder).unwrap(), [], "{name}");

        assert_eq!(folder.steps_taken.get(), 0, "{name}");
        assert_eq!(folder.names(), [name]);
    }
}

#[test]
fn files_in_a_folder_that_the_caller_did_not_name_stay() {
    let old = temporary("cars.xml", 2, "old");
    let folder = extras(&[(&old, "old")]);

    assert_eq!(put_back(&folder).unwrap(), []);
    assert_eq!(folder.names(), [old]);
}

#[test]
fn a_put_back_that_stops_at_any_step_can_run_again() {
    for step in 0..EVERY_STEP {
        for fault in FAULTS {
            let old = temporary(LAYOUT, 2, "old");
            let mut folder = extras(&[(&old, "old")]);
            folder.stop_at(step, fault);
            let first = put_back(&folder);
            let is_over = folder.steps_taken.get() <= step;
            assert!(folder.still_has_the_first_file());
            assert!(folder.holds("old"), "{fault:?} at {step}: {first:?}");
            folder.restart();

            put_back(&folder).unwrap();

            let contents = folder.contents(LAYOUT);
            assert_eq!(contents.as_deref(), Some("old"), "{fault:?} at {step}");

            if is_over {
                return;
            }
        }
    }

    panic!("putting the files back never finished");
}

#[test]
fn one_failed_step_does_not_stop_a_put_back() {
    for step in 0..2 {
        for fault in FAULTS {
            let old = temporary(LAYOUT, 2, "old");
            let mut folder = extras(&[(&old, "old")]);
            folder.fails = Some((step..step + 1, fault));

            let result = put_back(&folder).unwrap();

            let case = format!("{fault:?} at {step}");
            assert_eq!(result, [missing(LAYOUT, Some(&old), &[&old])], "{case}");
            assert_eq!(folder.names(), [LAYOUT], "{case}");
        }
    }
}

#[test]
fn an_old_name_that_cannot_be_removed_after_a_put_back_is_reported() {
    let old = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(&old, "old")]);
    folder.fails = Some((0..1, Fault::HalfwayThroughAMove));
    folder.stuck.insert(old.as_str().into());

    let result = put_back(&folder).unwrap();

    let mut expected = missing(LAYOUT, Some(&old), &[&old]);
    expected.left_behind = vec![(old.into(), "refused")];
    assert_eq!(result, [expected]);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
}

#[test]
fn a_file_that_cannot_go_back_does_not_stop_the_others() {
    let old_log = temporary(LOG, 2, "old");
    let old_layout = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(&old_log, "log"), (&old_layout, "layout")]);
    folder.fails = Some((0..6, Fault::BeforeTheStep));

    let failure = put_back(&folder).unwrap_err();

    assert!(matches!(
        failure.reasons.as_slice(),
        [FailureReason::NotInPlace(name, _)] if name == Path::new(LAYOUT)
    ));
    let expected = [
        missing(LAYOUT, None, &[&old_layout]),
        missing(LOG, Some(&old_log), &[&old_log]),
    ];
    assert_eq!(failure.missing, expected);
    assert_eq!(folder.contents(LOG).unwrap(), "log");
    assert_eq!(folder.contents(&old_layout).unwrap(), "layout");
}

#[test]
fn a_file_that_appears_late_keeps_its_contents() {
    let old = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(&old, "old")]);
    folder.write = Some((0, Write::AtTheName));

    let failure = put_back(&folder).unwrap_err();

    assert_eq!(failure.missing, [missing(LAYOUT, None, &[&old])]);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "theirs");
    assert_eq!(folder.contents(&old).unwrap(), "old");
}

#[test]
fn a_share_that_answers_late_does_not_change_the_result() {
    let old = temporary(LAYOUT, 2, "old");
    let new = temporary(LAYOUT, 2, "new");
    let older = temporary(LAYOUT, 3, "old");

    for name in [&old, &new, &older] {
        let folder = extras(&[(&old, "old"), (&new, "new"), (&older, "older")]);
        // The share hides one file until five waits have passed. The code looks
        // six times, with a wait between the looks, so the last look finds the
        // file.
        folder
            .missing_until
            .borrow_mut()
            .insert(name.as_str().into(), 5);

        let result = put_back(&folder).unwrap();

        let expected = missing(LAYOUT, Some(&old), &[&new, &old, &older]);
        assert_eq!(result, [expected], "{name}");
        assert_eq!(folder.contents(LAYOUT).unwrap(), "old", "{name}");
    }
}

#[test]
fn an_old_file_that_is_listed_but_gets_no_answer_for_a_moment_goes_back() {
    let old = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(&old, "old")]);
    // The share answers every look at the folder and at the real name. The code
    // waits ten times for those looks. After that, the share gives no answer
    // for the old file during three waits.
    folder.silent = Some((old.as_str().into(), 10..13));

    put_back(&folder).unwrap();

    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
}

#[test]
fn a_try_without_an_answer_does_not_count_as_a_look() {
    let old = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(LAYOUT, "now"), (&old, "old")]);
    // The share lists the folder while the first five waits pass. Then a read
    // of the layout file gets no answer four times. After that, four reads
    // wrongly report the file as missing.
    folder.silent = Some((LAYOUT.into(), 5..9));
    let late = (LAYOUT.into(), 13);
    folder.missing_until.borrow_mut().extend([late]);

    assert_eq!(put_back(&folder).unwrap(), []);
    assert_eq!(folder.steps_taken.get(), 0);

    let mut folder = extras(&[(&old, "old")]);
    folder.silent = Some(("extras".into(), 0..4));
    let late = (old.as_str().into(), 9);
    folder.missing_until.borrow_mut().extend([late]);

    put_back(&folder).unwrap();
    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
}

#[test]
fn a_folder_that_cannot_be_read_is_reported_and_nothing_moves() {
    let old = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(&old, "old")]);
    folder.silent = Some(("extras".into(), 0..FOREVER));

    let failure = put_back(&folder).unwrap_err();

    let [FailureReason::Check(check)] = failure.reasons.as_slice() else {
        panic!("{failure:?}");
    };
    assert_eq!(check.unreadable, [(PathBuf::from("extras"), "no answer")]);
    assert_eq!(failure.missing, []);
    assert_eq!(folder.steps_taken.get(), 0);
    // The code gives up after a while because a caller may be waiting.
    assert_eq!(folder.waits.get(), 5);
}

#[test]
fn a_real_name_that_cannot_be_read_is_reported_and_nothing_moves() {
    let old = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(&old, "old")]);
    folder.silent = Some((LAYOUT.into(), 0..FOREVER));

    let failure = put_back(&folder).unwrap_err();

    let [FailureReason::Check(check)] = failure.reasons.as_slice() else {
        panic!("{failure:?}");
    };
    assert_eq!(check.unreadable, [(PathBuf::from(LAYOUT), "no answer")]);
    assert_eq!(folder.steps_taken.get(), 0);
}

#[test]
fn a_removal_whose_deletion_fails_stays_removed() {
    for can_exchange in [true, false] {
        let mut folder = before_removal(can_exchange);
        let removed = temporary(LAYOUT, SAVE, "removed");
        folder.stuck.insert(removed.as_str().into());

        let left = remove_layout(&folder).unwrap();

        assert_eq!(left, [(removed.as_str().into(), "refused")]);
        assert_eq!(folder.contents(&removed).unwrap(), "old");
        assert_stays_removed(&folder, "");
    }
}

/// Saves the layout file. The share then refuses to delete the old file.
fn write_that_leaves_its_old_file() -> Folder {
    let mut folder = extras(&[(LAYOUT, "first"), (LOG, "old log")]);
    let old_file = temporary(LAYOUT, 2, "old");
    folder.stuck.insert(old_file.as_str().into());
    let job = SaveJob {
        id: id(2),
        used: Vec::new(),
        steps: vec![step(LAYOUT, "first", Some("old"))],
        changes: serde_json::Value::Null,
    };
    let left = save(&folder, Path::new(NOTE), &job).unwrap();
    // The next save makes a new copy of the old layout file.
    folder.set("extras/backups/layout.json", None);
    assert_eq!(left, [(old_file.into(), "refused")]);
    folder
}

#[test]
fn a_file_that_is_lost_after_a_write_gets_its_old_contents_back() {
    let folder = write_that_leaves_its_old_file();
    folder.set(LAYOUT, None);

    let result = put_back(&folder).unwrap();

    let old = temporary(LAYOUT, 2, "old");
    assert_eq!(result, [missing(LAYOUT, Some(&old), &[&old])]);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "first");
}

#[test]
fn a_removal_after_a_write_that_left_its_old_file_stays_removed() {
    let mut folder = write_that_leaves_its_old_file();
    folder.stuck.clear();

    assert_eq!(remove_layout(&folder).unwrap(), []);

    assert_stays_removed(&folder, "");
    assert!(!folder.holds("first"));
}

#[test]
fn a_removal_is_refused_if_an_older_file_cannot_be_deleted() {
    let folder = write_that_leaves_its_old_file();
    let before = folder.all_contents();

    let failure = remove_layout(&folder).unwrap_err();

    let old = temporary(LAYOUT, 2, "old");
    assert!(matches!(
        failure.reason,
        FailureReason::OlderFileNotDeleted(name, "refused") if name == Path::new(&old)
    ));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(failure.left_behind, []);
    assert_eq!(folder.all_contents(), before);
}

#[test]
fn an_older_file_that_is_listed_late_is_deleted_before_a_removal() {
    let folder = before_removal(true);
    let older = temporary(LAYOUT, 2, "old");
    // The share does not list the older file until the save has waited five
    // times.
    folder.missing_until.borrow_mut().insert(older.into(), 5);

    remove_layout(&folder).unwrap();

    assert_stays_removed(&folder, "");
    assert!(!folder.holds("older"));
}

#[test]
fn a_folder_that_cannot_be_listed_stops_a_removal() {
    let mut folder = before_removal(true);
    // Writing the note takes two steps, and writing the new change log takes
    // one.
    folder.unreadable_from = Some((3, FOREVER));

    let failure = remove_layout(&folder).unwrap_err();

    assert!(matches!(failure.reason, FailureReason::Check(_)));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
    assert!(folder.holds("older"));
}

#[test]
fn an_older_file_stays_if_the_real_file_is_lost_or_changed() {
    for write in [Write::RemoveTheName, Write::AtTheName] {
        let mut folder = before_removal(true);
        folder.write = Some((2, write));

        let failure = remove_layout(&folder).unwrap_err();

        assert!(matches!(
            failure.reason,
            FailureReason::Check(check) if check.changed == [Path::new(LAYOUT)]
        ));
        assert!(folder.holds("older"), "{write:?}");
        assert_eq!(folder.contents(LOG).unwrap(), "old log");
    }
}

#[test]
fn a_save_deletes_older_files_only_for_the_extras_that_it_removes() {
    let older = temporary(LAYOUT, 2, "old");
    let older_log = temporary(LOG, 2, "old");
    let leftover = temporary(LAYOUT, 3, "new");
    let folder = extras(&[
        (LAYOUT, "old"),
        (LOG, "old log"),
        (&older, "older"),
        (&older_log, "older log"),
        (&leftover, "leftover"),
    ]);
    remove_layout(&folder).unwrap();
    assert!(!folder.holds("older"));
    assert!(folder.holds("older log") && folder.holds("leftover"));

    // The save removed a file of the home program, and the note lists that
    // file.
    let folder = before_removal(true);
    let mut job = removal();
    job.steps[1].old.as_mut().unwrap().is_kept = true;
    save(&folder, Path::new(NOTE), &job).unwrap();
    assert!(folder.holds("older"));
    let kept = temporary(LAYOUT, SAVE, "old");
    assert_eq!(folder.contents(&kept).unwrap(), "old");

    // This step expects the file to be missing already, so the save removes
    // nothing. An old file of that name can be the only copy.
    let folder = extras(&[(&older, "older"), (LOG, "old log")]);
    let mut job = removal();
    job.steps[1].old = None;
    save(&folder, Path::new(NOTE), &job).unwrap();
    assert!(folder.holds("older"));
}

/// Runs the removal of the layout file once for each of its steps. Each run
/// stops at its own step. After each run, calls `check` on the folder.
fn stopped_removals(check: impl Fn(Folder, &str)) {
    for can_exchange in [true, false] {
        let folder = before_removal(can_exchange);
        remove_layout(&folder).unwrap();

        for step in 0..folder.steps_taken.get() {
            for fault in FAULTS {
                let mut folder = before_removal(can_exchange);
                folder.stop_at(step, fault);
                drop(remove_layout(&folder));
                folder.restart();
                check(folder, &format!("{can_exchange}, {fault:?} at {step}"));
            }
        }
    }
}

#[test]
fn a_removal_that_stops_at_any_step_is_finished_and_stays_removed() {
    stopped_removals(|folder, case| {
        let is_unfinished = folder.contents(NOTE).is_some();
        let missing = put_back(&folder).unwrap();
        // The note lists every file that the save can leave missing.
        assert!(!is_unfinished || missing.is_empty(), "{case}: {missing:?}");

        match recover(&folder, Path::new(NOTE)) {
            Ok(Recovered::Finished(left)) => {
                assert_eq!(left, [], "{case}");
                assert_stays_removed(&folder, case);
                assert_eq!(folder.contents(LOG).unwrap(), "new log", "{case}");
                assert!(!folder.holds("older"), "{case}");
            }
            Ok(Recovered::NoNote) => assert!(!is_unfinished, "{case}"),
            Err(failure) => {
                let reason = failure.reason;
                let is_incomplete = matches!(reason, FailureReason::NewFileIncomplete(_));
                assert!(is_incomplete, "{case}: {reason:?}");
                assert_eq!(folder.contents(LAYOUT).unwrap(), "old", "{case}");
            }
        }
    });
}

#[test]
fn a_recovery_that_cannot_delete_an_older_file_keeps_the_note() {
    let older = temporary(LAYOUT, 2, "old");
    stopped_removals(|mut folder, case| {
        let has_every_new_file = folder.contents(&temporary(LOG, SAVE, "new")).as_deref()
            == Some("new log")
            && folder.contents(NOTE).is_some();

        if !has_every_new_file || !folder.holds("older") {
            return;
        }

        folder.stuck.insert(older.as_str().into());

        let failure = recover(&folder, Path::new(NOTE)).unwrap_err();

        assert!(matches!(
            failure.reason,
            FailureReason::OlderFileNotDeleted(name, "refused") if name == Path::new(&older)
        ));
        assert!(folder.contents(NOTE).is_some(), "{case}");
        assert_eq!(folder.contents(LAYOUT).unwrap(), "old", "{case}");
        assert_eq!(folder.contents(LOG).unwrap(), "old log", "{case}");
    });
}

/// Stops a removal of the layout file while that file still has its temporary
/// name. Returns the folder as the stopped removal left it.
fn removal_with_its_removed_file() -> Folder {
    let mut folder = before_removal(true);
    folder
        .stuck
        .insert(temporary(LAYOUT, SAVE, "removed").into());
    folder.stuck.insert(NOTE.into());
    remove_layout(&folder).unwrap();
    folder.stuck.clear();
    assert!(folder.contents(NOTE).is_some());
    folder
}

#[test]
fn a_recovery_deletes_an_older_file_that_appears_after_the_removal() {
    let older = temporary(LAYOUT, 2, "old");
    let folder = removal_with_its_removed_file();
    folder.set(&older, Some("older"));

    assert_eq!(put_back(&folder).unwrap(), []);
    recover(&folder, Path::new(NOTE)).unwrap();

    assert_stays_removed(&folder, "");
}

#[test]
fn a_recovery_finishes_a_removal_whose_removed_file_is_gone() {
    let older = temporary(LAYOUT, 2, "old");
    let folder = removal_with_its_removed_file();
    folder.set(&older, Some("older"));
    folder.set(&temporary(LAYOUT, SAVE, "removed"), None);

    assert_eq!(put_back(&folder).unwrap(), []);
    recover(&folder, Path::new(NOTE)).unwrap();

    assert_stays_removed(&folder, "");
}

#[test]
fn a_recovery_keeps_an_older_file_if_the_removed_file_and_copy_are_gone() {
    let older = temporary(LAYOUT, 2, "old");
    let folder = removal_with_its_removed_file();
    folder.set(&older, Some("older"));
    folder.set(&temporary(LAYOUT, SAVE, "removed"), None);
    folder.set("extras/backups/layout.json", None);

    let failure = recover(&folder, Path::new(NOTE)).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::Check(check) if check.changed == [Path::new(LAYOUT)]
    ));
    assert!(folder.holds("older"));
    assert!(folder.contents(NOTE).is_some());
}

#[test]
fn a_put_back_and_then_a_recovery_finish_a_save_that_stopped_between_two_moves() {
    let mut folder = Folder::with_target(LAYOUT, &[(LAYOUT, "old")], false);
    let job = SaveJob {
        id: id(SAVE),
        used: Vec::new(),
        steps: vec![step(LAYOUT, "old", Some("new"))],
        changes: serde_json::Value::Null,
    };
    // Writing the note, the new file, and the copy takes five steps. Step 5
    // tries to swap the files and fails. Step 6 moves the old file aside.
    folder.stop_at(6, Fault::AfterTheStep);
    save(&folder, Path::new(NOTE), &job).unwrap_err();
    folder.restart();
    assert_eq!(folder.contents(LAYOUT), None);

    // The note lists the layout file, so the recovery puts it back.
    assert_eq!(put_back(&folder).unwrap(), []);

    let recovered = recover(&folder, Path::new(NOTE)).unwrap();

    assert!(matches!(recovered, Recovered::Finished(left) if left.is_empty()));
    assert_eq!(folder.contents(LAYOUT).unwrap(), "new");
    assert_eq!(folder.names(), ["extras/backups/layout.json", LAYOUT]);
}

#[test]
fn a_note_that_cannot_be_read_stops_a_put_back() {
    let old = temporary(LAYOUT, 2, "old");
    let mut folder = extras(&[(&old, "old")]);
    folder.silent = Some((NOTE.into(), 0..FOREVER));

    let failure = put_back(&folder).unwrap_err();

    assert!(matches!(
        failure.reasons.as_slice(),
        [FailureReason::Check(_)]
    ));
    assert_eq!(folder.steps_taken.get(), 0);
}

#[test]
fn a_note_that_was_never_completed_is_not_reported() {
    let unfinished = temporary(NOTE, SAVE, "new");
    let folder = extras(&[(&unfinished, "half")]);
    let folders = ["extras/saving"].map(PathBuf::from);

    let result = put_extras_back(&folder, &folders.into(), Path::new(NOTE));

    assert_eq!(result.unwrap(), []);
}
