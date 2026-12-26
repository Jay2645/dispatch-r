//! Recovers from a save that stopped partway. See section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md` for the rules of a
//! recovery.
//!
//! TODO: Some stopped saves cannot be ended yet. The crate's README has a
//! `TODO` for each such case.

mod clean_up;
mod end_save;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use super::{Save, Writer, keep_trying, unreadable};
use crate::file_change::Found;
use crate::save_note::change_with_temporary_names;
use crate::temporary_name::{NEW, temporary_name};
use crate::{
    CheckFailure, FailureReason, FileChange, FileFingerprint, FileSteps, LeftBehind, NotedFile,
    Outcome, SaveNote,
};

pub use clean_up::{CleanedUp, clean_up_ended_save};
pub use end_save::{EndedSaves, end_save};

/// How a recovery ended. The result lists the files that could not be removed.
/// If the note is one of them, call [`recover`] again before the next save.
#[derive(Debug)]
pub enum Recovered<E> {
    /// The recovery found no note.
    NoNote,
    /// Every file has its new contents.
    Finished(LeftBehind<E>),
}

/// Describes why a recovery or an [`end_save`] failed. The save's note is still
/// in its folder. If `end_save` renamed the note before it failed, look for the
/// new name.
#[derive(Debug)]
pub struct RecoveryFailure<E> {
    /// Why the recovery failed. If another program changed a file, the reason
    /// names the file.
    pub reason: FailureReason<E>,
    /// Lists each file that the save has changed or removed.
    pub saved: Vec<PathBuf>,
    /// The unreadable files of the save, and the error for each file.
    pub unreadable: Vec<(PathBuf, E)>,
}

/// Recovers from a stopped save. Call this only if no other install holds the
/// in-use mark. Call [`put_extras_back`](super::put_extras_back) first. If
/// something interrupts this function, call both functions again.
///
/// # Errors
///
/// Returns a [`RecoveryFailure`] if the recovery cannot finish the save. For
/// example, another program may have changed a file.
pub fn recover<S: FileSteps>(
    steps: &S,
    note_path: &Path,
) -> Result<Recovered<S::Error>, RecoveryFailure<S::Error>> {
    let note = read_note(steps, note_path).map_err(|reason| RecoveryFailure {
        reason,
        saved: Vec::new(),
        unreadable: Vec::new(),
    })?;

    let Some((note, note_contents)) = note else {
        return Ok(Recovered::NoNote);
    };

    let mut save = Save {
        steps,
        note_path,
        writer: Writer::new(steps, note.id),
        note,
        note_contents,
        has_started: true,
        finished: 0,
    };
    save.recover().map_err(|reason| save.report(reason))
}

fn flush_folder_of<S: FileSteps>(steps: &S, path: &Path) -> Result<(), FailureReason<S::Error>> {
    keep_trying(steps, || steps.flush_folder_of(path))
        .map_err(|error| FailureReason::NotInPlace(path.to_owned(), Outcome::StateUnknown(error)))
}

type NoteAndContents = (SaveNote, Vec<u8>);

/// Looks for the note for a few seconds. A share can report the note as missing
/// for a moment.
pub(super) fn read_note<S: FileSteps>(
    steps: &S,
    note_path: &Path,
) -> Result<Option<NoteAndContents>, FailureReason<S::Error>> {
    let Some(contents) = read_existing(steps, note_path)? else {
        return Ok(None);
    };

    let note: SaveNote = serde_json::from_slice(&contents).map_err(FailureReason::Note)?;
    let wrong = note
        .files
        .iter()
        .map(|file| (&file.change, file.is_kept))
        .find(|&(it, is_kept)| {
            *it != change_with_temporary_names(&it.name, note.id, it.old, it.new, is_kept)
        });

    if let Some((change, _)) = wrong {
        return Err(FailureReason::WrongTemporaryName(change.name.clone()));
    }

    Ok(Some((note, contents)))
}

/// Reads a file that should be there. A share can report such a file as missing
/// for a moment. Returns `None` if the file stays missing.
fn read_existing<S: FileSteps>(
    steps: &S,
    path: &Path,
) -> Result<Option<Vec<u8>>, FailureReason<S::Error>> {
    let read = || match steps.read(path) {
        Ok(Some(contents)) => Ok(contents),
        Ok(None) => Err(None),
        Err(error) => Err(Some(error)),
    };

    match keep_trying(steps, read) {
        Ok(contents) => Ok(Some(contents)),
        Err(None) => Ok(None),
        Err(Some(error)) => Err(FailureReason::Check(unreadable(path, error))),
    }
}

/// What a recovery found for one file of the save.
struct Seen {
    file: NotedFile,
    found: Found,
}

impl Seen {
    fn is_new(&self) -> bool {
        self.found.name == self.file.change.new
    }

    fn is_old(&self) -> bool {
        self.found.name == self.file.change.old
    }

    /// Returns true if the save has changed the file.
    fn is_saved(&self) -> bool {
        self.is_new() && !self.is_old()
    }

    /// Returns true if the save can still give the file its new contents.
    fn can_be_finished(&self) -> bool {
        let change = &self.file.change;
        let has_new_file = self.is_old() && self.found.new_file == change.new;
        !change.is_unknown(self.found.new_file) && (self.is_new() || has_new_file)
    }

    /// Lists the files that another program wrote and the lost old files.
    fn changed_files(&self) -> Vec<PathBuf> {
        let change = &self.file.change;
        let has_old_file = [self.found.new_file, self.found.kept_file].contains(&change.old);
        let has_moved = change.old != change.new && self.is_new();
        let lost_old_file = self.file.is_kept && has_moved && !has_old_file;
        let is_changed = !self.is_new() && !self.is_old();
        // If the old file still has its real name, and `new_file` has
        // unexpected contents, `new_file` is half written.
        let is_half_written = change.new.is_some() && self.is_old();
        let is_unknown = change.is_unknown(self.found.new_file) && !is_half_written;

        [
            (is_changed || lost_old_file, &change.name),
            (is_unknown, &change.new_file),
            (change.is_unknown(self.found.kept_file), &change.kept_file),
        ]
        .into_iter()
        .filter(|(is_changed, _)| *is_changed)
        .map(|(_, file)| file.clone())
        .collect()
    }

    /// Lists the temporary files that nobody needs any more.
    fn spare_files(&self) -> Vec<PathBuf> {
        let change = &self.file.change;
        let is_spare = |file: Option<FileFingerprint>| {
            file.is_some() && !(self.file.is_kept && file == change.old)
        };

        [
            (is_spare(self.found.new_file), &change.new_file),
            (is_spare(self.found.kept_file), &change.kept_file),
        ]
        .into_iter()
        .filter(|(is_spare, _)| *is_spare)
        .map(|(_, file)| file.clone())
        .collect()
    }
}

impl<S: FileSteps> Save<'_, S> {
    fn recover(&mut self) -> Result<Recovered<S::Error>, FailureReason<S::Error>> {
        self.put_missing_files_back()?;
        self.flush_folders()?;
        let files = keep_trying(self.steps, || self.look_for_finishable())?;
        self.delete_older_files()?;
        self.finish(&files)?;
        self.remove_temporary_files()?;
        Ok(Recovered::Finished(std::mem::take(
            &mut self.writer.left_behind,
        )))
    }

    /// Puts back each file that the save left missing.
    fn put_missing_files_back(&self) -> Result<(), FailureReason<S::Error>> {
        if keep_trying(self.steps, || self.look_at_all()).is_ok() {
            return Ok(());
        }

        // After one file fails, the function still puts back the others.
        let files = self.note.files.iter();
        let results: Vec<_> = files
            .map(|file| self.put_missing_file_back(&file.change))
            .collect();
        results.into_iter().collect()
    }

    /// Looks at every file. Fails if the save cannot be finished, or if another
    /// program has changed a file.
    fn look_for_finishable(&self) -> Result<Vec<Seen>, FailureReason<S::Error>> {
        let files = self.look_at_all().map_err(FailureReason::Check)?;

        if let Some(unfinished) = files.iter().find(|seen| !seen.can_be_finished()) {
            let new_file = unfinished.file.change.new_file.clone();
            return Err(FailureReason::NewFileIncomplete(new_file));
        }

        Ok(files)
    }

    fn look_at_all(&self) -> Result<Vec<Seen>, CheckFailure<S::Error>> {
        let mut failure = CheckFailure {
            changed: Vec::new(),
            unreadable: Vec::new(),
        };
        let mut files = Vec::new();

        for file in &self.note.files {
            match file.change.find(self.steps) {
                Ok(found) => {
                    let file = file.clone();
                    let seen = Seen { file, found };
                    failure.changed.extend(seen.changed_files());
                    files.push(seen);
                }
                Err(error) => failure.unreadable.push((file.change.name.clone(), error)),
            }
        }

        if !failure.changed.is_empty() || !failure.unreadable.is_empty() {
            return Err(failure);
        }

        Ok(files)
    }

    /// Puts the old file back under its name and never removes it. A home
    /// program may still have that file open.
    fn put_missing_file_back(&self, change: &FileChange) -> Result<(), FailureReason<S::Error>> {
        if change.old.is_none() {
            return Ok(());
        }

        let put_back = || {
            let found = change.find(self.steps)?;

            let is_removed = change.new.is_none() && found.kept_file == change.old;

            if found.name.is_some() || found.kept_file.is_none() || is_removed {
                return Ok(());
            }

            self.steps.put_at_free_name(&change.kept_file, &change.name)
        };
        keep_trying(self.steps, put_back)
            .map_err(|error| FailureReason::NotInPlace(change.name.clone(), Outcome::GaveUp(error)))
    }

    fn finish(&mut self, files: &[Seen]) -> Result<(), FailureReason<S::Error>> {
        for seen in files {
            if !seen.is_new() {
                self.write_new_file_again(&seen.file.change)?;
                self.make(&seen.file)?;
            } else if seen.found.new_file.is_some() && seen.found.new_file == seen.file.change.old {
                // After a swap, the old file still has the temporary name of
                // the new file.
                self.writer.put_in_place(&seen.file.change, true)?;
            }
        }

        Ok(())
    }

    /// Writes a new file again before the recovery uses it. The save may have
    /// stopped before it flushed the file. After a disk error, a second flush
    /// can succeed although the disk does not have the contents.
    fn write_new_file_again(&self, change: &FileChange) -> Result<(), FailureReason<S::Error>> {
        if change.new.is_none() {
            return Ok(());
        }

        let new_file = &change.new_file;
        let contents = read_existing(self.steps, new_file)?
            .filter(|contents| Some(FileFingerprint::of(contents)) == change.new)
            .ok_or_else(|| FailureReason::NewFileIncomplete(new_file.clone()))?;

        keep_trying(self.steps, || self.steps.write_again(new_file, &contents))
            .map_err(|error| FailureReason::NotWritten(new_file.clone(), error))
    }

    /// Flushes every folder of the save. The save may have moved a file and
    /// stopped before it flushed the folder.
    fn flush_folders(&self) -> Result<(), FailureReason<S::Error>> {
        let files = self.note.files.iter();
        let paths = files.flat_map(|file| [Some(&*file.change.name), file.copy.as_deref()]);
        let paths = paths.flatten().chain([self.note_path]);
        let folders: BTreeMap<_, _> = paths.map(|path| (path.parent(), path)).collect();

        folders
            .into_values()
            .try_for_each(|path| flush_folder_of(self.steps, path))
    }

    /// Reads every file once more. Then removes the temporary files and the
    /// note.
    fn remove_temporary_files(&mut self) -> Result<(), FailureReason<S::Error>> {
        let files = keep_trying(self.steps, || self.look_at_all()).map_err(FailureReason::Check)?;
        let wrong = files.iter().filter(|seen| !seen.is_new());
        let changed: Vec<_> = wrong.map(|seen| seen.file.change.name.clone()).collect();

        if !changed.is_empty() {
            return Err(FailureReason::Check(CheckFailure {
                changed,
                unreadable: Vec::new(),
            }));
        }

        let copies = files.iter().filter_map(|seen| seen.file.copy.as_deref());
        let mut spare: Vec<_> = copies
            .chain([self.note_path])
            .map(|path| temporary_name(path, self.note.id, NEW))
            .collect();
        spare.extend(files.iter().flat_map(Seen::spare_files));

        self.writer
            .left_behind
            .retain(|(path, _)| !spare.contains(path));
        self.writer.remove(spare);
        self.writer.remove(vec![self.note_path.to_owned()]);
        Ok(())
    }

    fn report(&self, reason: FailureReason<S::Error>) -> RecoveryFailure<S::Error> {
        let mut failure = RecoveryFailure {
            reason,
            saved: Vec::new(),
            unreadable: Vec::new(),
        };

        for NotedFile { change, .. } in &self.note.files {
            match keep_trying(self.steps, || self.steps.read(&change.name)) {
                Ok(now) if now.as_deref().map(FileFingerprint::of) == change.new => {
                    failure.saved.push(change.name.clone());
                }
                Ok(_) => {}
                Err(error) => failure.unreadable.push((change.name.clone(), error)),
            }
        }

        failure
    }
}
