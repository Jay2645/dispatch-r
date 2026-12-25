//! Each test changes files in a pretend folder. A test can make any step that
//! changes a file fail, or make reads fail. A test can also have another
//! program write a file between any two steps. The expected results come from
//! section 2 of `docs/architecture/0007-saving-changes-to-a-layout.md`.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dispatchrr_layout_save::{FileChange, FileFingerprint, FileSteps, Outcome};

const NAME: &str = "cars.xml";
const NEW_FILE: &str = "cars.xml.new";
const KEPT_FILE: &str = "cars.xml.kept";
/// The number of steps that a change tries before it starts to put the old file
/// back. The crate has the same number.
const TRIES: usize = 6;
/// More steps than any change takes.
const EVERY_STEP: usize = 30;
/// The number of waits until the pretend share answers correctly. A real share
/// can answer for a second that a new name is missing. A real share can also
/// refuse for a while to read a file that has two names.
const LATE_ANSWERS: usize = 2;

/// A hard link gives one file a second name.
type File = Rc<RefCell<String>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Fault {
    BeforeTheStep,
    AfterTheStep,
    /// The file gets its new name and also keeps its old name.
    HalfwayThroughAMove,
}

const FAULTS: [Fault; 3] = [
    Fault::BeforeTheStep,
    Fault::AfterTheStep,
    Fault::HalfwayThroughAMove,
];

/// A write that another program makes just before a step.
#[derive(Debug, Clone, Copy)]
enum Write {
    /// The program writes to a file that it opened before the change started.
    IntoTheOpenFile(&'static str),
    /// The program creates a new file under the real name.
    AtTheName,
    /// The program writes to a file that it opened before the change started,
    /// and it removes the file under the real name.
    IntoTheOpenFileAndRemoveTheName,
}

#[derive(Default)]
struct Folder {
    files: RefCell<BTreeMap<PathBuf, File>>,
    can_exchange: bool,
    steps_taken: Cell<usize>,
    fails: Option<(std::ops::Range<usize>, Fault)>,
    /// One more step that goes wrong, in its own way.
    also_fails: Option<(usize, Fault)>,
    /// The share does not answer a read from the first number of steps on. It
    /// answers again after the second number of waits.
    unreadable_from: Option<(usize, usize)>,
    write: Option<(usize, Write)>,
    open_file: Option<File>,
    was_missing: Cell<bool>,
    read_while_missing: Cell<bool>,
    waits: Cell<usize>,
    missing_until: RefCell<BTreeMap<PathBuf, usize>>,
    unreadable_until: Cell<usize>,
}

impl Folder {
    fn new(files: &[(&str, &str)], can_exchange: bool) -> Self {
        let files: BTreeMap<_, _> = files
            .iter()
            .map(|(name, contents)| (PathBuf::from(name), file(contents)))
            .collect();

        Self {
            open_file: files.get(Path::new(NAME)).cloned(),
            files: RefCell::new(files),
            can_exchange,
            ..Self::default()
        }
    }

    fn contents(&self, name: &str) -> Option<String> {
        let files = self.files.borrow();
        files.get(Path::new(name)).map(|file| file.borrow().clone())
    }

    /// Returns true if any file in the folder has these contents.
    fn holds(&self, contents: &str) -> bool {
        let files = self.files.borrow();
        files.values().any(|file| *file.borrow() == contents)
    }

    fn step(&self, act: impl FnOnce(Option<Fault>) -> bool) -> Result<bool, &'static str> {
        let number = self.steps_taken.get();
        self.steps_taken.set(number + 1);
        self.let_the_other_program_write(number);

        let fault = self
            .fails
            .as_ref()
            .filter(|(steps, _)| steps.contains(&number))
            .map(|(_, fault)| *fault);
        let fault = self
            .also_fails
            .filter(|(at, _)| *at == number)
            .map_or(fault, |(_, fault)| Some(fault));

        if fault == Some(Fault::BeforeTheStep) {
            return Err("refused");
        }

        let result = act(fault);

        if !self.files.borrow().contains_key(Path::new(NAME)) {
            self.was_missing.set(true);
        }

        match fault {
            Some(_) => Err("no answer"),
            None => Ok(result),
        }
    }

    fn let_the_other_program_write(&self, number: usize) {
        match (&self.write, &self.open_file) {
            (Some((at, Write::IntoTheOpenFile(contents))), Some(open)) if *at == number => {
                open.replace((*contents).to_owned());
            }
            (Some((at, Write::AtTheName)), _) if *at == number => {
                let mut files = self.files.borrow_mut();
                files.insert(PathBuf::from(NAME), file("theirs"));
            }
            (Some((at, Write::IntoTheOpenFileAndRemoveTheName)), Some(open)) if *at == number => {
                open.replace("theirs".to_owned());
                self.files.borrow_mut().remove(Path::new(NAME));
            }
            _ => {}
        }
    }

    fn rename(&self, from: &Path, to: &Path, fault: Option<Fault>) -> bool {
        let mut files = self.files.borrow_mut();
        let file = existing_file(&files, from);
        assert!(!files.contains_key(to), "a move replaced {}", to.display());
        files.insert(to.to_owned(), file);

        if fault == Some(Fault::HalfwayThroughAMove) {
            let waits = self.waits.get();
            self.unreadable_until.set(waits + LATE_ANSWERS);
            return true;
        }

        files.remove(from);

        true
    }

    /// Moves a file, and refuses if a file already has the new name. A hard
    /// link can fail halfway, so only that way of moving can leave two names.
    fn rename_to_free_name(
        &self,
        from: &Path,
        to: &Path,
        can_fail_halfway: bool,
    ) -> Result<(), &'static str> {
        let in_use = Cell::new(false);
        self.step(|fault| {
            in_use.set(self.files.borrow().contains_key(to));
            !in_use.get() && self.rename(from, to, fault.filter(|_| can_fail_halfway))
        })?;

        if in_use.get() {
            return Err("the name is in use");
        }

        Ok(())
    }
}

impl FileSteps for Folder {
    type Error = &'static str;

    fn read(&self, name: &Path) -> Result<Option<Vec<u8>>, Self::Error> {
        let files = self.files.borrow();

        let waits = self.waits.get();

        if !files.contains_key(Path::new(NAME)) {
            self.read_while_missing.set(true);
        }

        let is_silent = |(from, until)| self.steps_taken.get() >= from && waits < until;

        if self.unreadable_from.is_some_and(is_silent) {
            return Err("no answer");
        }

        if name == Path::new(NAME) && waits < self.unreadable_until.get() {
            return Err("cannot be read yet");
        }

        let mut missing_until = self.missing_until.borrow_mut();

        if missing_until.get(name).is_some_and(|until| waits < *until) {
            return Ok(None);
        }

        let Some(file) = files.get(name) else {
            missing_until.insert(name.to_owned(), waits + LATE_ANSWERS);
            return Ok(None);
        };

        Ok(Some(file.borrow().clone().into()))
    }

    fn exchange(&self, one: &Path, other: &Path) -> Result<bool, Self::Error> {
        self.step(|_| {
            if !self.can_exchange {
                return false;
            }

            let mut files = self.files.borrow_mut();
            let first = existing_file(&files, one);
            let second = existing_file(&files, other);
            files.insert(one.to_owned(), second);
            files.insert(other.to_owned(), first);
            true
        })
    }

    fn move_aside(&self, from: &Path, to: &Path) -> Result<(), Self::Error> {
        // After an ordinary rename, the old name is gone.
        self.rename_to_free_name(from, to, false)
    }

    fn put_at_free_name(&self, from: &Path, to: &Path) -> Result<(), Self::Error> {
        self.rename_to_free_name(from, to, true)
    }

    fn remove(&self, name: &Path) -> Result<(), Self::Error> {
        self.step(|_| self.files.borrow_mut().remove(name).is_some())
            .map(drop)
    }

    fn wait(&self) {
        self.waits.set(self.waits.get() + 1);
    }
}

fn existing_file(files: &BTreeMap<PathBuf, File>, name: &Path) -> File {
    assert!(files.contains_key(name), "{} is missing", name.display());
    files.get(name).cloned().unwrap_or_default()
}

fn file(contents: &str) -> File {
    Rc::new(RefCell::new(contents.to_owned()))
}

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
