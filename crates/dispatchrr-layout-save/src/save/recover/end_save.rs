//! Ends a stopped save that a recovery cannot finish. See section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md` for the rules.
//!
//! To put a file back, the code reverses the steps of the save. The old file
//! gets its real name again, and the new file gets its temporary name again.
//!
//! TODO: End a save that changes files of the home program. Until then, the
//! note of such a save blocks every later save.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::{Seen, flush_folder_of, read_note};
use crate::save::{
    Save, Writer, changed, keep_trying, list_temporary_files, look_for_a_while, unreadable,
};
use crate::save_note::change_with_temporary_names;
use crate::temporary_name::{ENDED, NEW, REMOVED, TemporaryName, temporary_name};
use crate::{
    CheckFailure, FailureReason, FileChange, FileFingerprint, FileSteps, LeftBehind, NotedFile,
    Outcome, RecoveryFailure,
};

/// What [`end_save`] found and did.
#[derive(Debug)]
pub struct EndedSaves<E> {
    /// The path and the changes of each renamed note. An earlier call may have
    /// returned the same notes. If you have stored a note's changes, skip that
    /// note. See [`clean_up_ended_save`](super::clean_up_ended_save).
    pub ended: BTreeMap<PathBuf, serde_json::Value>,
    /// Each renamed note that could not be read. Its changes are not in
    /// `ended`.
    pub unread: Vec<PathBuf>,
    /// Lists each file that someone changed or removed, or whose copy is lost.
    /// The function leaves those files as they are. If an earlier call renamed
    /// the note, this list is empty.
    pub changed: Vec<PathBuf>,
    /// The temporary files that could not be renamed or removed.
    pub left_behind: LeftBehind<E>,
}

/// Ends a stopped save of files in the extras `folders`. Call it only if no
/// other install holds the in-use mark, and if [`recover`](super::recover)
/// finds no note, an incomplete new file, or another program's change.
///
/// # Errors
///
/// Returns a [`RecoveryFailure`] if the save changes a file outside `folders`.
/// A file that cannot be read or put back also gives a failure. The note then
/// keeps its name. If the folder of the note cannot be listed, the stopped save
/// has already ended. After an interruption or a failure, call this again.
pub fn end_save<S: FileSteps>(
    steps: &S,
    folders: &BTreeSet<PathBuf>,
    note_path: &Path,
) -> Result<EndedSaves<S::Error>, RecoveryFailure<S::Error>> {
    let fail = |reason| RecoveryFailure {
        reason,
        saved: Vec::new(),
        unreadable: Vec::new(),
    };
    let mut changed = Vec::new();
    let mut left_behind = Vec::new();

    if let Some((note, note_contents)) = read_note(steps, note_path).map_err(fail)? {
        let mut save = Save {
            steps,
            note_path,
            writer: Writer::new(steps, note.id),
            note,
            note_contents,
            has_started: true,
            finished: 0,
        };
        changed = save.end(folders).map_err(|reason| save.report(reason))?;
        left_behind = save.writer.left_behind;
    }

    // An earlier call may have renamed the note and stopped before the flush.
    flush_folder_of(steps, note_path).map_err(fail)?;
    let (ended, unread) = find_ended_saves(steps, note_path).map_err(fail)?;
    Ok(EndedSaves {
        ended,
        unread,
        changed,
        left_behind,
    })
}

type EndedNotes = (BTreeMap<PathBuf, serde_json::Value>, Vec<PathBuf>);

/// Reads every renamed note. An unreadable note is listed separately. An
/// earlier call may have stopped right after it renamed a note.
fn find_ended_saves<S: FileSteps>(
    steps: &S,
    note_path: &Path,
) -> Result<EndedNotes, FailureReason<S::Error>> {
    let folder = note_path.parent().map(Path::to_owned);
    let mut files = list_temporary_files(steps, &folder.into_iter().collect())?;
    files.retain(|file| file.mark == ENDED && file.name == note_path);
    let mut ended = BTreeMap::new();
    let mut unread = Vec::new();

    for TemporaryName { path, .. } in files {
        match read_note(steps, &path) {
            Ok(Some((note, _))) => drop(ended.insert(path, note.changes)),
            _ => unread.push(path),
        }
    }

    Ok((ended, unread))
}

impl<S: FileSteps> Save<'_, S> {
    /// Returns each file that someone else changed or removed.
    fn end(
        &mut self,
        folders: &BTreeSet<PathBuf>,
    ) -> Result<Vec<PathBuf>, FailureReason<S::Error>> {
        for NotedFile { change, .. } in &self.note.files {
            if !change.name.parent().is_some_and(|it| folders.contains(it)) {
                return Err(FailureReason::OutsideExtras(change.name.clone()));
            }
        }

        self.put_missing_files_back()?;
        self.flush_folders()?;
        let mut files = self.look_for_files()?;
        // The change log is the last file of a save.
        let is_logged = files.last().is_some_and(Seen::is_saved);

        if !is_logged {
            for seen in files.iter().filter(|seen| seen.is_saved()) {
                self.name_old_file(seen)?;
            }

            files = self.look_for_files()?;
        }

        let mut changed = Vec::new();
        // Each copy of a file that is back may have a temporary name left over.
        let mut spare = Vec::new();

        let mut rest = files.iter();

        while let Some(seen) = rest.next() {
            let unexpected = seen.changed_files();

            if is_logged || !unexpected.is_empty() {
                changed.extend(unexpected);
                continue;
            }

            // The save changes the files one after another. If the save has
            // reached a later file, the save has already finished this file.
            let is_passed = rest.clone().any(|it| self.has_reached(it));

            if !self.take_back(seen, is_passed)? {
                changed.push(seen.file.change.name.clone());
            } else if let Some(copy) = &seen.file.copy {
                spare.push(temporary_name(copy, self.note.id, NEW));
            }
        }

        self.writer.remove(spare);
        self.rename_note()?;
        Ok(changed)
    }

    /// Looks at every file of the save. A share can report a file as missing
    /// for a moment. If a file seems to be missing, the function looks again.
    fn look_for_files(&self) -> Result<Vec<Seen>, FailureReason<S::Error>> {
        let is_complete = |seen: &Seen| {
            let has_temporary_file = seen.found.new_file.or(seen.found.kept_file).is_some();
            seen.found.name.is_some() && (has_temporary_file || !seen.is_saved())
        };
        let mut files = BTreeMap::new();
        let look = || {
            let mut wanted: Vec<_> = self.note.files.iter().enumerate().collect();
            wanted.retain(|(place, _)| !files.get(place).is_some_and(is_complete));

            for (place, file) in wanted {
                let found = file.change.find(self.steps);
                let found = found.map_err(|error| unreadable(&file.change.name, error))?;
                let file = file.clone();
                files.insert(place, Seen { file, found });
            }

            Ok(files.values().all(is_complete))
        };
        look_for_a_while(self.steps, look).map_err(FailureReason::Check)?;
        Ok(files.into_values().collect())
    }

    /// After a swap, the old file still has the temporary name of the new file.
    /// This function gives the old file the name `kept_file`. A changed old
    /// file gets its real name back instead.
    fn name_old_file(&self, seen: &Seen) -> Result<(), FailureReason<S::Error>> {
        let Seen { file, found } = seen;
        let change = &file.change;
        let is_swapped = change.old.is_some() && found.kept_file.is_none();

        // Calling `make` here would delete this unexpected file.
        if change.is_unknown(found.new_file) && !is_swapped {
            return Ok(());
        }

        let remove = |path: &PathBuf| {
            keep_trying(self.steps, || self.steps.remove(path))
                .map_err(|error| FailureReason::NotInPlace(path.clone(), Outcome::GaveUp(error)))
        };
        let new_file = (found.new_file, &change.new_file);
        let kept_file = (found.kept_file, &change.kept_file);
        let mut temporary_files = [found.new_file, found.kept_file].into_iter().flatten();

        for (contents, path) in [new_file, kept_file] {
            if contents.is_some() && contents == change.new {
                // The real name already has these new contents.
                remove(path)?;
            }
        }

        if temporary_files.all(|contents| Some(contents) == change.new) {
            return Ok(());
        }

        match change.make(self.steps) {
            Outcome::Done | Outcome::ChangedByAnotherProgram => Ok(()),
            outcome => Err(FailureReason::NotInPlace(change.name.clone(), outcome)),
        }
    }

    /// Returns true if this file shows that the save changed it. Anyone can
    /// delete a file, so a missing file shows this only if the old file or the
    /// copy is there.
    fn has_reached(&self, seen: &Seen) -> bool {
        if !seen.is_saved() {
            return false;
        }

        seen.found.name.is_some()
            || keep_trying(self.steps, || self.read_old_contents(&seen.file)).is_ok()
    }

    /// Puts one file back as it was before the save. Returns false if somebody
    /// else removed the file.
    fn take_back(&mut self, seen: &Seen, is_passed: bool) -> Result<bool, FailureReason<S::Error>> {
        let Seen { file, found } = seen;
        let change = &file.change;

        // The file has its old contents. An earlier call may have swapped the
        // files back.
        if !seen.is_saved() && found.kept_file.is_none() {
            return self.retire_created_file(change).map(|()| true);
        }

        if seen.is_saved() && change.old.is_some() {
            let contents = match keep_trying(self.steps, || self.read_old_contents(file)) {
                Ok(contents) => contents,
                // A save copies a file before it removes the file. If the save
                // did not get that far, somebody else removed the file.
                Err(failure)
                    if found.name.is_none() && !is_passed && failure.unreadable.is_empty() =>
                {
                    return Ok(false);
                }
                Err(failure) => return Err(FailureReason::Check(failure)),
            };

            self.writer.create(&change.kept_file, &contents)?;
        }

        // The new file gets its temporary name back.
        let reversed = FileChange {
            new_file: change.kept_file.clone(),
            kept_file: change.new_file.clone(),
            old: change.new,
            new: change.old,
            ..change.clone()
        };
        self.writer.put_in_place(&reversed, true)?;
        self.retire_created_file(change).map(|()| true)
    }

    /// Gives the new file of a file that the save was creating the mark for a
    /// removed file. A later start then does not report the file as missing.
    fn retire_created_file(&mut self, change: &FileChange) -> Result<(), FailureReason<S::Error>> {
        if change.old.is_some() {
            return Ok(());
        }

        let found = keep_trying(self.steps, || self.steps.read(&change.new_file));
        let found =
            found.map_err(|error| FailureReason::Check(unreadable(&change.new_file, error)))?;

        let Some(contents) = found else {
            return Ok(());
        };

        let id = self.note.id;
        let old = Some(FileFingerprint::of(&contents));
        let removal = FileChange {
            kept_file: temporary_name(&change.name, id, REMOVED),
            ..change_with_temporary_names(&change.new_file, id, old, None, false)
        };
        self.writer.put_in_place(&removal, true)
    }

    /// Reads the old contents from the old file. If the old file does not have
    /// them, reads the copy.
    fn read_old_contents(&self, file: &NotedFile) -> Result<Vec<u8>, CheckFailure<S::Error>> {
        let kept_file = &file.change.kept_file;
        let copy = file.copy.as_ref().unwrap_or(kept_file);
        let is_old = |it: &Vec<u8>| Some(FileFingerprint::of(it)) == file.change.old;

        for path in [kept_file, copy] {
            let contents = self.steps.read(path);
            let contents = contents.map_err(|error| unreadable(path, error))?;

            if let Some(contents) = contents.filter(is_old) {
                return Ok(contents);
            }
        }

        Err(changed(copy))
    }

    /// Renames the note. A later save can then start.
    fn rename_note(&mut self) -> Result<(), FailureReason<S::Error>> {
        let id = self.note.id;
        let old = Some(FileFingerprint::of(&self.note_contents));
        let renamed = FileChange {
            kept_file: temporary_name(self.note_path, id, ENDED),
            ..change_with_temporary_names(self.note_path, id, old, None, false)
        };
        // If a save stopped while it wrote the note, a file with this name may
        // be left over.
        self.writer.remove(vec![renamed.new_file.clone()]);
        self.writer.put_in_place(&renamed, true)
    }
}
