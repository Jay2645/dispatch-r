//! Each test ends a stopped save. Then the test deletes what that save left
//! behind. The expected results come from section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`. See step 5 of ending
//! a save.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use dispatchrr_layout_save::{CleanedUp, FailureReason, clean_up_ended_save, end_save};

use crate::end_save::{
    CARS, EVERY_STEP, FILES, SAVE, Stop, assert_next_save_works, copy_of, end, folders, is_logged,
    renamed_note, stopped_before_the_log, stopped_save, stopped_saves,
};
use crate::folder::{FAULTS, Folder};
use crate::missing_files::temporary;
use crate::save::NOTE;

type CleanResult = Result<CleanedUp<&'static str>, FailureReason<&'static str>>;

fn clean_up(folder: &Folder) -> CleanResult {
    clean_up_ended_save(folder, Path::new(&renamed_note(SAVE)))
}

/// If a save stops before it writes its entry in the change log, the new
/// contents stay under temporary names.
fn ended_before_the_log() -> Folder {
    let folder = stopped_before_the_log();
    end(&folder).unwrap();
    assert_eq!(folder.contents(&new_cars()).as_deref(), Some("new cars"));
    folder
}

/// The temporary name of the new list of cars.
fn new_cars() -> String {
    temporary(CARS, SAVE, "new")
}

/// Returns the files that have their real names.
fn real_files(folder: &Folder) -> Vec<(PathBuf, String)> {
    let files = folder.all_contents().into_iter();
    files
        .filter(|(name, _)| !name.to_string_lossy().contains(".dispatch-r-"))
        .collect()
}

fn temporary_names(folder: &Folder) -> BTreeSet<PathBuf> {
    let names = folder.names().into_iter();
    names
        .filter(|name| name.contains(".dispatch-r-"))
        .map(PathBuf::from)
        .collect()
}

/// Returns true if these contents are half written.
fn is_half_written(contents: &str) -> bool {
    let mut texts = FILES
        .iter()
        .flat_map(|(_, old, new)| [*old, *new])
        .flatten();
    texts.any(|text| text != contents && text.starts_with(contents))
}

/// Checks that every temporary file still in the folder is half written.
fn assert_only_half_written_files_are_left(folder: &Folder, case: &str) {
    assert_eq!(folder.contents(&renamed_note(SAVE)), None, "{case}");

    for name in temporary_names(folder) {
        let contents = folder.contents(name.to_str().unwrap()).unwrap();
        assert!(is_half_written(&contents), "{name:?}: {contents}: {case}");
    }
}

/// Checks the result of the one call that removed the renamed note.
fn assert_clean(folder: &Folder, result: &CleanResult, case: &str) {
    let result = result
        .as_ref()
        .unwrap_or_else(|failure| panic!("{case}: {failure:?}"));
    let unknown: BTreeSet<_> = result.unknown.iter().cloned().collect();

    assert_eq!(temporary_names(folder), unknown, "{case}");
    assert_only_half_written_files_are_left(folder, case);
}

#[test]
fn cleaning_up_removes_the_temporary_files_and_then_the_renamed_note() {
    for (stop, folder) in stopped_saves(CARS) {
        let case = format!("{stop:?}");
        end(&folder).unwrap();
        let before = real_files(&folder);

        let result = clean_up(&folder);

        assert_clean(&folder, &result, &case);
        assert_eq!(result.unwrap().left_behind, [], "{case}");
        assert_eq!(real_files(&folder), before, "{case}");
        let ending = end_save(&folder, &folders(), Path::new(NOTE)).unwrap();
        assert!(ending.ended.is_empty(), "{case}");
        assert_next_save_works(&folder, &case);
    }
}

#[test]
fn cleaning_up_can_stop_at_any_step_and_run_again() {
    for (stop, _) in stopped_saves(CARS) {
        clean_up_twice(stop);
    }
}

fn clean_up_twice(stop: Stop) {
    for step in 0..EVERY_STEP {
        for fault in FAULTS {
            let case = format!("{stop:?}, cleaning up: {fault:?} at {step}");
            let mut folder = stop.folder();
            end(&folder).unwrap();
            folder.restart();
            let before = real_files(&folder);
            folder.stop_at(step, fault);
            drop(clean_up(&folder));
            let is_over = folder.steps_taken.get() <= step;
            folder.restart();

            let second = clean_up(&folder);

            second.unwrap_or_else(|failure| panic!("{case}: {failure:?}"));
            assert_only_half_written_files_are_left(&folder, &case);
            assert_eq!(real_files(&folder), before, "{case}");

            if is_over {
                return;
            }
        }
    }

    panic!("`clean_up_ended_save` never succeeded: {stop:?}");
}

#[test]
fn a_temporary_file_that_someone_changed_stays_and_is_listed() {
    let folder = ended_before_the_log();
    folder.set(&new_cars(), Some("their cars"));

    let result = clean_up(&folder).unwrap();

    assert_eq!(result.unknown, [PathBuf::from(new_cars())]);
    assert_eq!(folder.contents(&new_cars()).as_deref(), Some("their cars"));
    assert_eq!(folder.contents(&renamed_note(SAVE)), None);
}

#[test]
fn the_temporary_files_of_another_write_stay() {
    let folder = ended_before_the_log();
    let other = temporary(CARS, 3, "old");
    folder.set(&other, Some("old cars"));

    clean_up(&folder).unwrap();

    assert_eq!(temporary_names(&folder), [PathBuf::from(other)].into());
}

#[test]
fn the_renamed_note_stays_until_every_temporary_file_is_removed() {
    let mut folder = ended_before_the_log();
    folder.stuck.insert(new_cars().into());

    let result = clean_up(&folder).unwrap();

    let left: Vec<_> = result.left_behind.iter().map(|(path, _)| path).collect();
    assert_eq!(left, [Path::new(&new_cars())]);
    assert!(folder.contents(&renamed_note(SAVE)).is_some());

    folder.stuck.clear();
    let second = clean_up(&folder);

    assert_clean(&folder, &second, "the second call");
}

#[test]
fn a_temporary_file_that_is_missing_for_a_moment_is_still_removed() {
    for name in temporary_names(&ended_before_the_log()) {
        let folder = ended_before_the_log();
        *folder.goes_missing.borrow_mut() = Some((name.clone(), 0, 3));

        let result = clean_up(&folder);

        assert_clean(&folder, &result, &name.to_string_lossy());
    }
}

#[test]
fn a_path_that_is_not_a_renamed_note_is_refused() {
    let folder = stopped_save(is_logged);
    let before = folder.all_contents();
    let other = temporary(NOTE, SAVE, "new");

    for path in [NOTE, &other, &copy_of(CARS)] {
        let failure = clean_up_ended_save(&folder, Path::new(path)).unwrap_err();

        let is_refused = matches!(&failure, FailureReason::NotEndedNote(it)
            if it == Path::new(path));
        assert!(is_refused, "{path}: {failure:?}");
    }

    assert_eq!(folder.all_contents(), before);
}

#[test]
fn a_note_under_the_name_of_another_save_is_refused() {
    let folder = ended_before_the_log();
    let note = folder.contents(&renamed_note(SAVE)).unwrap();
    folder.set(&renamed_note(3), Some(&note));
    let before = folder.all_contents();

    let failure = clean_up_ended_save(&folder, Path::new(&renamed_note(3))).unwrap_err();

    assert!(matches!(failure, FailureReason::NotEndedNote(_)));
    assert_eq!(folder.all_contents(), before);
}

#[test]
fn nothing_is_removed_if_the_renamed_note_cannot_be_read() {
    let folder = ended_before_the_log();
    folder.set(&renamed_note(SAVE), Some("not a note"));
    let before = folder.all_contents();

    let failure = clean_up(&folder).unwrap_err();

    assert!(matches!(failure, FailureReason::Note(_)));
    assert_eq!(folder.all_contents(), before);
}

#[test]
fn nothing_is_removed_if_a_folder_cannot_be_listed() {
    let mut folder = ended_before_the_log();
    folder.silent = Some(("extras/backups".into(), 0..usize::MAX));
    let before = folder.all_contents();

    let failure = clean_up(&folder).unwrap_err();

    assert!(matches!(failure, FailureReason::Check(_)));
    assert_eq!(folder.all_contents(), before);
}

#[test]
fn nothing_is_removed_if_a_temporary_file_cannot_be_read() {
    let mut folder = ended_before_the_log();
    folder.silent = Some((new_cars().into(), 0..usize::MAX));
    let before = folder.all_contents();

    let failure = clean_up(&folder).unwrap_err();

    assert!(matches!(failure, FailureReason::Check(_)));
    assert_eq!(folder.all_contents(), before);
}

#[test]
fn one_failed_step_does_not_stop_a_clean_up() {
    for step in 0..EVERY_STEP {
        let mut steps_taken = 0;

        for fault in FAULTS {
            let mut folder = ended_before_the_log();
            folder.restart();
            folder.fails = Some((step..step + 1, fault));

            let result = clean_up(&folder);

            assert_clean(&folder, &result, &format!("{fault:?} at {step}"));
            steps_taken = folder.steps_taken.get();
        }

        if steps_taken <= step {
            return;
        }
    }

    panic!("`clean_up_ended_save` never succeeded");
}

#[test]
fn a_whole_temporary_file_of_the_note_or_of_a_copy_is_removed() {
    let folder = ended_before_the_log();
    let note = folder.contents(&renamed_note(SAVE)).unwrap();
    let note_file = temporary(NOTE, SAVE, "new");
    let copy_file = temporary(&copy_of(CARS), SAVE, "new");
    folder.set(&note_file, Some(&note));
    folder.set(&copy_file, Some("old cars"));

    let result = clean_up(&folder);

    assert_clean(&folder, &result, "the note and a copy");
    assert_eq!(folder.contents(&note_file), None);
    assert_eq!(folder.contents(&copy_file), None);
}
