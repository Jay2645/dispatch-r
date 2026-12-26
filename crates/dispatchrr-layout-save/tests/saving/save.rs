//! Each test saves four files of a pretend layout as one change. The expected
//! results come from sections 1 to 3 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentIdMaker;
use dispatchrr_layout_save::{
    FailureReason, FileFingerprint, OldFile, Outcome, SaveFailure, SaveJob, SaveNote, SaveStep,
    UsedPath, save,
};

use crate::folder::{FAULTS, Fault, Folder, NAME, Write};

pub type SaveResult = Result<Vec<(PathBuf, &'static str)>, SaveFailure<&'static str>>;

/// Each entry holds a file's name, old contents, and new contents.
pub type Files = [(&'static str, Option<&'static str>, Option<&'static str>); 4];

pub const ENGINES: &str = "engines.xml";
pub const TRAINS: &str = "trains.xml";
pub const LOG: &str = "extras/log.json";
pub const NOTE: &str = "extras/saving/note.json";
/// The old and new contents of each file, in the order of the save.
pub const FILES: Files = [
    (NAME, Some("old cars"), Some("new cars")),
    (TRAINS, None, Some("new trains")),
    (ENGINES, Some("old engines"), None),
    (LOG, Some("old log"), Some("new log")),
];

pub fn layout(can_exchange: bool) -> Folder {
    layout_with_target(NAME, can_exchange)
}

pub fn layout_with_target(target: &str, can_exchange: bool) -> Folder {
    folder_before(&FILES, target, can_exchange)
}

/// Returns a folder that holds the old contents of the files.
pub fn folder_before(files: &Files, target: &str, can_exchange: bool) -> Folder {
    let files: Vec<_> = files
        .iter()
        .filter_map(|(name, old, _)| Some((*name, (*old)?)))
        .collect();
    Folder::with_target(target, &files, can_exchange)
}

pub fn job() -> SaveJob {
    let steps = FILES.iter().map(|(name, old, new)| SaveStep {
        path: name.into(),
        old: old.map(|old| OldFile {
            fingerprint: FileFingerprint::of(old.as_bytes()),
            copy: backup(name),
            is_kept: *name != LOG,
        }),
        new: new.map(|new| new.as_bytes().to_vec()),
    });

    SaveJob {
        id: PermanentIdMaker::new(7).make(1_000_000).unwrap(),
        used: Vec::new(),
        steps: steps.collect(),
        changes: serde_json::json!(["move a car"]),
    }
}

pub fn backup(name: &str) -> PathBuf {
    Path::new("extras/backups").join(Path::new(name).file_name().unwrap())
}

pub fn run(folder: &Folder) -> SaveResult {
    let result = save(folder, Path::new(NOTE), &job());

    if result.is_ok() {
        folder.assert_every_move_is_flushed("a finished save");
    }

    result
}

/// Returns the names of the files that a save has to clean up.
pub fn temporary_names(folder: &Folder) -> BTreeSet<PathBuf> {
    let is_clean = |name: &String| {
        let name = Path::new(name);
        FILES
            .iter()
            .any(|(file, ..)| name == Path::new(file) || name == backup(file))
    };
    let names = folder.names().into_iter().filter(|name| !is_clean(name));
    names.map(PathBuf::from).collect()
}

pub fn paths(left: &[(PathBuf, &'static str)]) -> BTreeSet<PathBuf> {
    left.iter().map(|(path, _)| path.clone()).collect()
}

/// Returns the temporary names of the home program's old files.
pub fn kept_files(folder: &Folder) -> BTreeSet<PathBuf> {
    let names = temporary_names(folder).into_iter();
    names
        .filter(|name| {
            let name = name.to_str().unwrap();
            let contents = folder.contents(name);
            (name.starts_with(NAME) && contents.as_deref() == Some("old cars"))
                || (name.starts_with(ENGINES) && contents.as_deref() == Some("old engines"))
        })
        .collect()
}

pub fn assert_all_new(folder: &Folder, case: &str) {
    for (name, _, new) in FILES {
        assert_eq!(folder.contents(name).as_deref(), new, "{name}: {case}");
    }
}

pub fn assert_all_old(folder: &Folder, case: &str) {
    for (name, old, _) in FILES {
        assert_eq!(folder.contents(name).as_deref(), old, "{name}: {case}");
    }
}

pub fn assert_note_lists_every_file(folder: &Folder, case: &str) {
    let text = folder.contents(NOTE).unwrap_or_else(|| panic!("{case}"));
    let note: SaveNote = serde_json::from_str(&text).unwrap();
    let fingerprint = |text: Option<&str>| text.map(|text| FileFingerprint::of(text.as_bytes()));

    assert_eq!(note.files.len(), FILES.len(), "{case}");
    assert_eq!(note.changes, job().changes, "{case}");

    for (file, (name, old, new)) in note.files.iter().zip(FILES) {
        assert_eq!(file.change.name, Path::new(name), "{case}");
        assert_eq!(file.change.old, fingerprint(old), "{case}");
        assert_eq!(file.change.new, fingerprint(new), "{case}");
        assert_eq!(file.copy, old.map(|_| backup(name)), "{case}");
    }
}

/// Checks what must be true after every save. A save with failed steps must
/// pass this check too.
fn assert_nothing_is_lost(folder: &Folder, result: &SaveResult, case: &str) {
    for (_, old, _) in FILES {
        assert!(old.is_none_or(|old| folder.holds(old)), "{old:?}: {case}");
    }

    match result {
        Ok(left) => {
            assert_all_new(folder, case);
            let kept = kept_files(folder);

            for name in [NAME, ENGINES] {
                let is_kept = kept
                    .iter()
                    .any(|file| file.to_str().unwrap().starts_with(name));
                assert!(is_kept, "the old {name} is gone: {case}");
            }

            let allowed = &paths(left) | &kept;
            assert!(temporary_names(folder).is_subset(&allowed), "{case}");
        }
        Err(failure) => assert_failure_is_honest(folder, failure, case),
    }
}

fn assert_failure_is_honest(folder: &Folder, failure: &SaveFailure<&'static str>, case: &str) {
    let Some(finished) = failure.stopped_after else {
        assert_all_old(folder, case);
        let left = paths(&failure.left_behind);
        assert!(temporary_names(folder).is_subset(&left), "{case}");
        return;
    };

    assert_note_lists_every_file(folder, case);

    for (name, _, new) in &FILES[..finished] {
        assert_eq!(folder.contents(name).as_deref(), *new, "{name}: {case}");
    }
}

/// Returns the number of steps that a save takes if nothing goes wrong.
pub fn step_count(can_exchange: bool) -> usize {
    let folder = layout(can_exchange);
    run(&folder).unwrap();
    assert_all_new(&folder, "nothing goes wrong");
    folder.steps_taken.get()
}

fn at_every_step(run_case: impl Fn(bool, usize)) {
    for can_exchange in [true, false] {
        for step in 0..step_count(can_exchange) {
            run_case(can_exchange, step);
        }
    }
}

#[test]
fn a_save_replaces_creates_and_removes_files() {
    for can_exchange in [true, false] {
        let folder = layout(can_exchange);

        assert_eq!(run(&folder).unwrap(), []);

        assert_all_new(&folder, "");

        for name in [NAME, ENGINES, LOG] {
            let old = FILES.iter().find(|file| file.0 == name).unwrap().1;
            let copy = folder.contents(backup(name).to_str().unwrap());
            assert_eq!(copy.as_deref(), old);
        }

        // The only temporary files left are the home program's old files.
        assert_eq!(kept_files(&folder).len(), 2);
        assert_eq!(temporary_names(&folder), kept_files(&folder));
    }
}

#[test]
fn a_temporary_name_starts_with_the_files_name_and_tells_old_from_new() {
    let folder = layout(true);
    run(&folder).unwrap();
    let id = job().id;

    let expected = [NAME, ENGINES].map(|name| format!("{name}.{id}.dispatch-r-old").into());
    assert_eq!(temporary_names(&folder), expected.into());

    let log = folder.log.borrow();
    let new_file = format!("write {NAME}.{id}.dispatch-r-new");
    assert!(log.contains(&new_file));
}

#[test]
fn one_failed_step_does_not_stop_a_save() {
    for fault in FAULTS {
        at_every_step(|can_exchange, step| {
            let mut folder = layout(can_exchange);
            folder.fails = Some((step..step + 1, fault));
            let case = format!("{fault:?} at {step}, {can_exchange}");

            let result = run(&folder);

            assert!(result.is_ok(), "{case}: {result:?}");
            assert_nothing_is_lost(&folder, &result, &case);
        });
    }
}

#[test]
fn nothing_is_lost_if_steps_keep_failing() {
    // Some of these failures end early enough for the save to clean up. Others
    // last to the end of the save.
    for length in [6, 7, 12, 13, 20, usize::MAX / 2] {
        for fault in FAULTS {
            at_every_step(|can_exchange, step| {
                let mut folder = layout(can_exchange);
                folder.fails = Some((step..step + length, fault));

                let result = run(&folder);

                let case = format!("{fault:?} at {step} for {length}, {can_exchange}");
                assert_nothing_is_lost(&folder, &result, &case);
            });
        }
    }
}

#[test]
fn a_save_that_fails_before_it_moves_a_file_cleans_up() {
    for can_exchange in [true, false] {
        let mut folder = layout(can_exchange);
        // The note and the temporary files take five steps. Each of the six
        // tries to write the first copy then takes two steps.
        folder.fails = Some((5..17, Fault::BeforeTheStep));

        let failure = run(&folder).unwrap_err();

        assert!(matches!(failure.reason, FailureReason::NotWritten(..)));
        assert_eq!(failure.stopped_after, None);
        assert_eq!(failure.left_behind, []);
        assert_eq!(temporary_names(&folder), BTreeSet::new());
        assert_all_old(&folder, "");
    }
}

#[test]
fn a_save_that_fails_while_it_moves_the_first_file_keeps_everything() {
    for can_exchange in [true, false] {
        let mut folder = layout(can_exchange);
        // The note and the temporary files take five steps, and the first copy
        // takes two. Every try to change the first file then fails.
        folder.fails = Some((7..13, Fault::BeforeTheStep));

        let failure = run(&folder).unwrap_err();

        assert!(matches!(
            failure.reason,
            FailureReason::NotInPlace(name, Outcome::GaveUp("refused")) if name == Path::new(NAME)
        ));
        assert_eq!(failure.stopped_after, Some(0));
        assert_note_lists_every_file(&folder, "");
        assert_all_old(&folder, "");
    }
}

#[test]
fn an_old_file_is_never_lost_on_a_share_that_stays_wrong() {
    at_every_step(|can_exchange, step| {
        for fault in FAULTS {
            let mut folder = layout(can_exchange);
            folder.late_old_names = Some(1000);
            folder.fails = Some((step..step + 1, fault));

            let result = run(&folder);

            let case = format!("{fault:?} at {step}, {can_exchange}");
            assert!(folder.still_has_the_first_file(), "{case}: {result:?}");
        }

        let mut folder = layout(can_exchange);
        folder.late_old_names = Some(1000);
        folder.write = Some((step, Write::AtTheName));

        let result = run(&folder);

        let case = format!("another program saves at {step}, {can_exchange}");
        assert!(folder.still_has_the_first_file(), "{case}: {result:?}");
    });
}

#[test]
fn nothing_is_lost_if_the_files_cannot_be_read_from_some_step_on() {
    at_every_step(|can_exchange, step| {
        let mut folder = layout(can_exchange);
        folder.unreadable_from = Some((step, usize::MAX));

        let result = run(&folder);

        let case = format!("unreadable at {step}, {can_exchange}");
        assert_nothing_is_lost(&folder, &result, &case);
    });
}

#[test]
fn another_programs_work_is_never_lost() {
    let writes = [
        (NAME, Write::IntoTheOpenFile("theirs")),
        (NAME, Write::AtTheName),
        (NAME, Write::RemoveTheName),
        (ENGINES, Write::IntoTheOpenFile("theirs")),
        (ENGINES, Write::AtTheName),
        (ENGINES, Write::RemoveTheName),
        (TRAINS, Write::AtTheName),
        (TRAINS, Write::RemoveTheName),
    ];

    for (target, write) in writes {
        at_every_step(|can_exchange, step| {
            let mut folder = layout_with_target(target, can_exchange);
            folder.write = Some((step, write));

            let result = run(&folder);

            assert!(folder.steps_taken.get() > step);
            let case = format!("{write:?} to {target} at {step}, {can_exchange}");
            assert_their_work_is_safe(&folder, &result, target, write, &case);
        });
    }
}

fn assert_their_work_is_safe(
    folder: &Folder,
    result: &SaveResult,
    target: &str,
    write: Write,
    case: &str,
) {
    if !matches!(write, Write::RemoveTheName) {
        assert!(folder.holds("theirs"), "{case}");
        // A home program's old file stays, even if no one has read it yet.
        assert!(folder.still_has_the_first_file(), "{case}");
    }

    let Err(failure) = result else {
        // The save reads every file one last time just before it removes the
        // note. It cannot see a write that comes after that read.
        let wrote_after_the_save = folder.write.unwrap().0 + 1 == folder.steps_taken.get();

        if !wrote_after_the_save {
            assert_all_new(folder, case);
        }

        return;
    };

    if failure.stopped_after.is_some() {
        assert_note_lists_every_file(folder, case);
        return;
    }

    assert_eq!(temporary_names(folder), BTreeSet::new(), "{case}");

    for (name, old, _) in FILES.iter().filter(|(name, ..)| *name != target) {
        assert_eq!(folder.contents(name).as_deref(), *old, "{name}: {case}");
    }
}

#[test]
fn another_programs_change_just_before_a_step_stops_the_save() {
    for can_exchange in [true, false] {
        let mut folder = layout(can_exchange);
        folder.write = Some((0, Write::AtTheName));

        let failure = run(&folder).unwrap_err();

        assert!(matches!(
            failure.reason,
            FailureReason::Check(check) if check.changed == [Path::new(NAME)]
        ));
        assert_eq!(failure.stopped_after, None);
        assert_eq!(folder.contents(NAME).unwrap(), "theirs");
        assert_eq!(folder.contents(backup(NAME).to_str().unwrap()), None);
    }
}

#[test]
fn a_file_that_changes_after_its_step_stops_the_save() {
    for can_exchange in [true, false] {
        let steps = step_count(can_exchange);
        let mut folder = layout(can_exchange);
        // The last step removes the note. The step before that removes the old
        // change log.
        folder.write = Some((steps - 2, Write::AtTheName));

        let failure = run(&folder).unwrap_err();

        assert!(matches!(
            failure.reason,
            FailureReason::Check(check) if check.changed == [Path::new(NAME)]
        ));
        assert_eq!(failure.stopped_after, Some(FILES.len()));
        assert_note_lists_every_file(&folder, "");
    }
}

#[test]
fn a_file_that_is_missing_or_incomplete_for_a_moment_does_not_stop_the_save() {
    let mut folder = layout(true);
    folder.missing_until.borrow_mut().insert(NAME.into(), 3);
    run(&folder).unwrap();
    assert_all_new(&folder, "missing");

    folder = layout(true);
    folder.incomplete_until = 3;
    run(&folder).unwrap();
    assert_all_new(&folder, "incomplete");

    folder = layout(true);
    folder.unreadable_from = Some((0, 3));
    run(&folder).unwrap();
    assert_all_new(&folder, "unreadable");
}

#[test]
fn a_new_file_that_goes_missing_for_a_moment_does_not_stop_the_save() {
    for can_exchange in [true, false] {
        for name in [NAME, LOG] {
            let folder = layout(can_exchange);
            let new_file = format!("{name}.{}.dispatch-r-new", job().id);
            folder.goes_missing.replace(Some((new_file.into(), 0, 3)));

            let result = run(&folder);

            let case = format!("{name}, {can_exchange}");
            assert!(result.is_ok(), "{case}: {result:?}");
            assert_nothing_is_lost(&folder, &result, &case);
        }
    }
}

#[test]
fn a_file_that_stays_missing_or_unreadable_stops_the_save_before_it_starts() {
    let mut folder = layout(true);
    folder
        .missing_until
        .borrow_mut()
        .insert(NAME.into(), usize::MAX);
    let failure = run(&folder).unwrap_err();
    assert!(matches!(
        failure.reason,
        FailureReason::Check(check) if check.changed == [Path::new(NAME)]
    ));
    assert_eq!(folder.steps_taken.get(), 0);
    assert!(
        folder.waits.get() >= 4,
        "the save kept checking for a few seconds"
    );

    folder = layout(true);
    folder.unreadable_from = Some((0, usize::MAX));
    let failure = run(&folder).unwrap_err();
    assert!(matches!(
        failure.reason,
        // The list has every old file and the new file that has to be missing.
        FailureReason::Check(check) if check.unreadable.len() == 3 + 1
    ));
    assert_eq!(folder.steps_taken.get(), 0);
}

#[test]
fn a_used_file_that_changed_stops_the_save_before_it_starts() {
    let folder = layout(true);
    let mut job = job();
    let settings = FileFingerprint::of(b"settings");
    job.used = vec![UsedPath::File("settings.xml".into(), Some(settings))];

    let failure = save(&folder, Path::new(NOTE), &job).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::Check(check) if check.changed == [Path::new("settings.xml")]
    ));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(folder.steps_taken.get(), 0);
}

#[test]
fn a_changed_file_that_is_also_a_used_file_is_listed_once() {
    let folder = Folder::new(
        &[(NAME, "theirs"), (ENGINES, "old engines"), (LOG, "old log")],
        true,
    );
    let mut job = job();
    let read_before = FileFingerprint::of(b"old cars");
    job.used = vec![UsedPath::File(NAME.into(), Some(read_before))];

    let failure = save(&folder, Path::new(NOTE), &job).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::Check(check) if check.changed == [Path::new(NAME)]
    ));
}

#[test]
fn a_new_name_in_a_used_folder_stops_the_save_unless_the_name_is_temporary() {
    let leftovers = [
        "cars.xml.2222222222222.dispatch-r-old",
        "cars.xml.2222222222222.dispatch-r-new",
        "cars.xml.2222222222222.dispatch-r-removed",
    ];

    for (new_name, is_saved) in [
        (leftovers[0], true),
        (leftovers[1], true),
        (leftovers[2], true),
        ("cars.xml.bak", false),
    ] {
        let files = [
            (NAME, "old cars"),
            (ENGINES, "old engines"),
            (LOG, "old log"),
            (new_name, "older"),
        ];
        let folder = Folder::new(&files, true);
        let mut job = job();
        // Dispatch-R saw one of the leftover files when it read the folder.
        let names = [NAME, ENGINES, leftovers[0]].map(PathBuf::from);
        job.used = vec![UsedPath::Folder("".into(), Some(names.into()))];

        let result = save(&folder, Path::new(NOTE), &job);

        assert_eq!(result.is_ok(), is_saved, "{new_name}");
        assert_eq!(folder.steps_taken.get() > 0, is_saved, "{new_name}");
        assert_eq!(folder.contents(new_name).unwrap(), "older");
    }
}

#[test]
fn nothing_changes_if_an_earlier_save_left_its_note() {
    let files = [
        // The stopped save had already changed this file.
        (NAME, "new cars"),
        (ENGINES, "old engines"),
        (LOG, "old log"),
        (NOTE, "an earlier note"),
    ];
    let folder = Folder::new(&files, true);

    let failure = run(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::EarlierSaveUnfinished
    ));
    assert_eq!(failure.stopped_after, None);
    assert_eq!(folder.steps_taken.get(), 0);
    assert_eq!(folder.contents(NOTE).unwrap(), "an earlier note");
}

#[test]
fn a_note_that_appears_late_is_not_removed() {
    let mut folder = Folder::with_target(NOTE, &layout_files(), true);
    folder.write = Some((1, Write::AtTheName));

    let failure = run(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::NotInPlace(name, Outcome::ChangedByAnotherProgram)
            if name == Path::new(NOTE)
    ));
    assert_eq!(folder.contents(NOTE).unwrap(), "theirs");
    assert_eq!(temporary_names(&folder), [PathBuf::from(NOTE)].into());
}

fn layout_files() -> [(&'static str, &'static str); 3] {
    [
        (NAME, "old cars"),
        (ENGINES, "old engines"),
        (LOG, "old log"),
    ]
}

#[test]
fn the_note_and_every_new_file_are_written_before_the_first_file_changes() {
    let folder = layout(false);
    run(&folder).unwrap();

    let log = folder.log.borrow();
    let find = |start: &str| log.iter().position(|line| line.starts_with(start)).unwrap();
    let first_change = find("move cars.xml to");
    let note = log.iter().position(|line| line.ends_with(NOTE)).unwrap();

    assert!(note < find("write cars.xml."));

    for name in [NAME, TRAINS, LOG] {
        assert!(find(&format!("write {name}.")) < first_change);
    }
}

#[test]
fn the_last_step_starts_after_every_earlier_file_was_read_back() {
    for can_exchange in [true, false] {
        let folder = layout(can_exchange);
        run(&folder).unwrap();

        let log = folder.log.borrow();
        let find = |start: &str| log.iter().position(|line| line.starts_with(start)).unwrap();
        let last_step = find("write extras/backups/log.json.");

        assert!(find("read cars.xml: new cars") < last_step);
        assert!(find("read trains.xml: new trains") < last_step);

        let engines_moved = find("move engines.xml to");
        let kept = log
            .iter()
            .rposition(|line| line.starts_with("read engines.xml."));
        assert!(engines_moved < kept.unwrap() && kept.unwrap() < last_step);
    }
}

#[test]
fn a_note_that_cannot_be_removed_does_not_undo_the_save() {
    let steps = step_count(true);
    let mut folder = layout(true);
    folder.fails = Some((steps - 1..usize::MAX, Fault::BeforeTheStep));

    assert_eq!(run(&folder).unwrap(), [(NOTE.into(), "refused")]);
    assert_all_new(&folder, "");
}

#[test]
fn an_old_file_that_cannot_be_moved_is_reported() {
    let mut folder = layout(true);
    // The save takes seven steps to write the note, write the temporary files,
    // and copy the first old file. The save then swaps the first old file and
    // the first new file. The old file then cannot get its `.dispatch-r-old`
    // name.
    folder.fails = Some((8..8 + 6, Fault::BeforeTheStep));

    let left = run(&folder).unwrap();

    let new_file = format!("{NAME}.{}.dispatch-r-new", job().id);
    assert_eq!(left, [(new_file.clone().into(), "refused")]);
    assert_eq!(folder.contents(&new_file).unwrap(), "old cars");
    assert_all_new(&folder, "");
}

#[test]
fn another_programs_write_to_an_old_file_is_found_if_a_spare_name_stays() {
    let mut folder = layout(false);
    // Steps are counted from zero. Step 7 is the first step that changes the
    // first file. The swap in that step does not work. Step 8 moves the old
    // file aside. Step 9 leaves the new file with two names. The save then
    // cannot remove the temporary name of the new file.
    folder.also_fails = Some((9, Fault::HalfwayThroughAMove));
    folder.fails = Some((10..usize::MAX, Fault::BeforeTheStep));
    folder.write = Some((11, Write::IntoTheOpenFile("theirs")));

    let failure = run(&folder).unwrap_err();

    assert!(matches!(
        failure.reason,
        FailureReason::NotInPlace(name, Outcome::ChangedFileNotReturned("refused"))
            if name == Path::new(NAME)
    ));
    assert_eq!(failure.stopped_after, Some(0));
    assert!(folder.holds("theirs"));
    assert_note_lists_every_file(&folder, "");
}

#[test]
fn the_note_can_be_read_back() {
    let mut folder = layout(true);
    folder.fails = Some((8..usize::MAX, Fault::BeforeTheStep));
    folder.also_fails = Some((9, Fault::BeforeTheStep));

    let failure = run(&folder).unwrap_err();

    assert_eq!(failure.stopped_after, Some(1));
    assert_note_lists_every_file(&folder, "");
    let note: serde_json::Value = serde_json::from_str(&folder.contents(NOTE).unwrap()).unwrap();
    // `printf 'old cars' | sha256sum` prints this hash.
    assert_eq!(
        note["files"][0]["old"],
        "0460624f02e98dcd9fbf9bc65b2cc85bd87bd65333e6d2e989032784e5c9f89e"
    );
}
