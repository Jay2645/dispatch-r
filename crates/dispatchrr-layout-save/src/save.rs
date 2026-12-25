//! Saves files by the rules in section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md`.
//!
//! TODO: When a save starts, remove the old files that the last save kept.
//! Check each file against its old fingerprint first. Another program may have
//! written to the file. The change log has to keep the fingerprints for this
//! check. Until the TODO is done, the old files pile up in the folder.

mod put_extras_back;
mod recover;
mod write_file;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use dispatchrr_core::PermanentId;

use crate::file_change::MOST_STEPS;
use crate::save_note::change_with_temporary_names;
use crate::temporary_name::{NEW, OLD, TemporaryName, temporary_name};
use crate::{
    CheckFailure, FailureReason, FileChange, FileFingerprint, FileSteps, LeftBehind, NotedFile,
    Outcome, SaveFailure, SaveJob, SaveNote, SaveStep, UsedPath, check_unchanged,
};

pub use put_extras_back::{MissingFile, PutBackFailure, put_extras_back};
pub use recover::{
    CleanedUp, EndedSaves, Recovered, RecoveryFailure, clean_up_ended_save, end_save, recover,
};
pub use write_file::write_file;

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
        has_started: false,
        finished: 0,
        writer: Writer::new(steps, job.id),
    };

    if let Err(reason) = save.run(&job.steps) {
        return Err(save.stop(reason));
    }

    save.writer.remove(vec![note_path.to_owned()]);
    Ok(save.writer.left_behind)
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
fn keep_trying<S: FileSteps, T, E>(
    steps: &S,
    mut step: impl FnMut() -> Result<T, E>,
) -> Result<T, E> {
    for _ in 1..MOST_STEPS {
        if let Ok(value) = step() {
            return Ok(value);
        }

        steps.wait();
    }

    step()
}

/// Calls `look` again and again for a few seconds. If `look` returns true, the
/// calls stop at once. A share can answer that a file is missing although it is
/// there. If the share gives no answer, the function asks again.
fn look_for_a_while<S: FileSteps, E>(
    steps: &S,
    mut look: impl FnMut() -> Result<bool, E>,
) -> Result<bool, E> {
    for _ in 1..MOST_STEPS {
        if keep_trying(steps, &mut look)? {
            return Ok(true);
        }

        steps.wait();
    }

    keep_trying(steps, look)
}

/// Looks several times for temporary files and lists every file that turns up.
/// The list is sorted by path.
fn list_temporary_files<S: FileSteps>(
    steps: &S,
    folders: &BTreeSet<PathBuf>,
) -> Result<Vec<TemporaryName>, FailureReason<S::Error>> {
    let mut paths = BTreeSet::new();
    let look = || {
        for folder in folders {
            let inside = steps.list(folder).map_err(|e| unreadable(folder, e))?;
            paths.extend(inside.unwrap_or_default());
        }

        Ok(false)
    };
    look_for_a_while(steps, look).map_err(FailureReason::Check)?;
    let files = paths.iter().filter_map(|path| TemporaryName::parse(path));
    Ok(files.collect())
}

fn changed<E>(path: &Path) -> CheckFailure<E> {
    CheckFailure {
        changed: vec![path.to_owned()],
        unreadable: Vec::new(),
    }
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
    /// Turns true at the first try to move a file of the layout.
    has_started: bool,
    finished: usize,
    writer: Writer<'a, S>,
}

/// Writes files for a save or for `write_file`. If it cannot clean up a
/// temporary file or a note, it adds that file to a list.
struct Writer<'a, S: FileSteps> {
    steps: &'a S,
    /// Part of every temporary name that the writer makes.
    id: PermanentId,
    left_behind: LeftBehind<S::Error>,
}

impl<S: FileSteps> Save<'_, S> {
    fn run(&mut self, job_steps: &[SaveStep]) -> Result<(), FailureReason<S::Error>> {
        let files = self.note.files.clone();
        self.writer.create(self.note_path, &self.note_contents)?;

        for (step, file) in job_steps.iter().zip(&files) {
            if let Some(contents) = &step.new {
                self.writer.write_in_full(&file.change.new_file, contents)?;
            }
        }

        self.delete_older_files()?;

        for file in &files {
            self.make(file)?;
            self.finished += 1;
        }

        // Another program may have changed an already saved file.
        let saved = files
            .into_iter()
            .map(|file| UsedPath::File(file.change.name, file.change.new));
        check_for_a_while(self.steps, &saved.collect::<Vec<_>>())
    }

    /// If this save removes a file of the extras, deletes the old files that
    /// earlier writes of that file left. If one stayed, Dispatch-R would bring
    /// the removed file back the next time it starts.
    fn delete_older_files(&self) -> Result<(), FailureReason<S::Error>> {
        let extras = self.note.files.iter().filter(|file| !file.is_kept);
        let removals: Vec<_> = extras
            .filter(|file| file.change.old.is_some() && file.change.new.is_none())
            .collect();
        let folders = removals.iter().filter_map(|file| file.change.name.parent());
        let folders: BTreeSet<_> = folders.map(Path::to_owned).collect();

        if folders.is_empty() {
            return Ok(());
        }

        let mut older_files = list_temporary_files(self.steps, &folders)?;
        older_files.retain(|file| file.mark == OLD);

        for older in older_files {
            if let Some(file) = removals.iter().find(|file| file.change.name == older.name) {
                keep_trying(self.steps, || self.delete_older_file(file, &older.path))?;
            }
        }

        Ok(())
    }

    /// If the file that the save removes is lost or changed, an old file from
    /// an earlier write may be the only good copy. The function then keeps that
    /// old file and returns an error.
    fn delete_older_file(
        &self,
        file: &NotedFile,
        older: &Path,
    ) -> Result<(), FailureReason<S::Error>> {
        let change = &file.change;
        let found = change
            .find(self.steps)
            .map_err(|error| FailureReason::Check(unreadable(&change.name, error)))?;
        // A removal can have gone further in a save that stopped. The save
        // copied the file before it moved it.
        let is_removed = found.name.is_none()
            && (found.kept_file == change.old
                || found.kept_file.is_none() && self.has_copy(file)?);

        if found.name != change.old && !is_removed {
            return Err(FailureReason::Check(changed(&change.name)));
        }

        self.steps
            .remove(older)
            .map_err(|error| FailureReason::OlderFileNotDeleted(older.to_owned(), error))
    }

    /// Returns true if the save's copy of the old file holds the old contents.
    fn has_copy(&self, file: &NotedFile) -> Result<bool, FailureReason<S::Error>> {
        let Some(copy) = &file.copy else {
            return Ok(false);
        };
        let contents = self
            .steps
            .read(copy)
            .map_err(|error| FailureReason::Check(unreadable(copy, error)))?;
        Ok(contents.as_deref().map(FileFingerprint::of) == file.change.old)
    }

    /// Copies the old file and puts the new file in place.
    fn make(&mut self, file: &NotedFile) -> Result<(), FailureReason<S::Error>> {
        let change = &file.change;
        self.writer.copy_old_file(change, file.copy.as_deref())?;
        self.has_started = true;
        self.writer
            .put_in_place(change, file.is_kept || change.old.is_none())
    }

    /// Removes what the save wrote only if the save never tried to move a file
    /// of the layout. After a try, a network share can report that the old file
    /// is missing although the file is there.
    fn stop(mut self, reason: FailureReason<S::Error>) -> SaveFailure<S::Error> {
        let stopped_after = self.has_started.then_some(self.finished);

        if stopped_after.is_none() {
            self.clean_up();
        }

        SaveFailure {
            reason,
            stopped_after,
            left_behind: self.writer.left_behind,
        }
    }

    fn clean_up(&mut self) {
        self.writer.left_behind.clear();
        let mut files = vec![temporary_name(self.note_path, self.note.id, NEW)];

        for file in &self.note.files {
            files.push(file.change.new_file.clone());
            files.extend(
                file.copy
                    .iter()
                    .map(|copy| temporary_name(copy, self.note.id, NEW)),
            );
        }

        self.writer.remove(files);

        match keep_trying(self.steps, || self.steps.read(self.note_path)) {
            Ok(Some(contents)) if contents == self.note_contents => {
                self.writer.remove(vec![self.note_path.to_owned()]);
            }
            Ok(_) => {}
            Err(error) => self
                .writer
                .left_behind
                .push((self.note_path.to_owned(), error)),
        }
    }
}

impl<'a, S: FileSteps> Writer<'a, S> {
    fn new(steps: &'a S, id: PermanentId) -> Self {
        Self {
            steps,
            id,
            left_behind: Vec::new(),
        }
    }

    /// Checks that the old file still has its old contents. Then copies the
    /// file to `copy` if there is an old file and `copy` is a path.
    fn copy_old_file(
        &mut self,
        change: &FileChange,
        copy: Option<&Path>,
    ) -> Result<(), FailureReason<S::Error>> {
        let contents =
            keep_trying(self.steps, || self.read_old_file(change)).map_err(FailureReason::Check)?;

        if let (Some(copy), Some(contents)) = (copy, contents) {
            self.create(copy, &contents)?;
        }

        Ok(())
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
            return Err(changed(&change.name));
        }

        Ok(contents)
    }

    /// Creates a file that only Dispatch-R uses. If the computer crashes, the
    /// file under that name is whole or missing.
    fn create(&mut self, path: &Path, contents: &[u8]) -> Result<(), FailureReason<S::Error>> {
        let new = Some(FileFingerprint::of(contents));
        let change = change_with_temporary_names(path, self.id, None, new, false);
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

    /// Makes the change. Removes the old file unless `keeps_old_file` is true.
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
}
