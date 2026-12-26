//! Puts one new file in place and keeps the old file beside it.
//!
//! Dispatch-R never renames the new file onto the old file. If another program
//! has the old file open, a network share can refuse such a rename. On some
//! versions of Linux, the old file is then deleted although the share refused
//! the rename.
//!
//! A temporary name is the file's name with an ending added after it. The
//! ending is new for each write, so no temporary name is used twice. A home
//! program can take a file for one of its own by the end of the name, so the
//! ending must not be one that a home program reads, such as `.xml`.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{FileFingerprint, FileSteps};

/// Dispatch-R tries this many steps to make a change, and then this many to put
/// the old file back. A try that has to wait takes about half a second.
pub(crate) const MOST_STEPS: usize = 6;

/// One file that a save creates, replaces, or removes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileChange {
    /// The file's name in the layout.
    pub name: PathBuf,
    /// The temporary name of the new file. The caller has already written the
    /// whole file.
    pub new_file: PathBuf,
    /// A temporary name for the old file, which stays in the same folder. No
    /// file has this name yet. The ending of the name marks the old file.
    pub kept_file: PathBuf,
    /// The fingerprint of the old file. If the save creates the file, the
    /// fingerprint is `None`.
    pub old: Option<FileFingerprint>,
    /// The fingerprint of the new file. If the save removes the file, the
    /// fingerprint is `None`.
    pub new: Option<FileFingerprint>,
}

/// The result of a [`FileChange`].
#[must_use]
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome<E> {
    /// The change is made. The old file now has the name `kept_file`.
    Done,
    /// The change is made, but a temporary file could not be renamed or
    /// removed. Read both `new_file` and `kept_file`. Either one may hold the
    /// old file or another program's file.
    DoneWithoutCleanup(E),
    /// Another program changed or removed the file, and its change is left as
    /// it is. The old file or the new file may still be at `new_file` or
    /// `kept_file`.
    ChangedByAnotherProgram,
    /// Another file already has the name `kept_file`.
    KeptNameInUse,
    /// The steps kept failing. No contents are lost. If the old file could not
    /// be moved back, the old file is still at `kept_file`.
    GaveUp(E),
    /// Another program changed the old file, and the steps to give that file
    /// its name back kept failing. The changed file is still at `new_file` or
    /// `kept_file`, so the caller must not remove either file.
    ChangedFileNotReturned(E),
    /// The files could not be read at the end, or their folder could not be
    /// flushed to the disk. The change may be made. Read `new_file` and
    /// `kept_file` before you remove them. They may hold files that are needed.
    StateUnknown(E),
}

/// The current fingerprints of the files called `name`, `new_file`, and
/// `kept_file`.
pub(crate) struct Found {
    pub(crate) name: Option<FileFingerprint>,
    pub(crate) new_file: Option<FileFingerprint>,
    pub(crate) kept_file: Option<FileFingerprint>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    SwapInNewFile,
    MoveOldFileAside,
    PutNewFile,
    PutKeptFileBack,
    /// After a swap, the old file has the temporary name of the new file.
    NameOldFile,
    /// Another program changed the old file. The step is the same as for
    /// `NameOldFile`.
    NameChangedFile,
    ReturnChangedFile,
    /// The file under the real name is gone, and the old file that another
    /// program changed still has the temporary name of the new file.
    PutSwappedFileBack,
    RemoveSpareNewName,
    RemoveSpareKeptName,
    /// A network share can report a file as missing although the file is there.
    LookAgain,
    StopDone,
    StopChanged,
    StopKeptNameInUse,
}

impl FileChange {
    /// Makes the change. Before each step, Dispatch-R looks at the files to
    /// decide what to do next. A step can work and still report an error.
    pub fn make<S: FileSteps>(&self, steps: &S) -> Outcome<S::Error> {
        let mut last_error = None;

        for tries in 0..2 * MOST_STEPS {
            // In the second half of the tries, Dispatch-R only puts files back.
            let giving_up = tries >= MOST_STEPS;

            let result = match self.next(steps) {
                // A step can move a file and then fail to flush its folder.
                Ok(Next::StopDone) => match steps.flush_folder_of(&self.name) {
                    Ok(()) => return Outcome::Done,
                    Err(error) => Err(error),
                },
                Ok(Next::StopChanged) => return Outcome::ChangedByAnotherProgram,
                Ok(Next::StopKeptNameInUse) => return Outcome::KeptNameInUse,
                Ok(Next::PutNewFile) if giving_up && self.old.is_some() => {
                    self.take(Next::PutKeptFileBack, steps)
                }
                Ok(
                    Next::SwapInNewFile
                    | Next::MoveOldFileAside
                    | Next::PutNewFile
                    | Next::RemoveSpareNewName
                    | Next::NameOldFile,
                ) if giving_up => break,
                Ok(next) => self.take(next, steps),
                Err(error) => Err(error),
            };

            if let Err(error) = result {
                last_error = Some(error);
                steps.wait();
            }
        }

        // If no step reported an error, another program removed the file or
        // kept changing it. The code also gets here if a share still reports
        // the files as missing after a finished swap.
        let Some(error) = last_error else {
            return Outcome::ChangedByAnotherProgram;
        };

        self.report(steps, error)
    }

    /// Reads the files once more to tell the caller how they were left.
    fn report<S: FileSteps>(&self, steps: &S, error: S::Error) -> Outcome<S::Error> {
        let Ok(found) = self.find(steps) else {
            return Outcome::StateUnknown(error);
        };

        match self.choose(&found) {
            Next::StopDone => match steps.flush_folder_of(&self.name) {
                Ok(()) => Outcome::Done,
                Err(error) => Outcome::StateUnknown(error),
            },
            Next::StopKeptNameInUse => Outcome::KeptNameInUse,
            Next::StopChanged | Next::LookAgain => Outcome::ChangedByAnotherProgram,
            Next::RemoveSpareNewName | Next::NameOldFile => {
                match steps.flush_folder_of(&self.name) {
                    Ok(()) => Outcome::DoneWithoutCleanup(error),
                    Err(error) => Outcome::StateUnknown(error),
                }
            }
            // A changed file has its name back and also still has `kept_file`.
            Next::RemoveSpareKeptName if found.name != self.old => Outcome::ChangedByAnotherProgram,
            _ if self.has_another_file(&found) => Outcome::ChangedFileNotReturned(error),
            _ => Outcome::GaveUp(error),
        }
    }

    /// Returns true if a temporary name has a file that is neither the old file
    /// nor the new file.
    fn has_another_file(&self, found: &Found) -> bool {
        self.is_unknown(found.new_file) || self.is_unknown(found.kept_file)
    }

    /// Returns true if `file` has unexpected contents.
    pub(crate) fn is_unknown(&self, file: Option<FileFingerprint>) -> bool {
        file.is_some() && file != self.old && file != self.new
    }

    /// Reads the files again. Returns true if a file under a temporary name has
    /// contents that another program wrote.
    pub(crate) fn finds_another_file<S: FileSteps>(&self, steps: &S) -> Result<bool, S::Error> {
        Ok(self.has_another_file(&self.find(steps)?))
    }

    fn next<S: FileSteps>(&self, steps: &S) -> Result<Next, S::Error> {
        Ok(self.choose(&self.find(steps)?))
    }

    pub(crate) fn find<S: FileSteps>(&self, steps: &S) -> Result<Found, S::Error> {
        let fingerprint = |file: &Path| -> Result<Option<FileFingerprint>, S::Error> {
            Ok(steps.read(file)?.as_deref().map(FileFingerprint::of))
        };

        Ok(Found {
            name: fingerprint(&self.name)?,
            new_file: fingerprint(&self.new_file)?,
            kept_file: fingerprint(&self.kept_file)?,
        })
    }

    fn choose(&self, found: &Found) -> Next {
        if found.name.is_none() {
            return self.choose_for_missing_name(found);
        }

        if found.name == self.new {
            return self.choose_for_new_file(found);
        }

        // After a move, the file can still have its old name as well.
        if found.name == found.kept_file {
            return Next::RemoveSpareKeptName;
        }

        if found.name == self.old && found.new_file.is_none() && self.new.is_some() {
            return Next::LookAgain;
        }

        if found.name != self.old || found.new_file != self.new {
            return Next::StopChanged;
        }

        // An earlier save may have left this file. With the file there,
        // Dispatch-R could not tell that a swap happened, and would remove the
        // old file.
        if found.kept_file.is_some() {
            return Next::StopKeptNameInUse;
        }

        if self.new.is_none() {
            return Next::MoveOldFileAside;
        }

        Next::SwapInNewFile
    }

    fn choose_for_missing_name(&self, found: &Found) -> Next {
        // A save that creates a file never moves a file to `kept_file`.
        if self.old.is_none() && found.kept_file.is_some() {
            return Next::StopKeptNameInUse;
        }

        let is_changed_old_file = found.new_file != self.new && found.new_file != self.old;

        if self.old.is_some() && found.new_file.is_some() && is_changed_old_file {
            return Next::PutSwappedFileBack;
        }

        if found.kept_file == self.old && self.new.is_none() {
            return Next::StopDone;
        }

        if found.kept_file == self.old && found.new_file == self.new {
            return Next::PutNewFile;
        }

        match found.kept_file {
            Some(_) => Next::PutKeptFileBack,
            None => Next::LookAgain,
        }
    }

    fn choose_for_new_file(&self, found: &Found) -> Next {
        let was_swapped = self.old.is_some() && found.kept_file.is_none();

        if was_swapped {
            return match found.new_file {
                None => Next::LookAgain,
                file if file == self.old => Next::NameOldFile,
                Some(_) => Next::NameChangedFile,
            };
        }

        if found.new_file.is_some() {
            return Next::RemoveSpareNewName;
        }

        if self.old.is_none() || found.kept_file == self.old {
            return Next::StopDone;
        }

        // Another program wrote the same contents as Dispatch-R. No file has to
        // move.
        if found.kept_file == self.new {
            return Next::StopChanged;
        }

        Next::ReturnChangedFile
    }

    fn take<S: FileSteps>(&self, next: Next, steps: &S) -> Result<(), S::Error> {
        match next {
            Next::SwapInNewFile => {
                if steps.exchange(&self.name, &self.new_file)? {
                    return Ok(());
                }

                // Reading files here would leave the name empty for longer.
                steps.move_aside(&self.name, &self.kept_file)?;
                steps.put_at_free_name(&self.new_file, &self.name)
            }
            Next::NameOldFile | Next::NameChangedFile => {
                steps.move_aside(&self.new_file, &self.kept_file)
            }
            Next::MoveOldFileAside => steps.move_aside(&self.name, &self.kept_file),
            Next::ReturnChangedFile => {
                if steps.exchange(&self.name, &self.kept_file)? {
                    return Ok(());
                }

                steps.move_aside(&self.name, &self.new_file)?;
                steps.put_at_free_name(&self.kept_file, &self.name)?;
                steps.move_aside(&self.new_file, &self.kept_file)
            }
            Next::PutNewFile | Next::PutSwappedFileBack => {
                steps.put_at_free_name(&self.new_file, &self.name)
            }
            Next::PutKeptFileBack => steps.put_at_free_name(&self.kept_file, &self.name),
            Next::RemoveSpareNewName => steps.remove(&self.new_file),
            Next::RemoveSpareKeptName => steps.remove(&self.kept_file),
            Next::LookAgain => {
                steps.wait();
                Ok(())
            }
            Next::StopDone | Next::StopChanged | Next::StopKeptNameInUse => Ok(()),
        }
    }
}
