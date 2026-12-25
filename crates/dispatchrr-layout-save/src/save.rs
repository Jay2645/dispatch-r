//! Saves files by the rules in section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.
//!
//! TODO: Finish a save that stopped partway, or put the old files back. Until
//! then, the note of such a save blocks every later save.
//!
//! TODO: When a save starts, remove the old files that the last save kept.
//! Check each file against its old fingerprint first. Another program may have
//! written to the file. The change log has to keep the fingerprints for this
//! check. Until the TODO is done, the old files pile up in the folder.

use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;

use crate::file_change::MOST_STEPS;
use crate::save_note::change_with_temporary_names;
use crate::temporary_name::{NEW, temporary_name};
use crate::{
    CheckFailure, FailureReason, FileChange, FileFingerprint, FileSteps, LeftBehind, OldFile,
    Outcome, SaveFailure, SaveJob, SaveNote, SaveStep, UsedPath, check_unchanged,
};

/// Saves all the files as one change, with its note at `note_path` in the
/// extras. The result lists each file that could not be renamed or removed.
/// Such a file can be an old file that has to stay until the next save.
///
/// # Errors
///
/// Returns a [`SaveFailure`] if the save fails.
pub fn save<S: FileSteps>(
    steps: &S,
    note_path: &Path,
    job: &SaveJob,
) -> Result<LeftBehind<S::Error>, SaveFailure<S::Error>> {
    let note = SaveNote::of(job);
    let note_contents =
        check_start(steps, note_path, job, &note).map_err(|reason| SaveFailure {
            reason,
            stopped_after: None,
            left_behind: Vec::new(),
        })?;

    let mut save = Save {
        steps,
        note_path,
        note,
        note_contents,
        id: job.id,
        has_started: false,
        finished: 0,
        left_behind: Vec::new(),
    };

    if let Err(reason) = save.run(&job.steps) {
        return Err(save.stop(reason));
    }

    save.remove(vec![note_path.to_owned()]);
    Ok(save.left_behind)
}

/// Checks that the save can start. Returns the contents of the save's note.
fn check_start<S: FileSteps>(
    steps: &S,
    note_path: &Path,
    job: &SaveJob,
    note: &SaveNote,
) -> Result<Vec<u8>, FailureReason<S::Error>> {
    let old_files = note
        .files
        .iter()
        .map(|file| UsedPath::File(file.change.name.clone(), file.change.old))
        .filter(|file| !job.used.contains(file));
    let used: Vec<_> = job.used.iter().cloned().chain(old_files).collect();
    let checked = check_for_a_while(steps, &used);
    let earlier_note = keep_trying(steps, || steps.read(note_path));

    if matches!(earlier_note, Ok(Some(_))) {
        return Err(FailureReason::EarlierSaveUnfinished);
    }

    checked?;
    earlier_note.map_err(|error| FailureReason::Check(unreadable(note_path, error)))?;

    serde_json::to_vec_pretty(note).map_err(FailureReason::Note)
}

/// If another program is saving a file, the check works a moment later.
fn check_for_a_while<S: FileSteps>(
    steps: &S,
    used: &[UsedPath],
) -> Result<(), FailureReason<S::Error>> {
    let check = || check_unchanged(used, |file| steps.read(file), |folder| steps.list(folder));
    keep_trying(steps, check).map_err(FailureReason::Check)
}

/// Tries a step until it works or a few seconds pass. Give this function only a
/// step that is safe to repeat.
fn keep_trying<S: FileSteps, T, E>(steps: &S, step: impl Fn() -> Result<T, E>) -> Result<T, E> {
    for _ in 1..MOST_STEPS {
        if let Ok(value) = step() {
            return Ok(value);
        }

        steps.wait();
    }

    step()
}

fn unreadable<E>(path: &Path, error: E) -> CheckFailure<E> {
    CheckFailure {
        changed: Vec::new(),
        unreadable: vec![(path.to_owned(), error)],
    }
}

/// A save that has passed its first check.
struct Save<'a, S: FileSteps> {
    steps: &'a S,
    note_path: &'a Path,
    note: SaveNote,
    note_contents: Vec<u8>,
    id: PermanentId,
    /// Turns true at the first step that can change a file of the layout.
    has_started: bool,
    finished: usize,
    left_behind: LeftBehind<S::Error>,
}

impl<S: FileSteps> Save<'_, S> {
    fn run(&mut self, job_steps: &[SaveStep]) -> Result<(), FailureReason<S::Error>> {
        let changes: Vec<_> = self
            .note
            .files
            .iter()
            .map(|file| file.change.clone())
            .collect();
        self.create(self.note_path, &self.note_contents.clone())?;

        for (step, change) in job_steps.iter().zip(&changes) {
            if let Some(contents) = &step.new {
                self.write_in_full(&change.new_file, contents)?;
            }
        }

        for (step, change) in job_steps.iter().zip(&changes) {
            self.make(step.old.as_ref(), change)?;
            self.finished += 1;
        }

        // Another program may have changed an already saved file.
        let saved = changes
            .into_iter()
            .map(|change| UsedPath::File(change.name, change.new));
        check_for_a_while(self.steps, &saved.collect::<Vec<_>>())
    }

    /// Copies the old file and puts the new file in place.
    fn make(
        &mut self,
        old: Option<&OldFile>,
        change: &FileChange,
    ) -> Result<(), FailureReason<S::Error>> {
        let contents =
            keep_trying(self.steps, || self.read_old_file(change)).map_err(FailureReason::Check)?;

        if let (Some(old), Some(contents)) = (old, contents) {
            self.create(&old.copy, &contents)?;
        }

        self.has_started = true;
        self.put_in_place(change, old.is_none_or(|old| old.is_kept))
    }

    fn read_old_file(
        &self,
        change: &FileChange,
    ) -> Result<Option<Vec<u8>>, CheckFailure<S::Error>> {
        let contents = self
            .steps
            .read(&change.name)
            .map_err(|error| unreadable(&change.name, error))?;

        if contents.as_deref().map(FileFingerprint::of) != change.old {
            return Err(CheckFailure {
                changed: vec![change.name.clone()],
                unreadable: Vec::new(),
            });
        }

        Ok(contents)
    }

    /// Creates a file that only Dispatch-R uses. If the computer crashes, the
    /// file under that name is whole or missing.
    fn create(&mut self, path: &Path, contents: &[u8]) -> Result<(), FailureReason<S::Error>> {
        let change =
            change_with_temporary_names(path, self.id, None, Some(FileFingerprint::of(contents)));
        self.write_in_full(&change.new_file, contents)?;
        self.put_in_place(&change, true)
    }

    /// Writes a file under a temporary name. A failed try can leave a file that
    /// is half written or not yet on the disk. The file is removed before the
    /// next try.
    fn write_in_full(
        &self,
        new_file: &Path,
        contents: &[u8],
    ) -> Result<(), FailureReason<S::Error>> {
        let write = || {
            self.steps.write_new(new_file, contents).or_else(|error| {
                self.steps.remove(new_file)?;
                Err(error)
            })
        };
        keep_trying(self.steps, write)
            .map_err(|error| FailureReason::NotWritten(new_file.to_owned(), error))
    }

    fn put_in_place(
        &mut self,
        change: &FileChange,
        keeps_old_file: bool,
    ) -> Result<(), FailureReason<S::Error>> {
        let fail = |outcome| Err(FailureReason::NotInPlace(change.name.clone(), outcome));

        let cleanup_error = match change.make(self.steps) {
            Outcome::Done => None,
            Outcome::DoneWithoutCleanup(error) => Some(error),
            outcome => return fail(outcome),
        };

        if cleanup_error.is_none() && keeps_old_file {
            return Ok(());
        }

        match keep_trying(self.steps, || change.finds_another_file(self.steps)) {
            Ok(false) => {}
            Ok(true) => {
                return fail(cleanup_error.map_or(
                    Outcome::ChangedByAnotherProgram,
                    Outcome::ChangedFileNotReturned,
                ));
            }
            Err(error) => return fail(Outcome::StateUnknown(error)),
        }

        if !keeps_old_file {
            self.remove(vec![change.new_file.clone(), change.kept_file.clone()]);
            return Ok(());
        }

        let left = cleanup_error.map(|error| (change.new_file.clone(), error));
        self.left_behind.extend(left);
        Ok(())
    }

    /// Removes `files`. Failures go into `left_behind`.
    fn remove(&mut self, mut files: Vec<PathBuf>) {
        for _ in 1..MOST_STEPS {
            files.retain(|file| self.steps.remove(file).is_err());

            if files.is_empty() {
                return;
            }

            self.steps.wait();
        }

        for file in files {
            if let Err(error) = self.steps.remove(&file) {
                self.left_behind.push((file, error));
            }
        }
    }

    /// If the save changed no file of the layout, this removes the temporary
    /// files and the note. If the save changed a file, this keeps them.
    fn stop(mut self, reason: FailureReason<S::Error>) -> SaveFailure<S::Error> {
        let stopped_after = (!self.changed_nothing()).then_some(self.finished);

        if stopped_after.is_none() {
            self.clean_up();
        }

        SaveFailure {
            reason,
            stopped_after,
            left_behind: self.left_behind,
        }
    }

    fn changed_nothing(&self) -> bool {
        if !self.has_started {
            return true;
        }

        let first = self.note.files.first().filter(|_| self.finished == 0);
        first.is_some_and(|file| {
            // A share can report a moved file as missing for a moment.
            (0..MOST_STEPS).for_each(|_| self.steps.wait());
            let changed_nothing = || file.change.changed_nothing(self.steps);
            matches!(keep_trying(self.steps, changed_nothing), Ok(true))
        })
    }

    fn clean_up(&mut self) {
        self.left_behind.clear();
        let mut files = vec![temporary_name(self.note_path, self.id, NEW)];

        for file in &self.note.files {
            files.extend([file.change.new_file.clone(), file.change.kept_file.clone()]);
            files.extend(
                file.copy
                    .iter()
                    .map(|copy| temporary_name(copy, self.id, NEW)),
            );
        }

        self.remove(files);

        match keep_trying(self.steps, || self.steps.read(self.note_path)) {
            Ok(Some(contents)) if contents == self.note_contents => {
                self.remove(vec![self.note_path.to_owned()]);
            }
            Ok(_) => {}
            Err(error) => self.left_behind.push((self.note_path.to_owned(), error)),
        }
    }
}
