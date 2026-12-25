//! Deletes what an ended save left behind. Section 2 of
//! `docs/architecture/0007-saving-changes-to-a-layout.md` lists the steps that
//! end a save. This module does step 5 of ending a save.
//!
//! TODO: Give a changed old file of the home program its real name back.
//! `end_save` has to be able to end such a save first.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::{read_existing, read_note};
use crate::save::{Writer, list_temporary_files};
use crate::temporary_name::{ENDED, TemporaryName};
use crate::{FailureReason, FileFingerprint, FileSteps, LeftBehind, SaveNote};

/// Lists what a call to [`clean_up_ended_save`] left on the disk.
#[derive(Debug)]
pub struct CleanedUp<E> {
    /// Each temporary file that holds unexpected contents. These files stay in
    /// place. Show their names to the person.
    pub unknown: Vec<PathBuf>,
    /// The files that could not be removed. If this list has a temporary file,
    /// the renamed note stays too. Call [`clean_up_ended_save`] again later.
    pub left_behind: LeftBehind<E>,
}

/// Deletes the temporary files of one ended save. Then deletes its renamed
/// note. First write that note's changes to disk. Call this function only if no
/// other install holds the in-use mark. A missing note means nothing to do.
///
/// # Errors
///
/// Returns a [`FailureReason`] if `ended_note` is not the name of a renamed
/// note. If the function cannot read the note, a temporary file, or the folder
/// of one, it returns a failure too. In each of these cases, the function
/// deletes nothing. After an interruption or a failure, call this again.
pub fn clean_up_ended_save<S: FileSteps>(
    steps: &S,
    ended_note: &Path,
) -> Result<CleanedUp<S::Error>, FailureReason<S::Error>> {
    let Some(renamed) = TemporaryName::parse(ended_note).filter(|it| it.mark == ENDED) else {
        return Err(FailureReason::NotEndedNote(ended_note.to_owned()));
    };
    let mut cleaned = CleanedUp {
        unknown: Vec::new(),
        left_behind: Vec::new(),
    };

    let Some((note, note_contents)) = read_note(steps, ended_note)? else {
        return Ok(cleaned);
    };

    // Someone may have copied the note of another save to this name.
    if note.id != renamed.id {
        return Err(FailureReason::NotEndedNote(ended_note.to_owned()));
    }

    let mut files = list_temporary_files(steps, &folders_of(&note, &renamed.name))?;
    files.retain(|file| file.id == note.id && file.mark != ENDED);
    let mut spare = Vec::new();

    for TemporaryName { path, name, .. } in files {
        let Some(contents) = read_existing(steps, &path)? else {
            continue;
        };

        let mut shown = shown_contents(&note, &name);

        // A save can stop while it writes the note.
        if name == renamed.name {
            shown.push(FileFingerprint::of(&note_contents));
        }

        if shown.contains(&FileFingerprint::of(&contents)) {
            spare.push(path);
        } else {
            cleaned.unknown.push(path);
        }
    }

    let mut writer = Writer::new(steps, note.id);
    writer.remove(spare);

    // A later call needs the note to tell what these files hold.
    if writer.left_behind.is_empty() {
        writer.remove(vec![ended_note.to_owned()]);
    }

    cleaned.left_behind = writer.left_behind;
    Ok(cleaned)
}

/// Returns every folder that can hold a temporary file of the save.
fn folders_of(note: &SaveNote, note_path: &Path) -> BTreeSet<PathBuf> {
    let files = note.files.iter();
    let paths = files.flat_map(|file| [Some(&file.change.name), file.copy.as_ref()]);
    let paths = paths.flatten().map(PathBuf::as_path).chain([note_path]);
    paths.filter_map(Path::parent).map(Path::to_owned).collect()
}

/// Returns the fingerprints that the note gives for the file `name`.
fn shown_contents(note: &SaveNote, name: &Path) -> Vec<FileFingerprint> {
    let mut shown = Vec::new();

    for file in &note.files {
        if file.change.name == name {
            shown.extend(file.change.old.into_iter().chain(file.change.new));
        }

        if file.copy.as_deref() == Some(name) {
            shown.extend(file.change.old);
        }
    }

    shown
}
