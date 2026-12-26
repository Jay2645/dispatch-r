//! Each test calls `write_file` to write one file of the extras. The expected
//! results come from section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::path::{Path, PathBuf};

use dispatchrr_layout_save::{
    FailureReason, FileFingerprint, LeftBehind, Outcome, SaveFailure, put_extras_back, write_file,
};

use crate::folder::{FAULTS, Fault, Folder, Write};
use crate::missing_files::{LAYOUT, id, temporary};
use crate::save::NOTE;

const BACKUP: &str = "extras/backups/layout.json";
const LATER_BACKUP: &str = "extras/backups/layout-later.json";
/// This number is larger than the number of waits in any write.
const FOREVER: usize = 100_000;

type WriteResult = Result<LeftBehind<&'static str>, SaveFailure<&'static str>>;

/// One way to write the layout file. If `old` is `None`, the write creates the
/// file.
#[derive(Debug, Clone, Copy)]
struct Case {
    old: Option<&'static str>,
    can_exchange: bool,
}

const REPLACE: Case = Case {
    old: Some("old"),
    can_exchange: true,
};

impl Case {
    fn folder(self) -> Folder {
        let files: Vec<_> = self.old.map(|old| (LAYOUT, old)).into_iter().collect();
        Folder::with_target(LAYOUT, &files, self.can_exchange)
    }

    fn write(self, folder: &Folder) -> WriteResult {
        write(folder, 2, self.old, "new", BACKUP)
    }

    /// Returns the files that a finished write leaves, sorted by path.
    fn files(self) -> Vec<&'static str> {
        let backup = self.old.map(|_| BACKUP);
        backup.into_iter().chain([LAYOUT]).collect()
    }
}

fn every_case() -> impl Iterator<Item = Case> {
    let ways = [Some("old"), None].into_iter();
    ways.flat_map(|old| [true, false].map(|can_exchange| Case { old, can_exchange }))
}

/// Writes `new` to the layout file. The ID of the write is built from `digit`.
fn write(folder: &Folder, digit: u8, old: Option<&str>, new: &str, backup: &str) -> WriteResult {
    let old = old.map(|old| FileFingerprint::of(old.as_bytes()));
    let result = write_file(
        folder,
        Path::new(LAYOUT),
        id(digit),
        old,
        new.as_bytes(),
        Path::new(backup),
    );

    if result.is_ok() {
        folder.assert_every_move_is_flushed("a finished write");
    }

    result
}

/// Calls `check` for each step of each case.
fn at_every_step(check: impl Fn(Case, usize)) {
    for case in every_case() {
        let folder = case.folder();
        case.write(&folder).unwrap();
        let steps = folder.steps_taken.get();
        assert!(steps > 0);

        for step in 0..steps {
            check(case, step);
        }
    }
}

#[test]
fn a_write_leaves_the_new_file_and_a_backup_of_the_old_file() {
    for case in every_case() {
        let folder = case.folder();

        assert_eq!(case.write(&folder).unwrap(), []);

        assert_eq!(folder.contents(LAYOUT).as_deref(), Some("new"));
        assert_eq!(folder.names(), case.files(), "{case:?}");
        let backup = folder.contents(BACKUP);
        assert_eq!(backup.as_deref(), case.old, "{case:?}");
    }
}

#[test]
fn a_write_uses_temporary_names_and_copies_the_old_file_before_it_moves_the_file() {
    let case = Case {
        can_exchange: false,
        ..REPLACE
    };
    let folder = case.folder();
    case.write(&folder).unwrap();

    let log = folder.log.borrow();
    let steps: Vec<_> = log
        .iter()
        .filter(|line| !line.starts_with("read"))
        .collect();
    let new_file = temporary(LAYOUT, 2, "new");
    let old_file = temporary(LAYOUT, 2, "old");
    let new_backup = temporary(BACKUP, 2, "new");
    let expected = [
        format!("write {new_file}"),
        format!("write {new_backup}"),
        format!("move {new_backup} to {BACKUP}"),
        format!("exchange {LAYOUT} and {new_file}"),
        format!("move {LAYOUT} to {old_file}"),
        format!("move {new_file} to {LAYOUT}"),
    ];
    assert_eq!(steps[..6], expected.each_ref());
}

#[test]
fn a_write_that_stops_at_any_step_leaves_a_whole_file_to_put_back() {
    at_every_step(|case, step| {
        for fault in FAULTS {
            let text = format!("{case:?}, {fault:?} at {step}");
            let mut folder = case.folder();
            folder.stop_at(step, fault);
            drop(case.write(&folder));
            assert_old_contents_are_kept(&folder, case, &text);
            folder.restart();

            let folders = [PathBuf::from("extras")].into();
            put_extras_back(&folder, &folders, Path::new(NOTE)).unwrap();

            let contents = folder.contents(LAYOUT);
            let is_whole = contents.as_deref() == case.old || contents.as_deref() == Some("new");
            assert!(is_whole, "{contents:?}: {text}");

            let old = contents.as_deref();
            let again = write(&folder, 3, old, "newer", LATER_BACKUP);
            assert!(again.is_ok(), "{text}: {again:?}");
            assert_eq!(folder.contents(LAYOUT).as_deref(), Some("newer"), "{text}");
            assert_eq!(folder.contents(LATER_BACKUP), contents, "{text}");
        }
    });
}

/// The old contents must still be in some file.
fn assert_old_contents_are_kept(folder: &Folder, case: Case, text: &str) {
    if let Some(old) = case.old {
        assert!(folder.holds(old), "the old contents are gone: {text}");
    }
}

#[test]
fn one_failed_step_does_not_stop_a_write() {
    at_every_step(|case, step| {
        for fault in FAULTS {
            let mut folder = case.folder();
            folder.fails = Some((step..step + 1, fault));

            let left = case.write(&folder).unwrap();

            let text = format!("{case:?}, {fault:?} at {step}");
            assert_eq!(left, [], "{text}");
            assert_eq!(folder.names(), case.files(), "{text}");
            assert_eq!(folder.contents(LAYOUT).unwrap(), "new", "{text}");
            assert_old_contents_are_kept(&folder, case, &text);
        }
    });
}

#[test]
fn nothing_is_lost_or_hidden_if_steps_of_a_write_keep_failing() {
    at_every_step(|case, step| {
        for length in [6, 7, 12, 13, 20, usize::MAX / 2] {
            let mut folder = case.folder();
            folder.fails = Some((step..step + length, Fault::BeforeTheStep));

            let result = case.write(&folder);

            let text = format!("{case:?}, {length} from {step}");
            assert_end_is_honest(&folder, case, result, &text);
        }
    });
}

fn assert_end_is_honest(folder: &Folder, case: Case, result: WriteResult, text: &str) {
    assert_old_contents_are_kept(folder, case, text);
    let old = case.old;
    let backup = folder.contents(BACKUP);
    let has_moved = !matches!(
        result,
        Err(SaveFailure {
            stopped_after: None,
            ..
        })
    );

    if has_moved || backup.is_some() {
        assert_eq!(backup.as_deref(), old, "{text}");
    }

    let left = match result {
        Ok(left) => {
            assert_eq!(folder.contents(LAYOUT).as_deref(), Some("new"), "{text}");
            left
        }
        Err(failure) if failure.stopped_after.is_none() => {
            assert_eq!(folder.contents(LAYOUT).as_deref(), old, "{text}");
            failure.left_behind
        }
        Err(_) => {
            assert!(folder.holds("new"), "{text}");
            return;
        }
    };

    let names = folder.names().into_iter();

    for name in names.filter(|name| ![LAYOUT, BACKUP].contains(&name.as_str())) {
        let is_listed = left.iter().any(|(path, _)| path == Path::new(&name));
        assert!(is_listed, "{name}: {text}");
    }
}

#[test]
fn the_old_contents_are_never_lost_on_a_share_that_reports_files_as_missing() {
    let late_names = [
        LAYOUT.to_owned(),
        temporary(LAYOUT, 2, "new"),
        temporary(LAYOUT, 2, "old"),
        BACKUP.to_owned(),
        temporary(BACKUP, 2, "new"),
    ];

    at_every_step(|case, step| {
        for name in &late_names {
            for fault in FAULTS {
                write_on_a_late_share(case, name, step, fault);
            }
        }
    });
}

/// Runs a write while the share reports `name` as missing and steps fail.
fn write_on_a_late_share(case: Case, name: &str, step: usize, fault: Fault) {
    for (length, late) in [(1, 8), (1, FOREVER), (13, 8), (FOREVER, FOREVER)] {
        let mut folder = case.folder();
        folder.late_old_names = Some(late);
        folder.fails = Some((step..step + length, fault));
        folder.missing_until.borrow_mut().insert(name.into(), late);

        drop(case.write(&folder));

        let text = format!("{case:?}, {fault:?} at {step}, {name} until {late}");
        assert_old_contents_are_kept(&folder, case, &text);
    }
}

#[test]
fn a_copy_that_cannot_be_written_stops_the_write_before_it_moves_the_file() {
    let mut folder = REPLACE.folder();
    // Step 0 writes the new file. Each of the six tries to write the copy then
    // takes two steps. The first try leaves half a copy, because removing that
    // copy fails.
    folder.also_fails = Some((1, Fault::HalfwayThroughAMove));
    folder.fails = Some((2..13, Fault::BeforeTheStep));

    let failure = REPLACE.write(&folder).unwrap_err();

    let copy = temporary(BACKUP, 2, "new");
    assert!(matches!(
        failure.reason,
        FailureReason::NotWritten(name, _) if name == Path::new(&copy)
    ));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(failure.left_behind, []);
    assert_eq!(folder.names(), [LAYOUT]);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
}

#[test]
fn a_copy_that_never_shows_up_stops_the_write_before_it_moves_the_file() {
    let folder = REPLACE.folder();
    let hidden = [BACKUP.into(), temporary(BACKUP, 2, "new").into()];
    let hidden = hidden.map(|name| (name, FOREVER));
    folder.missing_until.borrow_mut().extend(hidden);

    let failure = REPLACE.write(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::NotInPlace(name, _) if name == Path::new(BACKUP)
    ));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(folder.names(), [LAYOUT]);
    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
}

#[test]
fn a_backup_path_that_is_in_use_stops_the_write() {
    let folder = REPLACE.folder();
    folder.set(BACKUP, Some("older"));

    let failure = REPLACE.write(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::NotInPlace(name, Outcome::ChangedByAnotherProgram)
            if name == Path::new(BACKUP)
    ));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(folder.names(), [BACKUP, LAYOUT]);
    assert_eq!(folder.contents(BACKUP).unwrap(), "older");
    assert_eq!(folder.contents(LAYOUT).unwrap(), "old");
}

#[test]
fn a_file_with_unexpected_contents_is_left_alone() {
    for (now, expected) in [
        (Some("theirs"), Some("old")),
        (Some("theirs"), None),
        (None, Some("old")),
    ] {
        let folder = Case {
            old: now,
            ..REPLACE
        }
        .folder();

        let failure = write(&folder, 2, expected, "new", BACKUP).unwrap_err();

        assert!(matches!(
            failure.reason,
            FailureReason::Check(check) if check.changed == [Path::new(LAYOUT)]
        ));
        assert_eq!(failure.stopped_after, None);
        assert_eq!(failure.left_behind, []);
        assert_eq!(folder.steps_taken.get(), 0);
        assert_eq!(folder.contents(LAYOUT).as_deref(), now);
    }
}

#[test]
fn a_new_file_that_cannot_be_written_is_removed() {
    let mut folder = REPLACE.folder();
    // `write_file` tries six times to write the new file. Each try leaves a
    // half-written file, because removing that file fails.
    folder.also_fails = Some((0, Fault::HalfwayThroughAMove));
    folder.fails = Some((1..11, Fault::BeforeTheStep));

    let failure = REPLACE.write(&folder).unwrap_err();

    assert!(matches!(failure.reason, FailureReason::NotWritten(..)));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(failure.left_behind, []);
    assert_eq!(folder.names(), [LAYOUT]);
}

#[test]
fn a_new_file_stays_after_a_try_to_move_a_file() {
    let mut folder = REPLACE.folder();
    // The first three steps write the new file and copy the old file.
    folder.fails = Some((3..15, Fault::BeforeTheStep));

    let failure = REPLACE.write(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::NotInPlace(name, Outcome::GaveUp("refused")) if name == Path::new(LAYOUT)
    ));
    assert_eq!(failure.stopped_after, Some(0));
    let new_file = temporary(LAYOUT, 2, "new");
    assert_eq!(folder.contents(&new_file).as_deref(), Some("new"));
}

#[test]
fn a_file_that_another_program_writes_during_a_write_is_kept() {
    at_every_step(|case, step| {
        let mut folder = case.folder();
        folder.write = Some((step, Write::AtTheName));

        drop(case.write(&folder));

        assert!(folder.holds("theirs"), "{case:?}, {step}");
    });
}

#[test]
fn an_older_old_file_stays_after_a_write() {
    let folder = REPLACE.folder();
    let older = temporary(LAYOUT, 3, "old");
    folder.set(&older, Some("older"));

    REPLACE.write(&folder).unwrap();

    assert_eq!(folder.contents(&older).as_deref(), Some("older"));
}

#[test]
fn a_file_that_is_reported_missing_for_a_moment_does_not_stop_a_write() {
    for name in [
        LAYOUT.to_owned(),
        temporary(LAYOUT, 2, "new"),
        temporary(LAYOUT, 2, "old"),
        BACKUP.to_owned(),
        temporary(BACKUP, 2, "new"),
    ] {
        for case in every_case().filter(|case| case.old.is_some()) {
            let folder = case.folder();
            let late = (name.as_str().into(), 3);
            folder.missing_until.borrow_mut().extend([late]);

            case.write(&folder).unwrap();

            assert_eq!(folder.contents(LAYOUT).unwrap(), "new", "{name}");
            assert_eq!(folder.names(), case.files(), "{name}, {case:?}");
        }
    }
}
