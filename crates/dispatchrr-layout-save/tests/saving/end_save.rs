//! Each test saves four files of the extras, stops the save partway, and then
//! ends that save. The expected results come from section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use dispatchrr_layout_save::{
    EndedSaves, FailureReason, FileFingerprint, OldFile, Outcome, Recovered, RecoveryFailure,
    SaveJob, SaveStep, end_save, put_extras_back, recover, save,
};

use crate::folder::{FAULTS, Fault, Folder, Write};
use crate::missing_files::{id, temporary};
use crate::save::{Files, LOG, NOTE, folder_before};

pub type EndResult = Result<EndedSaves<&'static str>, RecoveryFailure<&'static str>>;

pub const CARS: &str = "extras/cars.json";
const WAITING: &str = "extras/waiting.json";
const TRASH: &str = "extras/trash.json";
/// The old and new contents of each file, in the order of the save.
pub const FILES: Files = [
    (CARS, Some("old cars"), Some("new cars")),
    (WAITING, None, Some("new waiting")),
    (TRASH, Some("old trash"), None),
    (LOG, Some("old log"), Some("new log")),
];
/// The ID of the stopped save is made from this digit.
pub const SAVE: u8 = 7;
/// This number is larger than the step count of any call in these tests.
pub const EVERY_STEP: usize = 100;
/// This number is larger than the number of waits in any test.
const FOREVER: usize = 100_000;

pub fn copy_of(name: &str) -> String {
    name.replace("extras/", "extras/backups/")
}

fn job_of(files: &Files) -> SaveJob {
    let steps = files.iter().map(|(name, old, new)| SaveStep {
        path: name.into(),
        old: old.map(|old| OldFile {
            fingerprint: FileFingerprint::of(old.as_bytes()),
            copy: copy_of(name).into(),
            is_kept: false,
        }),
        new: new.map(|new| new.as_bytes().to_vec()),
    });

    SaveJob {
        id: id(SAVE),
        used: Vec::new(),
        steps: steps.collect(),
        changes: changes(),
    }
}

fn changes() -> serde_json::Value {
    serde_json::json!(["move a car"])
}

fn extras(target: &str, can_exchange: bool) -> Folder {
    folder_before(&FILES, target, can_exchange)
}

pub fn folders() -> BTreeSet<PathBuf> {
    ["extras", "extras/backups"].map(PathBuf::from).into()
}

pub fn end(folder: &Folder) -> EndResult {
    end_save(folder, &folders(), Path::new(NOTE))
}

pub fn renamed_note(digit: u8) -> String {
    temporary(NOTE, digit, "ended")
}

/// Each digit makes the ID of one ended save. Returns what `end_save` should
/// report.
fn ended<const N: usize>(digits: [u8; N]) -> BTreeMap<PathBuf, serde_json::Value> {
    digits
        .map(|digit| (renamed_note(digit).into(), changes()))
        .into()
}

/// The place where a save stops. `fault` is the problem with the last step.
#[derive(Debug, Clone, Copy)]
pub struct Stop {
    /// The file that another program writes to or removes.
    pub target: &'static str,
    pub can_exchange: bool,
    pub step: usize,
    pub fault: Fault,
}

impl Stop {
    /// Returns the folder as the stopped save left it.
    pub fn folder(self) -> Folder {
        let mut folder = extras(self.target, self.can_exchange);
        folder.stop_at(self.step, self.fault);
        // If a save stops after its last step, the save has already succeeded.
        drop(save(&folder, Path::new(NOTE), &job_of(&FILES)));
        folder.restart();
        folder
    }
}

/// Lists stopped saves that leave a note, each with its folder. Of the saves
/// that leave the same files, only one is in the list.
pub fn stopped_saves(target: &'static str) -> Vec<(Stop, Folder)> {
    let mut stopped = Vec::new();

    for can_exchange in [true, false] {
        let whole = extras(target, can_exchange);
        save(&whole, Path::new(NOTE), &job_of(&FILES)).unwrap();

        for step in 0..whole.steps_taken.get() {
            for fault in FAULTS {
                let stop = Stop {
                    target,
                    can_exchange,
                    step,
                    fault,
                };
                stopped.push((stop, stop.folder()));
            }
        }
    }

    let mut earlier = BTreeSet::new();
    stopped.retain(|(stop, folder)| {
        let is_new = earlier.insert((stop.can_exchange, folder.all_contents()));
        is_new && folder.contents(NOTE).is_some()
    });
    stopped
}

/// Returns the first stopped save whose folder passes the check.
pub fn stopped_save(check: impl Fn(&Folder) -> bool) -> Folder {
    let mut saves = stopped_saves(CARS).into_iter();
    saves.find(|(_, folder)| check(folder)).unwrap().1
}

/// A save that stopped after it moved every file except the change log.
pub fn stopped_before_the_log() -> Folder {
    stopped_save(|folder| {
        folder.contents(&copy_of(LOG)).is_some() && folder.contents(LOG).unwrap() == "old log"
    })
}

pub fn is_logged(folder: &Folder) -> bool {
    folder.contents(LOG).as_deref() == Some("new log")
}

fn is(folder: &Folder, name: &str, contents: Option<&str>) -> bool {
    folder.contents(name).as_deref() == contents
}

/// Checks every file apart from `except`. If the save wrote its entry in the
/// change log, each file has to have its new contents. Otherwise each file has
/// to have its old contents.
fn assert_files(folder: &Folder, is_logged: bool, except: &[&str], case: &str) {
    for (name, old, new) in FILES {
        if except.contains(&name) {
            continue;
        }

        let expected = if is_logged { new } else { old };
        assert_eq!(folder.contents(name).as_deref(), expected, "{name}: {case}");
    }
}

fn all_texts(folder: &Folder) -> BTreeSet<String> {
    folder.all_contents().into_values().collect()
}

/// Checks a call that ended the save. Use it only in a test where only
/// Dispatch-R writes the files.
fn assert_ended(folder: &Folder, before: &Folder, result: &EndResult, case: &str) {
    let result = result
        .as_ref()
        .unwrap_or_else(|failure| panic!("{case}: {failure:?}"));

    assert_eq!(result.ended, ended([SAVE]), "{case}");
    assert_eq!(result.changed, <[PathBuf; 0]>::default(), "{case}");
    assert_eq!(folder.contents(NOTE), None, "{case}");
    assert_eq!(
        folder.contents(&renamed_note(SAVE)),
        before.contents(NOTE),
        "{case}"
    );
    assert_files(folder, is_logged(before), &[], case);
    // A half-written copy may be removed, because the whole file is still
    // there.
    let after = all_texts(folder);
    let lost: Vec<_> = all_texts(before)
        .into_iter()
        .filter(|text| !after.iter().any(|it| it.starts_with(text.as_str())))
        .collect();
    assert_eq!(lost, <[String; 0]>::default(), "{case}");
}

/// A later change will use the marks in the temporary names to delete files.
fn assert_names_tell_old_from_new(folder: &Folder, case: &str) {
    for (name, old, new) in FILES {
        for mark in ["old", "removed"] {
            let contents = folder.contents(&temporary(name, SAVE, mark));
            // A file that the save was creating gets the mark for removed.
            let is_created = mark == "removed" && old.is_none();
            let is_right = contents.is_none() || contents.as_deref() == old || is_created;
            assert!(is_right, "{name}, {mark}: {contents:?}: {case}");
        }

        let unfinished = temporary(&temporary(name, SAVE, "old"), SAVE, "new");
        assert_eq!(folder.contents(&unfinished), None, "{case}");
        let unfinished = temporary(&temporary(name, SAVE, "removed"), SAVE, "new");
        assert_eq!(folder.contents(&unfinished), None, "{case}");

        let is_new_file = folder.contents(&temporary(name, SAVE, "new"));
        assert!(is_new_file.is_none() || new.is_some(), "{name}: {case}");
    }
}

/// Starts Dispatch-R again and then saves another file.
pub fn assert_next_save_works(folder: &Folder, case: &str) {
    let before = folder.all_contents();
    let missing = put_extras_back(folder, &folders(), Path::new(NOTE)).unwrap();
    assert!(missing.iter().all(|file| file.put_back.is_none()), "{case}");
    assert_eq!(folder.all_contents(), before, "{case}");

    let step = SaveStep {
        path: "extras/next.json".into(),
        old: None,
        new: Some(b"next".to_vec()),
    };
    let job = SaveJob {
        id: id(2),
        used: Vec::new(),
        steps: vec![step],
        changes: serde_json::Value::Null,
    };
    save(folder, Path::new(NOTE), &job).unwrap();
    assert!(is(folder, "extras/next.json", Some("next")), "{case}");
}

#[test]
fn a_save_that_stopped_at_any_step_is_ended() {
    let saves = stopped_saves(CARS);
    assert!(saves.iter().any(|(_, folder)| is_logged(folder)));

    for (stop, folder) in saves {
        let case = format!("{stop:?}");

        let result = end(&folder);

        assert_ended(&folder, &stop.folder(), &result, &case);

        if !is_logged(&folder) {
            assert_names_tell_old_from_new(&folder, &case);
        }

        assert_eq!(result.unwrap().left_behind, [], "{case}");
        assert_next_save_works(&folder, &case);
    }
}

#[test]
fn a_save_is_ended_after_a_recovery_that_could_not_finish_it() {
    for (stop, mut folder) in stopped_saves(CARS) {
        let case = format!("{stop:?}");
        // The recovery cannot put the new change log in place.
        folder.fails = Some((4..usize::MAX, Fault::BeforeTheStep));
        drop(recover(&folder, Path::new(NOTE)));
        folder.restart();

        let result = end(&folder);

        let was_logged = is_logged(&folder);
        assert_eq!(result.unwrap().ended, ended([SAVE]), "{case}");
        assert_files(&folder, was_logged, &[], &case);
    }
}

#[test]
fn a_file_of_a_save_in_the_change_log_keeps_every_temporary_file() {
    let folder = stopped_save(is_logged);
    let mut before = folder.all_contents();

    end(&folder).unwrap();

    let note = before.remove(Path::new(NOTE)).unwrap();
    before.insert(renamed_note(SAVE).into(), note);
    assert_eq!(folder.all_contents(), before);
}

#[test]
fn ending_a_save_can_stop_at_any_step_and_run_again() {
    for (stop, before) in stopped_saves(CARS) {
        end_twice(stop, &before);
    }
}

fn end_twice(stop: Stop, before: &Folder) {
    for step in 0..EVERY_STEP {
        for fault in FAULTS {
            let case = format!("{stop:?}, ending: {fault:?} at {step}");
            let mut folder = stop.folder();
            folder.stop_at(step, fault);
            let first = end(&folder);
            let is_over = folder.steps_taken.get() <= step;
            assert_result_is_honest(&folder, &first, &case);
            folder.restart();

            let second = end(&folder);

            assert_ended(&folder, before, &second, &case);

            if !is_logged(before) {
                assert_names_tell_old_from_new(&folder, &case);
            }

            if is_over {
                return;
            }
        }
    }

    panic!("`end_save` never succeeded: {stop:?}");
}

/// At every start, Dispatch-R puts lost files back and tries a recovery before
/// it ends a save.
#[test]
fn a_start_after_an_interrupted_call_leaves_the_files_all_old_or_all_new() {
    for (stop, before) in stopped_saves(CARS) {
        for step in 0..EVERY_STEP {
            let mut folder = stop.folder();
            folder.stop_at(step, Fault::AfterTheStep);
            drop(end(&folder));

            if folder.steps_taken.get() <= step {
                assert!(step > 0, "the call did nothing: {stop:?}");
                break;
            }

            folder.restart();
            let case = format!("{stop:?}, ending stopped at {step}");
            put_extras_back(&folder, &folders(), Path::new(NOTE)).unwrap();
            let recovery = recover(&folder, Path::new(NOTE));

            let ending = end(&folder).unwrap();

            let is_finished = matches!(recovery, Ok(Recovered::Finished(_)));
            assert_eq!(ending.ended.is_empty(), is_finished, "{case}: {recovery:?}");
            let is_new = is_finished || is_logged(&before);
            assert_files(&folder, is_new, &[], &case);
        }
    }
}

/// Checks the result of any call. Use it only in a test where only Dispatch-R
/// writes the files.
fn assert_result_is_honest(folder: &Folder, result: &EndResult, case: &str) {
    for (_, old, _) in FILES {
        assert!(old.is_none_or(|old| folder.holds(old)), "{old:?}: {case}");
    }

    let Err(failure) = result else {
        assert_eq!(folder.contents(NOTE), None, "{case}");
        return;
    };

    for (name, _, new) in FILES {
        let is_listed = failure.saved.contains(&PathBuf::from(name));
        assert_eq!(is_listed, is(folder, name, new), "{name}: {case}");
    }
}

#[test]
fn one_failed_step_does_not_stop_the_call() {
    for (stop, before) in stopped_saves(CARS) {
        for step in 0..EVERY_STEP {
            let mut folder = stop.folder();

            for fault in FAULTS {
                folder = stop.folder();
                folder.fails = Some((step..step + 1, fault));

                let result = end(&folder);

                let case = format!("{stop:?}, {fault:?} at {step}");
                assert_ended(&folder, &before, &result, &case);
            }

            if folder.steps_taken.get() <= step {
                break;
            }
        }
    }
}

#[test]
fn nothing_is_lost_if_steps_keep_failing() {
    for length in [6, 12, 13, 20] {
        for start in [0, 1, 4, 7] {
            for (stop, before) in stopped_saves(CARS) {
                let mut folder = stop.folder();
                folder.fails = Some((start..start + length, Fault::BeforeTheStep));

                let result = end(&folder);

                let case = format!("{stop:?}, {length} steps fail from {start}");
                assert_result_is_honest(&folder, &result, &case);
                folder.restart();
                assert_ended(&folder, &before, &end(&folder), &case);
            }
        }
    }
}

#[test]
fn a_file_that_is_reported_missing_for_a_moment_does_not_change_the_result() {
    for (stop, before) in stopped_saves(CARS) {
        for name in before.names() {
            let case = format!("{name}, {stop:?}");
            let folder = stop.folder();
            let late = (name.as_str().into(), 3);
            folder.missing_until.borrow_mut().extend([late]);
            assert_ended(&folder, &before, &end(&folder), &case);

            for step in 0..4 {
                let folder = stop.folder();
                let late = (name.as_str().into(), step, 3);
                folder.goes_missing.replace(Some(late));
                let case = format!("{case}, from step {step}");
                assert_ended(&folder, &before, &end(&folder), &case);
            }
        }
    }
}

#[test]
fn an_old_file_is_never_lost_on_a_share_that_stays_wrong() {
    for (stop, before) in stopped_saves(CARS) {
        // If the share hides the note, the call does not find the save.
        for name in before.names().iter().filter(|name| *name != NOTE) {
            let mut folder = stop.folder();
            folder.late_old_names = Some(FOREVER);
            let hidden = (name.as_str().into(), FOREVER);
            folder.missing_until.borrow_mut().extend([hidden]);

            let result = end(&folder);

            let has_note = folder.contents(NOTE).is_some();
            assert_eq!(has_note, result.is_err(), "{name}, {stop:?}: {result:?}");

            for (_, old, _) in FILES {
                let is_safe = old.is_none_or(|old| folder.holds(old));
                assert!(is_safe, "{old:?}, {name}, {stop:?}: {result:?}");
            }
        }
    }
}

/// Each entry has a file and the write that another program makes to it.
const WRITES: [(&str, Write); 9] = [
    (CARS, Write::IntoTheOpenFile("theirs")),
    (CARS, Write::AtTheName),
    (CARS, Write::RemoveTheName),
    (WAITING, Write::AtTheName),
    (WAITING, Write::RemoveTheName),
    (TRASH, Write::IntoTheOpenFile("theirs")),
    (TRASH, Write::AtTheName),
    (TRASH, Write::RemoveTheName),
    (LOG, Write::AtTheName),
];

#[test]
fn another_programs_work_from_before_the_call_stays_and_is_listed() {
    for (target, write) in WRITES {
        for (stop, mut folder) in stopped_saves(target) {
            let was_logged = is_logged(&folder) && target != LOG;
            folder.write = Some((0, write));
            folder.let_the_other_program_write(0);
            folder.write = None;
            // When `end_save` is called, the share already shows the change.
            folder.missing_until.borrow_mut().remove(Path::new(target));
            let has_their_work = folder.holds("theirs");
            let case = format!("{write:?} to {target}, {stop:?}");

            let result = end(&folder).unwrap_or_else(|failure| panic!("{case}: {failure:?}"));

            assert_eq!(result.ended, ended([SAVE]), "{case}");
            assert_files(&folder, was_logged, &[target], &case);
            assert_eq!(folder.holds("theirs"), has_their_work, "{case}");

            if has_their_work && !was_logged {
                // A half-written new file is listed too, because it could be
                // the other program's work.
                assert!(result.changed.contains(&PathBuf::from(target)), "{case}");
                let is_of_target = |file: &PathBuf| file.to_str().unwrap().starts_with(target);
                assert!(result.changed.iter().all(is_of_target), "{case}");
                assert!(is(&folder, target, Some("theirs")), "{case}");
            }
        }
    }
}

#[test]
fn another_programs_work_during_the_call_is_never_lost() {
    for (target, write) in WRITES {
        for (stop, before) in stopped_saves(target) {
            write_at_every_step(stop, write, is_logged(&before));
        }
    }
}

fn write_at_every_step(stop: Stop, write: Write, was_logged: bool) {
    for step in 0..EVERY_STEP {
        let mut folder = stop.folder();
        folder.write = Some((step, write));
        let first = end(&folder);

        if folder.steps_taken.get() <= step {
            assert!(step > 0, "the call did nothing: {stop:?}");
            return;
        }

        let case = format!("{write:?} at {step}, {stop:?}: {first:?}");
        let has_their_work = folder.holds("theirs");
        let removes = matches!(write, Write::RemoveTheName);
        // The other program may have open a file that the save has already
        // deleted.
        let is_gone = !folder.still_has_the_first_file();
        assert!(has_their_work || removes || is_gone, "{case}");
        folder.restart();

        let second = end(&folder).unwrap_or_else(|failure| panic!("{case}: {failure:?}"));

        assert_eq!(second.ended, ended([SAVE]), "{case}");
        assert_eq!(folder.holds("theirs"), has_their_work, "{case}");
        assert_files(&folder, was_logged, &[stop.target], &case);
        let is_theirs = is(&folder, stop.target, Some("theirs"));
        let is_listed = second.changed.contains(&PathBuf::from(stop.target));
        assert!(first.is_ok() || !is_theirs || is_listed, "{case}");
    }

    panic!("`end_save` never succeeded: {write:?}, {stop:?}");
}

#[test]
fn an_unexpected_file_under_a_temporary_name_stays_and_is_listed() {
    let cars_new = temporary(CARS, SAVE, "new");
    let cars_old = temporary(CARS, SAVE, "old");
    let waiting_new = temporary(WAITING, SAVE, "new");
    let trash_removed = temporary(TRASH, SAVE, "removed");
    let cases = [
        (CARS, "new cars", &cars_new),
        (CARS, "old cars", &cars_old),
        (WAITING, "new waiting", &waiting_new),
        (TRASH, "old trash", &trash_removed),
    ];

    for (name, contents, unexpected) in cases {
        let folder = stopped_before_the_log();
        folder.set(name, Some(contents));
        folder.set(&cars_old, Some("old cars"));
        folder.set(unexpected, Some("theirs"));

        let result = end(&folder).unwrap();

        assert_eq!(result.changed, [Path::new(unexpected)]);
        assert!(is(&folder, unexpected, Some("theirs")), "{unexpected}");
        assert!(is(&folder, name, Some(contents)), "{unexpected}");
        assert_files(&folder, false, &[name], unexpected);
    }
}

#[test]
fn an_old_name_that_holds_the_new_contents_does_not_stop_the_call() {
    let folder = stopped_before_the_log();
    let before = stopped_before_the_log();
    folder.set(&temporary(CARS, SAVE, "old"), Some("new cars"));

    assert_ended(&folder, &before, &end(&folder), "");
}

#[test]
fn a_file_outside_the_named_folders_stops_the_call_before_any_change() {
    for outside in ["cars.xml", "extras/../cars.xml", "extras/other/cars.json"] {
        let mut files = FILES;
        files[1].0 = outside;
        let mut folder = extras(CARS, true);
        // The save has moved the first two files.
        folder.stop_at(13, Fault::BeforeTheStep);
        save(&folder, Path::new(NOTE), &job_of(&files)).unwrap_err();
        folder.restart();
        assert!(is(&folder, outside, Some("new waiting")));
        let before = folder.all_contents();

        let failure = end(&folder).unwrap_err();

        assert!(matches!(
            failure.reason,
            FailureReason::OutsideExtras(name) if name == Path::new(outside)
        ));
        assert_eq!(failure.saved, [CARS, outside].map(PathBuf::from));
        assert_eq!(folder.steps_taken.get(), 0);
        assert_eq!(folder.all_contents(), before);
    }
}

#[test]
fn nothing_changes_without_a_note() {
    let folder = extras(CARS, true);
    let leftover = temporary(CARS, 2, "old");
    folder.set(&leftover, Some("older cars"));
    folder.set(&temporary(NOTE, 3, "new"), Some("half a no"));
    let other = temporary("extras/saving/other.json", 3, "ended");
    folder.set(&other, Some("a person's file"));
    let result = end(&folder).unwrap();
    assert_eq!(result.ended, ended([]));
    assert_eq!(result.unread, <[PathBuf; 0]>::default());
    assert_eq!(result.changed, <[PathBuf; 0]>::default());
    assert_eq!(folder.steps_taken.get(), 0);
    assert_files(&folder, false, &[], "");
    assert!(is(&folder, &leftover, Some("older cars")));
}

#[test]
fn every_renamed_note_is_handed_over_again() {
    let mut folder = stopped_before_the_log();
    end(&folder).unwrap();
    folder.restart();
    // A second save stops before it changes a file.
    let mut second = job_of(&FILES);
    second.id = id(3);
    folder.fails = Some((3..usize::MAX, Fault::BeforeTheStep));
    save(&folder, Path::new(NOTE), &second).unwrap_err();
    folder.restart();

    let expected = ended([3, SAVE]);
    assert_eq!(end(&folder).unwrap().ended, expected);
    let names = folder.names();
    assert_eq!(end(&folder).unwrap().ended, expected);
    assert_eq!(folder.names(), names);
}

#[test]
fn a_renamed_note_that_cannot_be_read_does_not_hide_the_other_notes() {
    let folder = stopped_before_the_log();
    end(&folder).unwrap();
    folder.set(&renamed_note(3), Some("half a no"));

    let result = end(&folder).unwrap();

    assert_eq!(result.ended, ended([SAVE]));
    assert_eq!(result.unread, [PathBuf::from(renamed_note(3))]);
}

#[test]
fn a_renamed_note_that_is_listed_but_cannot_be_found_is_reported() {
    let mut folder = stopped_before_the_log();
    end(&folder).unwrap();
    let note = PathBuf::from(renamed_note(SAVE));
    // The share lists the renamed note, but every read finds nothing.
    folder.restart();
    folder
        .goes_missing
        .replace(Some((note.clone(), 0, FOREVER)));

    let result = end(&folder).unwrap();

    assert_eq!(result.ended, ended([]));
    assert_eq!(result.unread, [note]);
}

#[test]
fn a_lost_copy_keeps_the_note_and_is_reported() {
    let folder = stopped_before_the_log();
    folder.set(&copy_of(CARS), None);
    let before = folder.all_contents();

    let failure = end(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::Check(check) if check.changed == [Path::new(&copy_of(CARS))]
    ));
    assert_eq!(failure.saved, [CARS, WAITING, TRASH].map(PathBuf::from));
    assert_eq!(folder.all_contents(), before);
}

#[test]
fn a_lost_copy_of_a_file_that_the_save_removed_keeps_the_note() {
    // The save removes `TRASH` first, and then replaces `CARS`.
    let files = [FILES[2], FILES[0], FILES[1], FILES[3]];
    let folder = (0..EVERY_STEP)
        .map(|step| {
            let mut folder = folder_before(&files, CARS, true);
            folder.stop_at(step, Fault::BeforeTheStep);
            drop(save(&folder, Path::new(NOTE), &job_of(&files)));
            folder.restart();
            folder
        })
        .find(|folder| is(folder, CARS, Some("new cars")) && !is_logged(folder))
        .unwrap();
    folder.set(&copy_of(TRASH), None);
    let before = folder.all_contents();

    let failure = end(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::Check(check) if check.changed == [Path::new(&copy_of(TRASH))]
    ));
    assert_eq!(folder.contents(NOTE), before.get(Path::new(NOTE)).cloned());
    assert!(is(&folder, CARS, Some("new cars")));
}

/// After a save is ended, the next start must not report a file that the save
/// was creating.
#[test]
fn a_file_that_an_ended_save_was_creating_is_not_reported_as_missing() {
    for (stop, folder) in stopped_saves(CARS) {
        if is_logged(&folder) {
            continue;
        }

        let new_file = temporary(WAITING, SAVE, "new");
        let created = folder.contents(WAITING).or(folder.contents(&new_file));

        end(&folder).unwrap();

        let removed = temporary(WAITING, SAVE, "removed");
        assert_eq!(folder.contents(&removed), created, "{stop:?}");
        let missing = put_extras_back(&folder, &folders(), Path::new(NOTE)).unwrap();
        assert_eq!(missing, [], "{stop:?}");
    }
}

#[test]
fn an_old_file_goes_back_even_if_its_copy_is_lost() {
    let old = temporary(CARS, SAVE, "old");
    let folder = stopped_save(|folder| {
        is(folder, CARS, Some("new cars")) && is(folder, &old, Some("old cars"))
    });
    folder.set(&copy_of(CARS), None);

    end(&folder).unwrap();

    assert_files(&folder, false, &[], "");
}

#[test]
fn a_missing_file_that_the_save_never_removed_is_listed() {
    // The save stopped before it copied any file.
    let folder = stopped_save(|folder| folder.contents(&copy_of(CARS)).is_none());
    folder.set(TRASH, None);
    folder.set(CARS, None);

    let result = end(&folder).unwrap();

    assert_eq!(result.changed, [CARS, TRASH].map(PathBuf::from));
    assert_files(&folder, false, &[CARS, TRASH], "");
}

#[test]
fn a_person_can_delete_two_files_that_the_save_was_going_to_remove() {
    let second = ("extras/notes.json", Some("old notes"), None);
    let files = [FILES[0], FILES[2], second, FILES[3]];
    let names = [TRASH, second.0];
    let mut cases = 0;

    for step in 0..EVERY_STEP {
        let mut folder = folder_before(&files, CARS, true);
        folder.stop_at(step, Fault::BeforeTheStep);
        drop(save(&folder, Path::new(NOTE), &job_of(&files)));
        folder.restart();
        let has_copy = |name| folder.contents(&copy_of(name)).is_some();

        // The test needs a save that left its note and has not copied either
        // file.
        if folder.contents(NOTE).is_none() || names.iter().any(|name| has_copy(name)) {
            continue;
        }

        for name in names {
            folder.set(name, None);
        }

        cases += 1;

        let result = end(&folder).unwrap_or_else(|failure| panic!("{step}: {failure:?}"));

        assert_eq!(result.ended, ended([SAVE]), "{step}");
        assert_eq!(result.changed, names.map(PathBuf::from), "{step}");
        assert_eq!(folder.contents(NOTE), None, "{step}");
        assert!(is(&folder, CARS, Some("old cars")), "{step}");
    }

    assert!(cases > 0);
}

const NOTES: &str = "extras/notes.json";

/// The save removes `TRASH` and then `NOTES`, and stops before the change log.
/// Only the copies still hold the old contents.
fn stopped_after_two_removals() -> Folder {
    let files = [
        FILES[2],
        (NOTES, Some("old notes"), None),
        FILES[1],
        FILES[3],
    ];
    let is_gone = |folder: &Folder| {
        let removed = temporary(NOTES, SAVE, "removed");
        is(folder, NOTES, None) && is(folder, &removed, None)
    };
    (0..EVERY_STEP)
        .map(|step| {
            let mut folder = folder_before(&files, CARS, true);
            folder.stop_at(step, Fault::BeforeTheStep);
            drop(save(&folder, Path::new(NOTE), &job_of(&files)));
            folder.restart();
            folder
        })
        .find(|folder| is_gone(folder) && !is_logged(folder))
        .unwrap()
}

#[test]
fn a_lost_copy_keeps_the_note_if_the_save_removed_a_later_file() {
    let folder = stopped_after_two_removals();
    folder.set(&copy_of(TRASH), None);

    let failure = end(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::Check(check) if check.changed == [Path::new(&copy_of(TRASH))]
    ));
    assert!(folder.contents(NOTE).is_some());
}

/// Without a copy, nothing shows whether the save or a person removed a file.
#[test]
fn a_save_is_ended_if_the_copies_of_all_its_removed_files_are_lost() {
    let folder = stopped_after_two_removals();
    folder.set(&copy_of(TRASH), None);
    folder.set(&copy_of(NOTES), None);

    let result = end(&folder).unwrap();

    assert_eq!(result.changed, [TRASH, NOTES].map(PathBuf::from));
    assert_eq!(result.ended, ended([SAVE]));
    assert_eq!(folder.contents(NOTE), None);
}

#[test]
fn a_copy_that_cannot_be_read_keeps_the_note() {
    let mut folder = stopped_after_two_removals();
    folder.set(&copy_of(TRASH), None);
    folder.silent = Some((copy_of(NOTES).into(), 0..FOREVER));
    let before = folder.all_contents();

    end(&folder).unwrap_err();

    assert_eq!(folder.all_contents(), before);
}

#[test]
fn a_last_file_that_does_not_change_does_not_count_as_a_log_entry() {
    let mut files = FILES;
    files[3].2 = files[3].1;
    let mut folder = extras(CARS, true);
    folder.stop_at(13, Fault::BeforeTheStep);
    save(&folder, Path::new(NOTE), &job_of(&files)).unwrap_err();
    folder.restart();
    assert!(is(&folder, CARS, Some("new cars")));

    end(&folder).unwrap();

    assert_files(&folder, false, &[], "");
}

#[test]
fn a_folder_that_cannot_be_read_is_not_changed() {
    for silent in [NOTE, CARS] {
        let mut folder = stopped_save(|folder| is(folder, CARS, Some("old cars")));
        let before = folder.all_contents();
        folder.silent = Some((silent.into(), 0..FOREVER));

        let failure = end(&folder).unwrap_err();

        let name = match failure.reason {
            FailureReason::Check(check) => check.unreadable[0].0.clone(),
            FailureReason::NotInPlace(name, Outcome::GaveUp("no answer")) => name,
            reason => panic!("{reason:?}"),
        };

        assert_eq!(name, Path::new(silent));
        assert_eq!(folder.all_contents(), before, "{silent}");
    }
}

#[test]
fn a_folder_of_notes_that_cannot_be_listed_is_reported() {
    let mut folder = stopped_before_the_log();
    folder.silent = Some(("extras/saving".into(), 0..FOREVER));

    let failure = end(&folder).unwrap_err();

    let FailureReason::Check(check) = failure.reason else {
        panic!("{:?}", failure.reason);
    };
    let expected = [(PathBuf::from("extras/saving"), "no answer")];
    assert_eq!(check.unreadable, expected);

    // The save has ended, and the next call returns its changes.
    folder.silent = None;
    assert_files(&folder, false, &[], "");
    assert_eq!(end(&folder).unwrap().ended, ended([SAVE]));
}

#[test]
fn files_that_are_there_do_not_delay_the_call() {
    let mut job = job_of(&FILES);
    job.steps
        .retain(|step| step.old.is_some() && step.new.is_some());
    let mut folder = extras(CARS, true);
    // The save stops while it writes the second new file.
    folder.stop_at(3, Fault::BeforeTheStep);
    save(&folder, Path::new(NOTE), &job).unwrap_err();
    folder.restart();

    end(&folder).unwrap();

    // The call looks in the note's folder six times and waits between the
    // tries. The pretend share shows the renamed note only after two waits.
    assert_eq!(folder.waits.get(), 5 + 2);
}

#[test]
fn a_name_that_cannot_be_removed_is_reported() {
    let spare = temporary(NOTE, SAVE, "new");
    let mut folder = stopped_save(|folder| folder.contents(&spare).is_none());
    folder.stuck.insert(spare.as_str().into());

    let result = end(&folder).unwrap();

    assert_eq!(result.left_behind, [(spare.into(), "refused")]);
}
