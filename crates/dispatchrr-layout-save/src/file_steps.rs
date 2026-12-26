//! The steps that a save uses to read and write files. The caller does the
//! reading and writing. This crate never opens a file.

use std::path::{Path, PathBuf};

/// Carries out one step on a layout's files. A step must refuse a path outside
/// the folders that a person approved. A step can report an error although it
/// worked, because the reply of a network share can get lost.
pub trait FileSteps {
    /// The reason that a step failed.
    type Error;

    /// Returns the contents of a file. If there is no such file, the result is
    /// `None`.
    ///
    /// # Errors
    ///
    /// Returns an error if the file exists but cannot be read.
    fn read(&self, file: &Path) -> Result<Option<Vec<u8>>, Self::Error>;

    /// Returns the paths directly inside a folder. If there is no such folder,
    /// the result is `None`.
    ///
    /// # Errors
    ///
    /// Returns an error if the folder exists but cannot be read.
    fn list(&self, folder: &Path) -> Result<Option<Vec<PathBuf>>, Self::Error>;

    /// Writes a new file in full, flushes it to the disk, and makes any missing
    /// folder first. If a file already has the name, the step must fail and
    /// leave that file as it is.
    ///
    /// # Errors
    ///
    /// Returns an error if the name is in use or the write fails. After an
    /// error, part of the new file may still be on the disk.
    fn write_new(&self, file: &Path, contents: &[u8]) -> Result<(), Self::Error>;

    /// Swaps two files in one step. Both names have a file the whole time. If
    /// the disk or share cannot swap files, the result is `Ok(false)`.
    ///
    /// # Errors
    ///
    /// Returns an error if the swap failed or if no reply came back.
    fn exchange(&self, one: &Path, other: &Path) -> Result<bool, Self::Error>;

    /// Gives a file one of Dispatch-R's temporary names in the same folder.
    /// Another program may have the file open. If a file already has the new
    /// name, the step must fail and leave that file as it is.
    ///
    /// # Errors
    ///
    /// Returns an error if the move failed or if no reply came back.
    fn move_aside(&self, file: &Path, unused_name: &Path) -> Result<(), Self::Error>;

    /// Moves a file to a name that other programs use, and fails if the name is
    /// taken. A step that uses a hard link also removes the old name, because a
    /// share can refuse to read a file that has two names.
    ///
    /// # Errors
    ///
    /// Returns an error if the name is in use, if the move failed, or if no
    /// reply came back. After an error, the file may have both the old and the
    /// new name.
    fn put_at_free_name(&self, file: &Path, name: &Path) -> Result<(), Self::Error>;

    /// Removes a temporary name or the note of a save. If the name is already
    /// gone, the step succeeds.
    ///
    /// # Errors
    ///
    /// Returns an error if the name is still there or if no reply came back.
    fn remove(&self, file: &Path) -> Result<(), Self::Error>;

    /// Writes the contents of a file again and flushes them to the disk.
    /// `contents` is what the file already holds.
    ///
    /// # Errors
    ///
    /// Returns an error if there is no such file, or if its contents may not be
    /// on the disk.
    fn write_again(&self, file: &Path, contents: &[u8]) -> Result<(), Self::Error>;

    /// Flushes the folder of a file to the disk. The names in the folder then
    /// survive a power cut. If there is no such folder, or if the disk or share
    /// cannot flush a folder, the step succeeds.
    ///
    /// # Errors
    ///
    /// Returns an error if the names may not be on the disk.
    fn flush_folder_of(&self, file: &Path) -> Result<(), Self::Error>;

    /// Waits about half a second before the files are looked at again. A
    /// network share can give a wrong answer for more than a second after a
    /// move.
    fn wait(&self);
}
