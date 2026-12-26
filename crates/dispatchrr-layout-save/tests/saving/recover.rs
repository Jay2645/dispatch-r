//! Each test stops a save of four files partway and then runs a recovery. The
//! expected results come from sections 2 and 3 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::collections::BTreeSet;
use std::ops::Range;
use std::path::{Path, PathBuf};

use dispatchrr_layout_save::{
    FailureReason, FileFingerprint, OldFile, Outcome, Recovered, RecoveryFailure, SaveJob,
    SaveStep, recover, save,
};

use crate::folder::{FAULTS, Fault, Folder, NAME, Write};
use crate::save::{
    ENGINES, FILES, LOG, NOTE, TRAINS, assert_all_new, assert_all_old,
    assert_note_lists_every_file, job, kept_files, layout, layout_with_target, paths, run,
    step_count, temporary_names,
};

type RecoveryResult = Result<Recovered<&'static str>, RecoveryFailure<&'static str>>;

/// A save writes the note in two steps. It then writes each new file in one
/// step. Every new file is complete from this step number on.
const ALL_WRITTEN: usize = 5;
/// This number is larger than the step count of any recovery.
const EVERY_STEP: usize = 100;
/// The crate gives up on a removal after this many refused steps.
const TRIES: usize = 6;
/// This number is larger than the number of waits in any recovery.
const FOREVER: usize = 100_000;

fn run_recovery(folder: &Folder) -> RecoveryResult {
    let result = recover(folder, Path::new(NOTE));

    if result.is_ok() {
        folder.assert_every_move_is_flushed("a finished recovery");
    }

    result
}

fn new_file(name: &str) -> String {
    format!("{name}.{}.dispatch-r-new", job().id)
}

fn kept_file(name: &str) -> String {
    format!("{name}.{}.dispatch-r-old", job().id)
}

/// The place where a save stops. `fault` is the problem with the last step.
#[derive(Debug, Clone, Copy)]
struct Stop {
    /// The file that another program writes to or removes.
    target: &'static str,
    can_exchange: bool,
    step: usize,
    fault: Fault,
}

impl Stop {
    fn has_every_new_file(self) -> bool {
        let is_last_write = self.step == ALL_WRITTEN - 1 && self.fault == Fault::AfterTheStep;
        self.step >= ALL_WRITTEN || is_last_write
    }

    /// Returns the folder as the stopped save left it.
    fn folder(self) -> Folder {
        let mut folder = layout_with_target(self.target, self.can_exchange);
        folder.stop_at(self.step, self.fault);
        // If a save stops after its last step, the save has already succeeded.
        drop(run(&folder));
        folder.restart();
        folder
    }
}

/// Lists every way a save can stop at `first_step` or later.
fn stops(target: &'static str, first_step: usize) -> Vec<Stop> {
    let mut stops = Vec::new();

    for can_exchange in [true, false] {
        for step in first_step..step_count(can_exchange) {
            stops.extend(FAULTS.map(|fault| Stop {
                target,
                can_exchange,
                step,
                fault,
            }));
        }
    }

    stops
}

/// Lists the stopped saves that leave a note, each with its folder. If two
/// saves leave the same files, only one is listed. If `is_damaged` is true, the
/// new change log is removed from each folder.
fn stopped_saves(target: &'static str, is_damaged: bool) -> Vec<(Stop, Folder)> {
    let mut earlier = BTreeSet::new();
    let stops = stops(target, 0).into_iter();
    stops
        .map(|stop| (stop, stop.folder()))
        .filter(|(_, folder)| folder.contents(NOTE).is_some())
        .filter(|(_, folder)| !is_damaged || has_log_to_move(folder))
        .inspect(|(_, folder)| {
            if is_damaged {
                folder.set(&new_file(LOG), None);
            }
        })
        .filter(|(stop, folder)| earlier.insert((stop.can_exchange, folder.all_contents())))
        .collect()
}

/// Returns the folders of the stopped saves that a recovery can finish.
fn finishable_saves() -> impl Iterator<Item = Folder> {
    let saves = stopped_saves(NAME, false).into_iter();
    let finishable = saves.filter(|(stop, _)| stop.has_every_new_file());
    finishable.map(|(_, folder)| folder)
}

/// Returns true if the new change log is still under its temporary name.
fn has_log_to_move(folder: &Folder) -> bool {
    let is_in_place = folder.contents(LOG).as_deref() == Some("new log");
    !is_in_place && folder.contents(&new_file(LOG)).is_some()
}

/// Checks the result of a recovery in a test without a second program.
fn assert_result_is_honest(folder: &Folder, result: &RecoveryResult, case: &str) {
    for (_, old, _) in FILES {
        assert!(old.is_none_or(|old| folder.holds(old)), "{old:?}: {case}");
    }

    assert!(folder.still_has_the_first_file(), "{case}: {result:?}");

    for (name, old, new) in FILES {
        let contents = folder.contents(name);
        let whole = [old, new, Some("theirs"), None];
        assert!(whole.contains(&contents.as_deref()), "{name}: {case}");
    }

    let left = match result {
        Ok(Recovered::NoNote) => {
            assert_eq!(folder.contents(NOTE), None, "{case}");
            return;
        }
        Ok(Recovered::Finished(left)) => {
            assert_all_new(folder, case);
            assert_old_files_are_kept(folder, case);
            left
        }
        Err(failure) => {
            assert_failure_is_honest(folder, failure, case);
            return;
        }
    };

    let allowed = &paths(left) | &kept_files(folder);
    let names = temporary_names(folder);
    assert!(names.is_subset(&allowed), "{names:?}: {left:?}: {case}");
}

fn assert_old_files_are_kept(folder: &Folder, case: &str) {
    let kept = kept_files(folder);

    for name in [NAME, ENGINES] {
        let is_kept = kept
            .iter()
            .any(|file| file.to_str().unwrap().starts_with(name));
        assert!(is_kept, "the old {name} is gone: {case}");
    }
}

fn assert_failure_is_honest(folder: &Folder, failure: &RecoveryFailure<&'static str>, case: &str) {
    assert_note_lists_every_file(folder, case);
    let unreadable = paths(&failure.unreadable);

    for (name, _, new) in FILES {
        if unreadable.contains(Path::new(name)) {
            continue;
        }

        let is_new = folder.contents(name).as_deref() == new;
        let is_listed = failure.saved.contains(&PathBuf::from(name));
        assert_eq!(is_listed, is_new, "{name}: {case}");
    }
}

fn changed_files(result: &RecoveryResult) -> Vec<PathBuf> {
    match &result.as_ref().unwrap_err().reason {
        FailureReason::Check(check) => check.changed.clone(),
        FailureReason::NotInPlace(name, Outcome::ChangedByAnotherProgram) => vec![name.clone()],
        reason => panic!("{reason:?}"),
    }
}

/// Checks that the recovery reports the file that holds the other program's
/// work. The recovery may also report a half-written file or a missing file.
fn assert_changed(folder: &Folder, result: &RecoveryResult, target: &str, case: &str) {
    let changed = changed_files(result);
    let holds_their_work =
        |file: &PathBuf| folder.contents(file.to_str().unwrap()).as_deref() == Some("theirs");
    assert!(changed.iter().any(holds_their_work), "{changed:?}: {case}");

    let is_of_target = |file: &PathBuf| file.to_str().unwrap().starts_with(target);
    assert!(changed.iter().all(is_of_target), "{changed:?}: {case}");
}

#[test]
fn recovery_without_a_note_changes_nothing() {
    for can_exchange in [true, false] {
        let folder = layout(can_exchange);
        folder.set(&kept_file(NAME), Some("older cars"));
        let names = folder.names();

        let result = run_recovery(&folder);

        assert!(matches!(result, Ok(Recovered::NoNote)), "{result:?}");
        assert_eq!(folder.steps_taken.get(), 0);
        assert_eq!(folder.names(), names);
        assert_all_old(&folder, "");
    }
}

#[test]
fn a_save_that_stopped_after_writing_every_new_file_is_finished() {
    for (stop, folder) in stopped_saves(NAME, false) {
        if !stop.has_every_new_file() {
            continue;
        }

        let result = run_recovery(&folder);

        let Ok(Recovered::Finished(left)) = &result else {
            panic!("{stop:?}: {result:?}");
        };
        assert_eq!(left, &[], "{stop:?}");
        let kept = [NAME, ENGINES].map(|name| PathBuf::from(kept_file(name)));
        assert_eq!(temporary_names(&folder), kept.into(), "{stop:?}");
        assert_result_is_honest(&folder, &result, &format!("{stop:?}"));
        assert_eq!(folder.contents(NOTE), None, "{stop:?}");
    }
}

#[test]
fn a_save_that_stopped_before_writing_every_new_file_keeps_everything() {
    for (stop, folder) in stopped_saves(NAME, false) {
        if stop.has_every_new_file() {
            continue;
        }

        let before = folder.all_contents();

        let result = run_recovery(&folder);

        let reason = &result.as_ref().unwrap_err().reason;
        assert!(
            matches!(reason, FailureReason::NewFileIncomplete(_)),
            "{stop:?}: {reason:?}"
        );
        assert_eq!(folder.all_contents(), before, "{stop:?}");
        assert_result_is_honest(&folder, &result, &format!("{stop:?}"));
    }
}

#[test]
fn a_spare_temporary_new_name_does_not_stop_the_recovery() {
    let is_moved = |folder: &Folder| {
        let is_new = folder.contents(LOG).as_deref() == Some("new log");
        is_new && folder.contents(&kept_file(LOG)).is_none()
    };
    let folder = finishable_saves().find(is_moved).unwrap();
    folder.set(&new_file(LOG), Some("new log"));

    let result = run_recovery(&folder);

    let Ok(Recovered::Finished(left)) = &result else {
        panic!("{result:?}");
    };
    assert_eq!(left, &[]);
    assert_eq!(folder.contents(&new_file(LOG)), None);
    assert_eq!(folder.contents(NOTE), None);
    assert_all_new(&folder, "");
}

/// Returns true if no file has its new contents yet. A missing file still
/// counts as old, because a recovery puts its old contents back first.
fn has_only_old_files(folder: &Folder) -> bool {
    FILES.iter().all(|(name, old, new)| {
        let contents = folder.contents(name);
        contents.as_deref() == *old || (contents.is_none() && new.is_some())
    })
}

#[test]
fn a_new_file_that_is_missing_or_half_written_never_gets_its_name() {
    for contents in [None, Some("new")] {
        for (stop, folder) in stopped_saves(NAME, true) {
            folder.set(&new_file(LOG), contents);
            let is_old = has_only_old_files(&folder);
            let case = format!("{contents:?}, {stop:?}");

            let result = run_recovery(&folder);

            assert_result_is_honest(&folder, &result, &case);
            assert_eq!(folder.contents(LOG).unwrap(), "old log", "{case}");

            let reason = result.unwrap_err().reason;
            let FailureReason::NewFileIncomplete(name) = &reason else {
                panic!("{case}: {reason:?}");
            };
            // If no file has changed yet, an earlier new file may be incomplete
            // too.
            assert!(is_old || name == Path::new(&new_file(LOG)), "{case}");
        }
    }
}

/// Stops a recovery at each step and runs it again.
fn stop_recovery_and_run_again(stop: Stop, can_succeed: bool, prepare: impl Fn(&Folder)) {
    for step in 0..EVERY_STEP {
        for fault in FAULTS {
            let case = format!("{stop:?}, recovery: {fault:?} at {step}");
            let mut folder = stop.folder();
            prepare(&folder);
            folder.stop_at(step, fault);
            let first = run_recovery(&folder);
            let is_over = folder.steps_taken.get() <= step;
            assert_result_is_honest(&folder, &first, &case);
            folder.restart();

            let second = run_recovery(&folder);

            assert_eq!(second.is_ok(), can_succeed, "{case}: {second:?}");
            assert_result_is_honest(&folder, &second, &case);
            assert_eq!(folder.contents(NOTE).is_none(), can_succeed, "{case}");

            if is_over {
                return;
            }
        }
    }

    panic!("the recovery never ended: {stop:?}");
}

#[test]
fn a_recovery_that_stops_at_any_step_can_run_again() {
    for (stop, _) in stopped_saves(NAME, false) {
        stop_recovery_and_run_again(stop, stop.has_every_new_file(), |_| {});
    }

    for (stop, _) in stopped_saves(NAME, true) {
        stop_recovery_and_run_again(stop, false, |folder| {
            folder.set(&new_file(LOG), Some("new"));
        });
    }
}

#[test]
fn nothing_is_lost_if_steps_of_a_recovery_keep_failing() {
    for length in [1, 6, 12, 13, 20] {
        for start in [0, 1, 4] {
            let mut folders = stopped_saves(NAME, false);
            folders.extend(stopped_saves(NAME, true));
            fail_steps(folders, start..start + length);
        }
    }
}

fn fail_steps(folders: Vec<(Stop, Folder)>, steps: Range<usize>) {
    for (stop, mut folder) in folders {
        folder.fails = Some((steps.clone(), Fault::BeforeTheStep));

        let result = run_recovery(&folder);

        let case = format!("{stop:?}, steps {steps:?} fail");
        assert_result_is_honest(&folder, &result, &case);
    }
}

#[test]
fn a_recovery_that_can_do_nothing_lists_the_files_with_new_contents() {
    for (stop, mut folder) in stopped_saves(NAME, false) {
        let is_ready = stop.step >= ALL_WRITTEN && has_log_to_move(&folder);

        if !is_ready {
            continue;
        }

        folder.fails = Some((0..usize::MAX, Fault::BeforeTheStep));

        let result = run_recovery(&folder);

        assert!(result.is_err(), "{stop:?}: {result:?}");
        assert_result_is_honest(&folder, &result, &format!("{stop:?}"));
    }
}

#[test]
fn an_old_file_that_keeps_the_new_files_temporary_name_is_reported() {
    let name = new_file(NAME);
    let is_swapped = |(stop, folder): &(Stop, Folder)| {
        let has_new = folder.contents(NAME).as_deref() == Some("new cars");
        stop.can_exchange && has_new && folder.contents(&name).as_deref() == Some("old cars")
    };
    let saves = stopped_saves(NAME, false).into_iter();
    let (_, mut folder) = { saves }.find(is_swapped).unwrap();
    folder.fails = Some((0..TRIES, Fault::BeforeTheStep));

    let result = run_recovery(&folder);

    let Ok(Recovered::Finished(left)) = result else {
        panic!("{result:?}");
    };
    assert_eq!(left, [(PathBuf::from(name), "refused")]);
}

/// Recovers `folder` while the share refuses `TRIES` steps, from `first` on. If
/// a temporary file of a layout file is reported as left behind, it has to be
/// in the folder.
fn check_the_leftover_report(mut folder: Folder, first: usize) {
    folder.fails = Some((first..first + TRIES, Fault::BeforeTheStep));

    let Ok(Recovered::Finished(left)) = run_recovery(&folder) else {
        return;
    };

    // A copy or the note may have no temporary file at all. The crate still
    // reports that name if the share refuses to remove it.
    let is_of_a_layout_file = |name: &str| FILES.iter().any(|(file, ..)| name.starts_with(file));
    let names = left.iter().filter_map(|(path, _)| path.to_str());

    for name in names.filter(|name| is_of_a_layout_file(name)) {
        assert!(folder.contents(name).is_some(), "{name} from step {first}");
    }
}

#[test]
fn a_spare_name_that_is_removed_later_is_not_reported() {
    for first in 0..EVERY_STEP {
        for folder in finishable_saves() {
            check_the_leftover_report(folder, first);
        }
    }
}

#[test]
fn an_old_file_is_never_lost_on_a_share_that_stays_wrong() {
    for is_damaged in [false, true] {
        for (stop, folder) in stopped_saves(NAME, is_damaged) {
            check_a_share_that_stays_wrong(folder, stop);
        }

        // The share already gave a wrong answer during the save.
        for (stop, folder) in stopped_saves(NAME, is_damaged) {
            let hidden = [NAME, ENGINES, LOG].map(|name| (kept_file(name).into(), FOREVER));
            folder.missing_until.borrow_mut().extend(hidden);
            check_a_share_that_stays_wrong(folder, stop);
        }
    }
}

fn check_a_share_that_stays_wrong(mut folder: Folder, stop: Stop) {
    folder.late_old_names = Some(FOREVER);

    let result = run_recovery(&folder);

    assert!(folder.holds("old engines"), "{stop:?}: {result:?}");
    assert!(folder.still_has_the_first_file(), "{stop:?}: {result:?}");
}

#[test]
fn an_old_file_stays_if_the_share_hides_the_file_that_was_put_back() {
    let (_, folder) = stopped_saves(NAME, true)
        .into_iter()
        .find(|(_, folder)| folder.contents(&kept_file(NAME)).is_some())
        .unwrap();
    // Someone restored the old cars file from a backup.
    folder.set(NAME, Some("old cars"));
    let hidden = (NAME.into(), FOREVER);
    folder.missing_until.borrow_mut().extend([hidden]);

    let result = run_recovery(&folder);

    assert!(result.is_err(), "{result:?}");
    assert!(folder.still_has_the_first_file());
    assert!(folder.contents(NOTE).is_some());
}

/// Each entry has a file and the write that another program makes to it.
const WRITES: [(&str, Write); 7] = [
    (NAME, Write::IntoTheOpenFile("theirs")),
    (NAME, Write::AtTheName),
    (NAME, Write::RemoveTheName),
    (ENGINES, Write::IntoTheOpenFile("theirs")),
    (ENGINES, Write::AtTheName),
    (TRAINS, Write::AtTheName),
    (TRAINS, Write::RemoveTheName),
];

fn assert_their_work_is_safe(folder: &Folder, write: Write, case: &str) {
    if matches!(write, Write::RemoveTheName) {
        return;
    }

    assert!(folder.holds("theirs"), "{case}");
    assert!(folder.still_has_the_first_file(), "{case}");
}

#[test]
fn another_programs_work_from_before_a_recovery_is_kept_and_reported() {
    for (target, write) in WRITES {
        let mut folders = stopped_saves(target, false);
        folders.extend(stopped_saves(target, true));

        for (stop, folder) in folders {
            write_before_a_recovery(folder, target, write, &format!("{write:?}, {stop:?}"));
        }
    }
}

fn write_before_a_recovery(mut folder: Folder, target: &str, write: Write, case: &str) {
    folder.write = Some((0, write));
    folder.let_the_other_program_write(0);
    folder.write = None;
    // By the time of the recovery, the share reports the change.
    folder.missing_until.borrow_mut().remove(Path::new(target));
    let is_left_missing = folder.contents(target).is_none()
        && folder.contents(&kept_file(target)).as_deref() == Some("theirs");

    let result = run_recovery(&folder);

    assert_their_work_is_safe(&folder, write, case);

    if is_left_missing {
        assert_eq!(folder.contents(target).as_deref(), Some("theirs"), "{case}");
    }

    if folder.holds("theirs") {
        assert_changed(&folder, &result, target, case);
        assert_note_lists_every_file(&folder, case);
    }
}

#[test]
fn another_programs_work_during_a_recovery_is_never_lost() {
    for (target, write) in WRITES {
        for (stop, _) in stopped_saves(target, false) {
            write_at_every_step(stop, write, |_| {});
        }

        for (stop, _) in stopped_saves(target, true) {
            write_at_every_step(stop, write, |folder| {
                folder.set(&new_file(LOG), None);
            });
        }
    }
}

fn write_at_every_step(stop: Stop, write: Write, prepare: impl Fn(&Folder)) {
    for step in 0..EVERY_STEP {
        let mut folder = stop.folder();
        prepare(&folder);
        folder.write = Some((step, write));

        let result = run_recovery(&folder);

        if folder.steps_taken.get() <= step {
            return;
        }

        let case = format!("{write:?} at {step}, {stop:?}");
        assert_their_work_is_safe(&folder, write, &case);

        if let Err(failure) = &result {
            assert_failure_is_honest(&folder, failure, &case);
        }
    }

    panic!("the recovery never ended: {write:?}, {stop:?}");
}

#[test]
fn a_changed_file_stops_a_recovery_before_it_changes_any_other_file() {
    for (stop, folder) in stopped_saves(NAME, false) {
        folder.set(TRAINS, Some("theirs"));
        // The save may have left the first file missing. The recovery puts that
        // file back before it does anything else.
        let cars = folder.contents(NAME).unwrap_or("old cars".to_owned());

        let result = run_recovery(&folder);

        assert_changed(&folder, &result, TRAINS, &format!("{stop:?}"));
        assert_eq!(folder.contents(TRAINS).unwrap(), "theirs", "{stop:?}");
        assert_eq!(folder.contents(NAME), Some(cars), "{stop:?}");
        assert_note_lists_every_file(&folder, &format!("{stop:?}"));
        assert!(folder.steps_taken.get() <= 1, "{stop:?}");

        let next_save = save(&folder, Path::new(NOTE), &job()).unwrap_err();
        assert!(matches!(
            next_save.reason,
            FailureReason::EarlierSaveUnfinished
        ));
    }
}

#[test]
fn a_file_that_could_be_half_written_or_changed_stays_and_is_reported() {
    // The save stopped while it was writing the new cars file.
    let stop = Stop {
        target: NAME,
        can_exchange: true,
        step: 2,
        fault: Fault::HalfwayThroughAMove,
    };
    let folder = stop.folder();
    let half = folder.contents(&new_file(NAME)).unwrap();
    folder.set(NAME, None);
    let names = folder.names();

    let result = run_recovery(&folder);

    let expected = [NAME.to_owned(), new_file(NAME)].map(PathBuf::from);
    assert_eq!(changed_files(&result), expected);
    assert_eq!(folder.contents(&new_file(NAME)), Some(half));
    assert_eq!(folder.names(), names);
}

#[test]
fn a_missing_old_file_of_a_home_program_is_reported() {
    for (stop, folder) in stopped_saves(NAME, false) {
        if folder.contents(&kept_file(NAME)).is_none() || folder.contents(NAME).is_none() {
            continue;
        }

        folder.set(&kept_file(NAME), None);

        let result = run_recovery(&folder);

        assert_eq!(changed_files(&result), [Path::new(NAME)], "{stop:?}");
    }
}

#[test]
fn a_note_that_appears_late_or_is_unreadable_for_a_moment_is_found() {
    for folder in finishable_saves() {
        let late = (NOTE.into(), 3);
        folder.missing_until.borrow_mut().extend([late]);
        run_recovery(&folder).unwrap();
        assert_eq!(folder.contents(NOTE), None);
    }

    for mut folder in finishable_saves() {
        folder.unreadable_from = Some((0, 3));
        run_recovery(&folder).unwrap();
        assert_eq!(folder.contents(NOTE), None);
    }
}

#[test]
fn a_file_that_is_reported_missing_for_a_moment_does_not_stop_a_recovery() {
    for (stop, folder) in stopped_saves(NAME, false) {
        if !stop.has_every_new_file() {
            continue;
        }

        for name in folder.names() {
            let folder = stop.folder();
            let late = (name.as_str().into(), 3);
            folder.missing_until.borrow_mut().extend([late]);

            let result = run_recovery(&folder);

            let is_finished = matches!(result, Ok(Recovered::Finished(_)));
            assert!(is_finished, "{name}, {stop:?}: {result:?}");
        }
    }
}

#[test]
fn a_new_file_that_goes_missing_for_a_moment_does_not_stop_a_recovery() {
    for can_exchange in [true, false] {
        let stop = Stop {
            target: NAME,
            can_exchange,
            step: ALL_WRITTEN,
            fault: Fault::BeforeTheStep,
        };
        let folder = stop.folder();
        // The recovery has already found every new file when it takes its first
        // step.
        folder
            .goes_missing
            .replace(Some((new_file(NAME).into(), 1, 3)));

        let result = run_recovery(&folder);

        let is_finished = matches!(&result, Ok(Recovered::Finished(left)) if left.is_empty());
        assert!(is_finished, "{can_exchange}: {result:?}");
        assert_all_new(&folder, "");
        assert_old_files_are_kept(&folder, "");
    }
}

#[test]
fn a_folder_that_cannot_be_read_is_not_changed() {
    for (_, mut folder) in stopped_saves(NAME, false) {
        folder.unreadable_from = Some((0, usize::MAX));

        let failure = run_recovery(&folder).unwrap_err();

        let FailureReason::Check(check) = &failure.reason else {
            panic!("{failure:?}");
        };
        assert_eq!(check.unreadable, [(PathBuf::from(NOTE), "no answer")]);
        assert_eq!(folder.steps_taken.get(), 0);
    }
}

#[test]
fn files_that_cannot_be_read_any_more_are_reported() {
    // The recovery can read the note at step zero. The share stops answering
    // from step one.
    let (_, mut folder) = stopped_saves(NAME, true).pop().unwrap();
    folder.unreadable_from = Some((1, usize::MAX));

    let failure = run_recovery(&folder).unwrap_err();

    assert_eq!(failure.saved, Vec::<PathBuf>::new());
    let all = FILES.map(|(name, ..)| PathBuf::from(name));
    assert_eq!(paths(&failure.unreadable), BTreeSet::from(all));
}

#[test]
fn a_note_that_is_not_json_is_reported() {
    let folder = layout(true);
    folder.set(NOTE, Some("half a no"));

    let failure = run_recovery(&folder).unwrap_err();

    assert!(matches!(failure.reason, FailureReason::Note(_)));
    assert_eq!(folder.steps_taken.get(), 0);
    assert_eq!(folder.contents(NOTE).unwrap(), "half a no");
}

/// Returns a job that saves one file without changing its contents.
fn unchanged_job(is_kept: bool) -> SaveJob {
    let step = SaveStep {
        path: NAME.into(),
        old: Some(OldFile {
            fingerprint: FileFingerprint::of(b"old cars"),
            copy: "extras/backups/cars.xml".into(),
            is_kept,
        }),
        new: Some(b"old cars".to_vec()),
    };

    SaveJob {
        steps: vec![step],
        ..job()
    }
}

#[test]
fn an_unchanged_file_is_not_reported_as_another_programs_work() {
    for (can_exchange, is_kept) in [(true, true), (true, false), (false, true), (false, false)] {
        for step in 0..EVERY_STEP {
            for fault in FAULTS {
                let mut folder = Folder::with_target(NAME, &[(NAME, "old cars")], can_exchange);
                folder.stop_at(step, fault);
                drop(save(&folder, Path::new(NOTE), &unchanged_job(is_kept)));
                folder.restart();

                let result = run_recovery(&folder);

                let case = format!("{can_exchange}, {is_kept}, {fault:?} at {step}");
                assert_eq!(folder.contents(NAME).unwrap(), "old cars", "{case}");
                let is_finished = matches!(result, Ok(Recovered::Finished(_)));
                let mut names = folder.names().into_iter();
                let spare = names.find(|name| name.ends_with("dispatch-r-new"));
                assert!(!is_finished || spare.is_none(), "{case}: {spare:?}");
                let reason = result.err().map(|failure| failure.reason);
                let is_expected =
                    matches!(reason, None | Some(FailureReason::NewFileIncomplete(_)));
                assert!(is_expected, "{case}: {reason:?}");
            }
        }
    }
}

#[test]
fn a_note_with_a_temporary_name_that_no_save_gives_is_refused() {
    for folder in finishable_saves() {
        let note = folder.contents(NOTE).unwrap();
        folder.set(NOTE, Some(&note.replace(&new_file(LOG), "elsewhere")));
        let names = folder.names();
        let steps = folder.steps_taken.get();

        let failure = run_recovery(&folder).unwrap_err();

        let FailureReason::WrongTemporaryName(path) = &failure.reason else {
            panic!("{:?}", failure.reason);
        };
        assert_eq!(path, Path::new(LOG));
        assert_eq!(folder.steps_taken.get(), steps);
        assert_eq!(folder.names(), names);
    }
}

#[test]
fn a_recovery_keeps_the_note_until_every_folder_is_flushed() {
    for folder in finishable_saves() {
        let note = folder.contents(NOTE);
        folder.failed_flushes.set(usize::MAX);
        assert!(run_recovery(&folder).is_err());
        assert_eq!(folder.contents(NOTE), note);

        folder.failed_flushes.set(0);
        run_recovery(&folder).unwrap();
        assert_eq!(folder.contents(NOTE), None);
        assert_all_new(&folder, "a second recovery");
    }
}

#[test]
fn a_recovery_uses_a_new_file_only_after_it_is_on_the_disk() {
    let folders = finishable_saves().filter(has_log_to_move);

    for folder in folders {
        let note = folder.contents(NOTE);
        folder.failed_writes_again.set(usize::MAX);
        let failure = run_recovery(&folder).unwrap_err();
        let reason = failure.reason;
        assert!(
            matches!(reason, FailureReason::NotWritten(..)),
            "{reason:?}"
        );
        assert_eq!(folder.contents(NOTE), note);
        assert!(has_log_to_move(&folder));

        folder.failed_writes_again.set(1);
        run_recovery(&folder).unwrap();
        assert_all_new(&folder, "a second recovery");
    }
}
