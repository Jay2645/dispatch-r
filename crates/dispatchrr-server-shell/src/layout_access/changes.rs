//! Writes and removes files in a layout's `dispatch-r` folder. Only Dispatch-R
//! uses that folder. If a file is outside the folder, this code refuses to
//! change it.
//!
//! The [cap-std](https://github.com/bytecodealliance/cap-std) crate can also
//! keep a program inside one folder. We do not use cap-std here, because it
//! follows a link that stays inside the folder. A save replaces and removes
//! files by name. If a name belonged to a link, the save could change the wrong
//! file.

use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

use super::free_name::{exchange, move_to_free_name};
use super::{AccessError, LayoutAccess, has_name_windows_trims, if_present, is_inside};

const EXTRAS_FOLDER: &str = "dispatch-r";

impl LayoutAccess {
    /// Writes a new file and flushes it to the disk. If a folder between the
    /// layout's folder and the file is missing, this function makes that folder
    /// first.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the file is outside `dispatch-r`, if there
    /// is a link at `dispatch-r` or below it, if something already has that
    /// name, or if the write fails. If the write fails, part of the new file
    /// may be left on the disk.
    pub fn write_new(&self, file: &Path, contents: &[u8]) -> Result<(), AccessError> {
        let found = self.find_to_change(file)?;
        write_and_flush(&found, contents).map_err(|error| unwritable(file, error))
    }

    /// Writes the contents of a file again and flushes them to the disk.
    /// `contents` is what the file already holds.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the file is outside `dispatch-r`, if there
    /// is a link at `dispatch-r` or below it, if the file is missing, or if the
    /// write fails.
    pub fn write_again(&self, file: &Path, contents: &[u8]) -> Result<(), AccessError> {
        let found = self.find_to_change(file)?.file;
        write_over(&found, contents).map_err(|error| unwritable(file, error))
    }

    /// Removes a file. If the file is already gone, this function succeeds.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the file is outside `dispatch-r`, if there
    /// is a link at `dispatch-r` or below it, or if the file cannot be removed.
    pub fn remove(&self, file: &Path) -> Result<(), AccessError> {
        let found = self.find_to_change(file)?;
        remove_and_flush(&found.file).map_err(|error| unwritable(file, error))
    }

    /// Swaps two files in one step. If the disk or the share cannot swap files,
    /// the result is `Ok(false)` and both files stay as they were.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if a file is outside `dispatch-r`, if there
    /// is a link at `dispatch-r` or below it, or if the swap fails.
    pub fn exchange(&self, one: &Path, other: &Path) -> Result<bool, AccessError> {
        let found_one = self.find_to_change(one)?.file;
        let found_other = self.find_to_change(other)?.file;
        exchange_and_flush(&found_one, &found_other).map_err(|error| unwritable(one, error))
    }

    /// Gives a file a new name. If another file already has the new name,
    /// neither file changes.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if a name is outside `dispatch-r`, if there
    /// is a link at `dispatch-r` or below it, if another file has the new name,
    /// or if the move fails. If the move fails halfway, the file can have both
    /// the old name and the new name.
    pub fn rename(&self, file: &Path, free_name: &Path) -> Result<(), AccessError> {
        let from = self.find_to_change(file)?.file;
        let to = self.find_to_change(free_name)?.file;
        rename_and_flush(&from, &to).map_err(|error| unwritable(file, error))
    }

    /// Flushes the folder of a file to the disk. If there is no such folder, or
    /// if the disk or the share cannot flush a folder, this function succeeds.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the file is outside `dispatch-r`, if there
    /// is a link at `dispatch-r` or below it, or if the flush fails.
    pub fn flush_folder_of(&self, file: &Path) -> Result<(), AccessError> {
        let found = self.find_to_change(file)?.file;
        let flushed = if_present(flush_folder_of(&found)).map(drop);
        flushed.map_err(|error| unwritable(file, error))
    }

    // This function follows the links in the path of the layout's folder. A
    // person may use such a link to open the layout. Dispatch-R never makes a
    // link in `dispatch-r`. If this function finds a link there, it refuses the
    // link. The link could lead to one of the home program's files.
    fn find_to_change(&self, file: &Path) -> Result<FileToChange, AccessError> {
        let extras = self.layout_folder.join(EXTRAS_FOLDER);

        let Ok(inside) = file.strip_prefix(&extras) else {
            return Err(AccessError::NotOurs(file.to_owned()));
        };

        if inside.as_os_str().is_empty() || !is_inside(&extras, file) {
            return Err(AccessError::NotOurs(file.to_owned()));
        }

        if cfg!(windows) && windows_reads_differently(inside) {
            let error = io::Error::other("Windows would use a different name");
            return Err(unwritable(file, error));
        }

        // If the layout's drive is not connected, the layout's folder may be
        // missing. If we made that folder, the new file would be on the wrong
        // drive.
        //
        // TODO: Before a save starts, check that the folder still holds the
        // layout. If a network share is not connected, Linux can show an empty
        // folder in its place. A change would then be saved in that empty
        // folder.
        let Some(layout) = self.find(&self.layout_folder)? else {
            let error = io::Error::new(ErrorKind::NotFound, "the layout's folder is missing");
            return Err(unwritable(file, error));
        };

        let mut found = FileToChange {
            folders: Vec::new(),
            file: layout.join(EXTRAS_FOLDER),
        };
        refuse_link(file, &found.file)?;

        for name in inside {
            let next = found.file.join(name);
            refuse_link(file, &next)?;
            found.folders.push(found.file);
            found.file = next;
        }

        Ok(found)
    }
}

struct FileToChange {
    /// The list has every folder on the way to the file. The first folder in
    /// the list is `dispatch-r`.
    folders: Vec<PathBuf>,
    file: PathBuf,
}

// On Windows, `layout.json:a` is extra data stored with the file `layout.json`.
fn windows_reads_differently(path: &Path) -> bool {
    has_name_windows_trims(path) || path.to_string_lossy().contains(':')
}

fn refuse_link(asked: &Path, path: &Path) -> Result<(), AccessError> {
    let metadata = if_present(fs::symlink_metadata(path));
    let metadata = metadata.map_err(|error| unwritable(asked, error))?;

    if metadata.is_some_and(|metadata| metadata.is_symlink()) {
        let message = format!(
            "{} is a link, and Dispatch-R does not change files through a link",
            path.display()
        );
        return Err(unwritable(asked, io::Error::other(message)));
    }

    Ok(())
}

fn write_and_flush(found: &FileToChange, contents: &[u8]) -> io::Result<()> {
    for folder in &found.folders {
        let made = fs::create_dir(folder);

        if made.is_err() && !folder.is_dir() {
            return made;
        }

        // Flush a folder that was already there too. An earlier try may have
        // made that folder, but the flush may have gone wrong.
        flush_folder_of(folder)?;
    }

    let mut new_file = File::create_new(&found.file)?;
    new_file.write_all(contents)?;
    new_file.sync_all()?;
    flush_folder_of(&found.file)
}

fn remove_and_flush(file: &Path) -> io::Result<()> {
    if_present(fs::remove_file(file))?;
    // If the last try removed the file but could not flush the folder, the
    // folder still has to be flushed. The folder may be missing too.
    if_present(flush_folder_of(file)).map(drop)
}

fn exchange_and_flush(one: &Path, other: &Path) -> io::Result<bool> {
    if !exchange(one, other)? {
        return Ok(false);
    }

    flush_folder_of(one)?;
    flush_folder_of(other)?;
    Ok(true)
}

// The file keeps its length during the write. If the program stops partway, the
// file still holds the same contents.
fn write_over(file: &Path, contents: &[u8]) -> io::Result<()> {
    let mut opened = OpenOptions::new().write(true).open(file)?;
    opened.write_all(contents)?;
    opened.sync_all()
}

fn rename_and_flush(from: &Path, to: &Path) -> io::Result<()> {
    move_to_free_name(from, to)?;
    // Flush the folder with the new name first. If the power fails before the
    // other folder is flushed, the file still has at least one name.
    flush_folder_of(to)?;
    flush_folder_of(from)
}

// If the power fails before a folder is flushed, a new file in it can be gone
// on Unix. A removed file can come back. We skip this step on Windows, because
// `File::open` cannot open a folder there.
fn flush_folder_of(path: &Path) -> io::Result<()> {
    if cfg!(windows) {
        return Ok(());
    }

    let folder = path.parent().unwrap_or(path);
    skip_if_unsupported(File::open(folder)?.sync_all())
}

// Some network shares do not let a program flush a folder. Dispatch-R still
// saves there. Section 2 of
// docs/architecture/0007-saving-changes-to-a-layout.md lists what a power cut
// can undo on such a share.
fn skip_if_unsupported(flushed: io::Result<()>) -> io::Result<()> {
    match flushed {
        Err(error)
            if matches!(
                error.kind(),
                ErrorKind::Unsupported | ErrorKind::InvalidInput
            ) =>
        {
            Ok(())
        }
        result => result,
    }
}

fn unwritable(path: &Path, error: io::Error) -> AccessError {
    AccessError::Unwritable(path.to_owned(), error)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::windows_reads_differently;

    #[cfg(unix)]
    #[test]
    fn a_folder_that_cannot_be_flushed_is_an_error() {
        use super::flush_folder_of;

        let folder = tempfile::tempdir().unwrap();
        flush_folder_of(&folder.path().join("layout.json")).unwrap();
        let missing = folder.path().join("missing/layout.json");
        let error = flush_folder_of(&missing).unwrap_err();
        assert_eq!(error.kind(), std::io::ErrorKind::NotFound);
    }

    // The manual page of `fsync(2)` lists `EINVAL` for a file that cannot be
    // flushed. In a trial on a share, a folder gave `EOPNOTSUPP`. The program
    // rclone (https://rclone.org/) had connected that share.
    #[cfg(unix)]
    #[test]
    fn only_a_share_that_cannot_flush_a_folder_is_not_an_error() {
        use rustix::io::Errno;

        use super::skip_if_unsupported;

        for error in [Errno::INVAL, Errno::OPNOTSUPP] {
            skip_if_unsupported(Err(error.into())).unwrap();
        }

        for other in [
            Errno::IO,
            Errno::NOSPC,
            Errno::DQUOT,
            Errno::STALE,
            Errno::ACCESS,
        ] {
            let error = skip_if_unsupported(Err(other.into())).unwrap_err();
            assert_eq!(error.raw_os_error(), Some(other.raw_os_error()));
        }
    }

    #[test]
    fn windows_changes_the_meaning_of_a_colon_and_of_a_dot_at_the_end() {
        for (name, expected) in [
            ("records/cars.json", false),
            ("records/cars.json:a", true),
            ("records::$INDEX_ALLOCATION/cars.json", true),
            ("records/cars.json.", true),
            ("records /cars.json", true),
        ] {
            assert_eq!(windows_reads_differently(Path::new(name)), expected);
        }
    }
}
