//! A pretend folder for the tests. A test can choose a step that changes a file
//! and make that step fail. A test can also make reads fail. A test can have
//! another program write a file between any two steps.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dispatchrr_layout_save::FileSteps;

/// Each test of one file changes this file. In a test of a save, the save
/// changes this file first.
pub const NAME: &str = "cars.xml";
/// The number of waits until the pretend share answers correctly. A real share
/// can answer for a second that a new name is missing. A real share can also
/// refuse for a while to read a file that has two names.
const LATE_ANSWERS: usize = 2;

/// A hard link gives one file a second name.
pub type File = Rc<RefCell<String>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    BeforeTheStep,
    AfterTheStep,
    /// If the step moves a file, the file ends up with the old name and the new
    /// name. If the step writes a file, only half of the file is written.
    HalfwayThroughAMove,
}

pub const FAULTS: [Fault; 3] = [
    Fault::BeforeTheStep,
    Fault::AfterTheStep,
    Fault::HalfwayThroughAMove,
];

/// A write that another program makes just before a step.
#[derive(Debug, Clone, Copy)]
pub enum Write {
    /// The program writes to a file that it opened before the change started.
    IntoTheOpenFile(&'static str),
    /// The program creates a new file under the real name.
    AtTheName,
    /// The program writes to a file that it opened before the change started,
    /// and it removes the file under the real name.
    IntoTheOpenFileAndRemoveTheName,
    /// The program removes the file under the real name.
    RemoveTheName,
}

#[derive(Default)]
pub struct Folder {
    /// The file that the other program writes to or removes.
    target: PathBuf,
    files: RefCell<BTreeMap<PathBuf, File>>,
    can_exchange: bool,
    pub steps_taken: Cell<usize>,
    pub fails: Option<(std::ops::Range<usize>, Fault)>,
    /// One more step that goes wrong, in its own way.
    pub also_fails: Option<(usize, Fault)>,
    /// The first number is a step. From that step on, the share does not answer
    /// a read. The share answers again after the second number of waits.
    pub unreadable_from: Option<(usize, usize)>,
    pub write: Option<(usize, Write)>,
    open_file: Option<File>,
    they_replaced_it: Cell<bool>,
    pub was_missing: Cell<bool>,
    pub read_while_missing: Cell<bool>,
    pub waits: Cell<usize>,
    pub missing_until: RefCell<BTreeMap<PathBuf, usize>>,
    /// The parts are a file, a step, and a count of waits. Once the step is
    /// reached, the next read of the file finds nothing. The share finds the
    /// file again after that many waits.
    pub goes_missing: RefCell<Option<(PathBuf, usize, usize)>>,
    /// The number of waits for which the share reports an old file's name as
    /// missing, after the share once found no file there.
    pub late_old_names: Option<usize>,
    unreadable_until: Cell<usize>,
    /// A path and a range of waits. During those waits, the share gives no
    /// answer about that path.
    pub silent: Option<(PathBuf, std::ops::Range<usize>)>,
    /// The share refuses to remove these files.
    pub stuck: BTreeSet<PathBuf>,
    /// Another program is still writing the target file. The file is complete
    /// after this number of waits.
    pub incomplete_until: usize,
    /// The program stops after this step, so it flushes nothing from then on.
    stops_after: Option<usize>,
    /// The number of flushes that fail before the next flush works.
    pub failed_flushes: Cell<usize>,
    /// The number of times that writing a file again fails before it works.
    pub failed_writes_again: Cell<usize>,
    /// The folders in which a file moved, but the move was not flushed to the
    /// disk.
    unflushed: RefCell<BTreeSet<PathBuf>>,
    /// This list holds each file that was written but not yet flushed to the
    /// disk.
    unwritten: RefCell<BTreeSet<PathBuf>>,
    /// Every read and every step, in order.
    pub log: RefCell<Vec<String>>,
}

impl Folder {
    pub fn new(files: &[(&str, &str)], can_exchange: bool) -> Self {
        Self::with_target(NAME, files, can_exchange)
    }

    pub fn with_target(target: &str, files: &[(&str, &str)], can_exchange: bool) -> Self {
        let files: BTreeMap<_, _> = files
            .iter()
            .map(|(name, contents)| (PathBuf::from(name), file(contents)))
            .collect();

        Self {
            open_file: files.get(Path::new(target)).cloned(),
            target: target.into(),
            files: RefCell::new(files),
            can_exchange,
            ..Self::default()
        }
    }

    pub fn contents(&self, name: &str) -> Option<String> {
        let files = self.files.borrow();
        files.get(Path::new(name)).map(|file| file.borrow().clone())
    }

    /// Changes a file after a save or a recovery has ended. `None` removes the
    /// file. The share reports the change at once.
    pub fn set(&self, name: &str, contents: Option<&str>) {
        self.missing_until.borrow_mut().remove(Path::new(name));
        let mut files = self.files.borrow_mut();

        match contents {
            Some(contents) => files.insert(name.into(), file(contents)),
            None => files.remove(Path::new(name)),
        };
    }

    /// Resets the folder for the next run after a crash. The step count starts
    /// again at zero. Every step works again.
    pub fn restart(&mut self) {
        self.fails = None;
        self.also_fails = None;
        self.stops_after = None;
        self.write = None;
        self.steps_taken.set(0);
        self.log.borrow_mut().clear();

        // A late answer that is still due stays due for as many waits.
        let waits = self.waits.replace(0);
        let unreadable_until = self.unreadable_until.get().saturating_sub(waits);
        self.unreadable_until.set(unreadable_until);
        self.missing_until.borrow_mut().retain(|_, until| {
            *until = until.saturating_sub(waits);
            *until > 0
        });
    }

    /// Sets up the folder to act as if the program stops at `step`. Every later
    /// step fails. At `step`, the pretend share fails in the way that `fault`
    /// names.
    pub fn stop_at(&mut self, step: usize, fault: Fault) {
        self.fails = Some((step + 1..usize::MAX, Fault::BeforeTheStep));
        self.also_fails = Some((step, fault));
        self.stops_after = Some(step);
    }

    /// Returns the name and contents of every file in the folder.
    pub fn all_contents(&self) -> BTreeMap<PathBuf, String> {
        let files = self.files.borrow();
        let contents = files.iter();
        contents
            .map(|(name, file)| (name.clone(), file.borrow().clone()))
            .collect()
    }

    pub fn names(&self) -> Vec<String> {
        let files = self.files.borrow();
        files
            .keys()
            .map(|name| name.display().to_string())
            .collect()
    }

    /// Returns true if any file in the folder has these contents.
    pub fn holds(&self, contents: &str) -> bool {
        let files = self.files.borrow();
        files.values().any(|file| *file.borrow() == contents)
    }

    /// A finished save, write, or recovery must have flushed every move.
    pub fn assert_every_move_is_flushed(&self, case: &str) {
        let unflushed = self.unflushed.borrow();
        assert!(unflushed.is_empty(), "{unflushed:?}: {case}");
    }

    /// A step that gives no answer may have moved a file, so its folder counts
    /// as not flushed.
    fn note_flush(&self, file: &Path, result: Result<bool, &str>) {
        let folder = file.parent().unwrap_or(file).to_owned();
        let mut unflushed = self.unflushed.borrow_mut();

        match result {
            Ok(true) => unflushed.remove(&folder),
            Err("no answer") => unflushed.insert(folder),
            Ok(false) | Err(_) => false,
        };
    }

    /// After a power cut, a file that was not flushed can hold anything.
    fn assert_is_flushed(&self, name: &Path) {
        let is_unwritten = self.unwritten.borrow().contains(name);
        assert!(!is_unwritten, "{} was not flushed", name.display());
    }

    fn flush(&self, failures_left: &Cell<usize>) -> Result<(), &'static str> {
        let steps_taken = self.steps_taken.get();
        let has_stopped = self.stops_after.is_some_and(|step| steps_taken > step);
        let failures = failures_left.get();
        failures_left.set(failures.saturating_sub(1));

        if has_stopped || failures > 0 {
            return Err("not flushed");
        }

        Ok(())
    }

    /// Returns false if the file that was under the target name at the start is
    /// gone, and the other program did not replace that file itself.
    pub fn still_has_the_first_file(&self) -> bool {
        let Some(open) = &self.open_file else {
            return true;
        };

        let files = self.files.borrow();
        self.they_replaced_it.get() || files.values().any(|file| Rc::ptr_eq(file, open))
    }

    fn step(
        &self,
        text: String,
        act: impl FnOnce(Option<Fault>) -> bool,
    ) -> Result<bool, &'static str> {
        self.log.borrow_mut().push(text);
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

        if !self.files.borrow().contains_key(&self.target) {
            self.was_missing.set(true);
        }

        match fault {
            Some(_) => Err("no answer"),
            None => Ok(result),
        }
    }

    pub fn let_the_other_program_write(&self, number: usize) {
        match (&self.write, &self.open_file) {
            (Some((at, Write::IntoTheOpenFile(contents))), Some(open)) if *at == number => {
                open.replace((*contents).to_owned());
            }
            (Some((at, Write::AtTheName)), _) if *at == number => {
                let mut files = self.files.borrow_mut();
                let replaced = files.insert(self.target.clone(), file("theirs"));
                let was_first = |found: File| {
                    let open = self.open_file.as_ref();
                    open.is_some_and(|open| Rc::ptr_eq(open, &found))
                };

                if replaced.is_some_and(was_first) {
                    self.they_replaced_it.set(true);
                }
            }
            (Some((at, Write::IntoTheOpenFileAndRemoveTheName)), Some(open)) if *at == number => {
                open.replace("theirs".to_owned());
                self.files.borrow_mut().remove(&self.target);
            }
            (Some((at, Write::RemoveTheName)), _) if *at == number => {
                self.files.borrow_mut().remove(&self.target);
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
        let text = format!("move {} to {}", from.display(), to.display());
        let is_gone = Cell::new(false);
        let moved = self.step(text, |fault| {
            is_gone.set(self.the_other_program_removed(from));

            if is_gone.get() {
                return false;
            }

            in_use.set(self.files.borrow().contains_key(to));
            !in_use.get() && self.rename(from, to, fault.filter(|_| can_fail_halfway))
        });
        self.note_flush(to, moved);
        moved?;

        if is_gone.get() {
            return Err("the file is missing");
        }

        if in_use.get() {
            return Err("the name is in use");
        }

        Ok(())
    }

    fn is_silent(&self, path: &Path) -> bool {
        let waits = self.waits.get();
        let is_unreadable = |(from, until)| self.steps_taken.get() >= from && waits < until;
        let silent = self.silent.as_ref();
        let is_silent =
            silent.is_some_and(|(name, during)| name == path && during.contains(&waits));
        is_silent || self.unreadable_from.is_some_and(is_unreadable)
    }

    fn the_other_program_removed(&self, name: &Path) -> bool {
        let can_remove = matches!(self.write, Some((_, Write::RemoveTheName)));
        can_remove && name == self.target && !self.files.borrow().contains_key(name)
    }
}

impl FileSteps for Folder {
    type Error = &'static str;

    fn read(&self, name: &Path) -> Result<Option<Vec<u8>>, Self::Error> {
        let files = self.files.borrow();
        let waits = self.waits.get();

        if !files.contains_key(&self.target) {
            self.read_while_missing.set(true);
        }

        if self.is_silent(name) {
            return Err("no answer");
        }

        if name == self.target && waits < self.unreadable_until.get() {
            return Err("cannot be read yet");
        }

        let mut missing_until = self.missing_until.borrow_mut();
        let mut goes_missing = self.goes_missing.borrow_mut();
        let starts_now = |(file, step, _): &mut (PathBuf, usize, usize)| {
            file == name && self.steps_taken.get() >= *step
        };

        if let Some((file, _, late)) = goes_missing.take_if(starts_now) {
            missing_until.insert(file, waits + late);
        }

        if missing_until.get(name).is_some_and(|until| waits < *until) {
            return Ok(None);
        }

        let Some(file) = files.get(name) else {
            let is_old = name.extension().is_some_and(|end| end == "dispatch-r-old");
            let late = self
                .late_old_names
                .filter(|_| is_old)
                .unwrap_or(LATE_ANSWERS);
            missing_until.insert(name.to_owned(), waits + late);
            return Ok(None);
        };

        if name == self.target && waits < self.incomplete_until {
            return Ok(Some(Vec::new()));
        }

        let contents = file.borrow().clone();
        let mut log = self.log.borrow_mut();
        log.push(format!("read {}: {contents}", name.display()));

        Ok(Some(contents.into()))
    }

    fn list(&self, folder: &Path) -> Result<Option<Vec<PathBuf>>, Self::Error> {
        if self.is_silent(folder) {
            return Err("no answer");
        }

        let files = self.files.borrow();
        let waits = self.waits.get();
        let missing_until = self.missing_until.borrow();
        let is_late = |name: &PathBuf| missing_until.get(name).is_some_and(|until| waits < *until);
        let inside = files
            .keys()
            .filter(|name| name.parent() == Some(folder) && !is_late(name));
        Ok(Some(inside.cloned().collect()))
    }

    fn write_new(&self, name: &Path, contents: &[u8]) -> Result<(), Self::Error> {
        let in_use = Cell::new(false);
        let contents = String::from_utf8_lossy(contents);
        self.step(format!("write {}", name.display()), |fault| {
            let mut files = self.files.borrow_mut();
            in_use.set(files.contains_key(name));

            let written = match fault {
                Some(Fault::HalfwayThroughAMove) => contents.split_at(contents.len() / 2).0,
                _ => &contents,
            };

            if !in_use.get() {
                files.insert(name.to_owned(), file(written));
            }

            if fault.is_some() && !in_use.get() {
                self.unwritten.borrow_mut().insert(name.to_owned());
            }

            true
        })?;

        if in_use.get() {
            return Err("the name is in use");
        }

        Ok(())
    }

    fn exchange(&self, one: &Path, other: &Path) -> Result<bool, Self::Error> {
        let text = format!("exchange {} and {}", one.display(), other.display());
        let is_gone = Cell::new(false);
        let is_swapped = self.step(text, |_| {
            if !self.can_exchange {
                return false;
            }

            if self.the_other_program_removed(one) {
                is_gone.set(true);
                return false;
            }

            let mut files = self.files.borrow_mut();
            self.assert_is_flushed(one);
            self.assert_is_flushed(other);
            let first = existing_file(&files, one);
            let second = existing_file(&files, other);
            files.insert(one.to_owned(), second);
            files.insert(other.to_owned(), first);
            true
        });
        self.note_flush(one, is_swapped);
        let is_swapped = is_swapped?;

        if is_gone.get() {
            return Err("the file is missing");
        }

        Ok(is_swapped)
    }

    fn move_aside(&self, from: &Path, to: &Path) -> Result<(), Self::Error> {
        // After an ordinary rename, the old name is gone.
        self.rename_to_free_name(from, to, false)
    }

    fn put_at_free_name(&self, from: &Path, to: &Path) -> Result<(), Self::Error> {
        self.assert_is_flushed(from);
        self.rename_to_free_name(from, to, true)
    }

    fn remove(&self, name: &Path) -> Result<(), Self::Error> {
        let text = format!("remove {}", name.display());
        let is_stuck = self.stuck.contains(name);
        self.step(text, |_| {
            if is_stuck {
                return false;
            }

            self.unwritten.borrow_mut().remove(name);
            self.files.borrow_mut().remove(name).is_some()
        })?;

        if is_stuck {
            return Err("refused");
        }

        Ok(())
    }

    fn write_again(&self, name: &Path, contents: &[u8]) -> Result<(), Self::Error> {
        let file = existing_file(&self.files.borrow(), name);
        assert_eq!(file.borrow().as_bytes(), contents, "{}", name.display());
        self.flush(&self.failed_writes_again)?;
        self.unwritten.borrow_mut().remove(name);
        Ok(())
    }

    fn flush_folder_of(&self, file: &Path) -> Result<(), Self::Error> {
        self.flush(&self.failed_flushes)?;
        self.note_flush(file, Ok(true));
        Ok(())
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
