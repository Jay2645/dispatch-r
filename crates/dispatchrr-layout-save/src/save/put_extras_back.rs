//! Puts back the files of the extras that an interrupted write left missing.
//! See section 2 of `docs/architecture/0007-saving-changes-to-a-layout.md` for
//! the rules.
//!
//! To put a file back, the code gives the old file its real name. The recovery
//! of an unfinished save may still need the other temporary files, so the code
//! leaves them in the folder. It reports each temporary file that is marked as
//! old or new.

use std::collections::{BTreeMap, BTreeSet};
use std::iter::once;
use std::path::{Path, PathBuf};

use super::recover::read_note;
use super::{changed, keep_trying, list_temporary_files, look_for_a_while, unreadable};
use crate::temporary_name::{NEW, OLD, REMOVED, TemporaryName, temporary_name};
use crate::{FailureReason, FileChange, FileFingerprint, FileSteps, LeftBehind, Outcome};

/// Describes a file of the extras that an interrupted write left missing. The
/// folder still holds that file under temporary names.
#[derive(Debug, PartialEq, Eq)]
pub struct MissingFile<E> {
    /// The real name of the file.
    pub name: PathBuf,
    /// If an old file was put back, this is the temporary name that it had. If
    /// none was put back, this is `None`.
    pub put_back: Option<PathBuf>,
    /// Every temporary file that was marked as old or new. The list includes
    /// `put_back`.
    pub temporary_files: Vec<PathBuf>,
    /// If an old file was put back but still has its temporary name too, this
    /// lists that temporary name.
    pub left_behind: LeftBehind<E>,
}

/// A folder could not be read, or a file could not be put back.
#[derive(Debug)]
pub struct PutBackFailure<E> {
    /// What went wrong. Each reason names its file or folder.
    pub reasons: Vec<FailureReason<E>>,
    /// Every file that was found to be missing. The list includes the files
    /// that were put back.
    pub missing: Vec<MissingFile<E>>,
}

/// Puts back missing files in these `folders` of the extras. It leaves a file
/// in the note at `note_path` to [`recover`](super::recover). Call this only if
/// no other install holds the in-use mark.
///
/// # Errors
///
/// Returns a [`PutBackFailure`] if a folder or the note cannot be read, or a
/// file cannot be put back. If a folder or the note cannot be read, the
/// function stops before it renames any file. If one file cannot be put back,
/// the function still puts back the others.
pub fn put_extras_back<S: FileSteps>(
    steps: &S,
    folders: &BTreeSet<PathBuf>,
    note_path: &Path,
) -> Result<Vec<MissingFile<S::Error>>, PutBackFailure<S::Error>> {
    let mut missing = Vec::new();
    let mut reasons = Vec::new();
    let mut files_by_name = BTreeMap::<_, Vec<_>>::new();

    match list_temporary_files(steps, folders) {
        Ok(files) => {
            for file in files.into_iter().filter(|file| file.mark != REMOVED) {
                let same_name = files_by_name.entry(file.name.clone());
                same_name.or_default().push(file);
            }
        }
        Err(reason) => reasons.push(reason),
    }

    // A note that was never completed leaves a temporary file of its own.
    files_by_name.remove(note_path);

    // The recovery of an unfinished save deals with every file in its note.
    if !files_by_name.is_empty() {
        let note = read_note(steps, note_path).map_err(|reason| PutBackFailure {
            reasons: vec![reason],
            missing: Vec::new(),
        })?;
        let noted = note.iter().flat_map(|(note, _)| &note.files);

        for path in noted.flat_map(|file| once(&file.change.name).chain(&file.copy)) {
            files_by_name.remove(path);
        }
    }

    for (name, files) in files_by_name {
        match look_for_a_while(steps, || Ok(steps.read(&name)?.is_some())) {
            Ok(true) => {}
            Ok(false) => {
                let (file, reason) = put_back(steps, name, &files);
                missing.push(file);
                reasons.extend(reason);
            }
            Err(error) => reasons.push(FailureReason::Check(unreadable(&name, error))),
        }
    }

    if !reasons.is_empty() {
        return Err(PutBackFailure { reasons, missing });
    }

    Ok(missing)
}

type PutBackResult<E> = Result<LeftBehind<E>, FailureReason<E>>;

/// Returns a description of the missing file. If the old file could not be put
/// back, this function also returns the reason.
fn put_back<S: FileSteps>(
    steps: &S,
    name: PathBuf,
    files: &[TemporaryName],
) -> (MissingFile<S::Error>, Option<FailureReason<S::Error>>) {
    let mut missing = MissingFile {
        name,
        put_back: None,
        temporary_files: files.iter().map(|file| file.path.clone()).collect(),
        left_behind: Vec::new(),
    };

    let Some(old_file) = choose_old_file(files) else {
        return (missing, None);
    };

    match give_name_back(steps, old_file) {
        Ok(left_behind) => {
            missing.put_back = Some(old_file.path.clone());
            missing.left_behind = left_behind;
            (missing, None)
        }
        Err(reason) => (missing, Some(reason)),
    }
}

/// If there are several old files, looks beside each one for a new file from
/// the same write. Picks an old file only if exactly one has such a new file.
fn choose_old_file(files: &[TemporaryName]) -> Option<&TemporaryName> {
    let mut old_files: Vec<_> = files.iter().filter(|file| file.mark == OLD).collect();

    if old_files.len() > 1 {
        let new_files = files.iter().filter(|file| file.mark == NEW);
        let stopped: Vec<_> = new_files.map(|file| file.id).collect();
        old_files.retain(|file| stopped.contains(&file.id));
    }

    match old_files.as_slice() {
        [only] => Some(only),
        _ => None,
    }
}

/// Puts the old file back with the same step that a save uses to create a file.
/// In that step, the old file is used where a save would use its new file.
fn give_name_back<S: FileSteps>(steps: &S, old_file: &TemporaryName) -> PutBackResult<S::Error> {
    let path = &old_file.path;
    let read = || match steps.read(path) {
        Ok(contents) => contents.ok_or_else(|| changed(path)),
        Err(error) => Err(unreadable(path, error)),
    };
    let contents = keep_trying(steps, read).map_err(FailureReason::Check)?;
    let change = FileChange {
        name: old_file.name.clone(),
        new_file: path.clone(),
        // The step that creates a file still asks for a name under which to
        // keep an old file, although there is no old file here. The name with
        // the removed mark is free, because no write gives one file both the
        // old mark and the removed mark.
        kept_file: temporary_name(&old_file.name, old_file.id, REMOVED),
        old: None,
        new: Some(FileFingerprint::of(&contents)),
    };

    match change.make(steps) {
        Outcome::Done => Ok(Vec::new()),
        Outcome::DoneWithoutCleanup(error) => Ok(vec![(change.new_file, error)]),
        outcome => Err(FailureReason::NotInPlace(change.name, outcome)),
    }
}
