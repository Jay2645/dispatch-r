//! Swaps and moves files on Linux and macOS.

use std::fs;
use std::io::{self, ErrorKind};
use std::path::Path;

use rustix::fs::{CWD, RenameFlags, renameat_with};
use rustix::io::Errno;

use crate::layout_access::if_present;

/// Swaps two files. If the disk cannot swap files, the result is `false`.
pub(in crate::layout_access) fn exchange(one: &Path, other: &Path) -> io::Result<bool> {
    is_swapped(renameat_with(CWD, one, CWD, other, RenameFlags::EXCHANGE))
}

/// Moves a file. If another file has the new name, this function gives an
/// error.
pub(in crate::layout_access) fn move_to_free_name(from: &Path, to: &Path) -> io::Result<()> {
    let moved = renameat_with(CWD, from, CWD, to, RenameFlags::NOREPLACE);
    link_if_unsupported(moved, from, to)
}

fn is_swapped(swapped: Result<(), Errno>) -> io::Result<bool> {
    match swapped {
        Ok(()) => Ok(true),
        Err(error) if is_unsupported(error) => Ok(false),
        Err(error) => Err(error.into()),
    }
}

// Making a hard link fails if the new name is in use.
fn link_if_unsupported(moved: Result<(), Errno>, from: &Path, to: &Path) -> io::Result<()> {
    match moved {
        Err(error) if is_unsupported(error) => {}
        result => return Ok(result?),
    }

    let linked = fs::hard_link(from, to);

    if linked.as_ref().is_err_and(allows_no_links) {
        return check_and_rename(from, to);
    }

    linked?;
    fs::remove_file(from)
}

// If another program saves a file under the new name after the check and before
// the rename, that file is lost. Section 2 of
// docs/architecture/0007-saving-changes-to-a-layout.md accepts this risk for a
// folder that allows neither of the other ways.
fn check_and_rename(from: &Path, to: &Path) -> io::Result<()> {
    if if_present(fs::symlink_metadata(to))?.is_some() {
        return Err(ErrorKind::AlreadyExists.into());
    }

    fs::rename(from, to)
}

// If a disk or a network share cannot swap files, or cannot check that a new
// name is free, Linux gives `EINVAL`. The other three errors mean that the step
// does not exist on this system or disk.
fn is_unsupported(error: Errno) -> bool {
    [Errno::INVAL, Errno::NOSYS, Errno::NOTSUP, Errno::OPNOTSUPP].contains(&error)
}

// If a disk does not support hard links, Linux gives `EPERM`. Many USB sticks
// use the FAT format, which does not support them.
fn allows_no_links(error: &io::Error) -> bool {
    let error = Errno::from_io_error(error);
    error.is_some_and(|error| error == Errno::PERM || is_unsupported(error))
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::io::{Error, ErrorKind};
    use std::path::Path;

    use rustix::io::Errno;

    use super::{allows_no_links, check_and_rename, is_swapped, link_if_unsupported};

    // The manual page of `rename(2)` lists `EINVAL` for a disk that cannot swap
    // files.
    #[test]
    fn a_disk_that_cannot_swap_files_is_not_an_error() {
        assert!(is_swapped(Ok(())).unwrap());
        assert!(!is_swapped(Err(Errno::INVAL)).unwrap());
        let error = is_swapped(Err(Errno::ACCESS)).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
    }

    #[test]
    fn the_other_ways_to_move_a_file_refuse_a_name_that_is_in_use() {
        for move_file in [
            |from: &Path, to: &Path| link_if_unsupported(Err(Errno::INVAL), from, to),
            check_and_rename,
        ] {
            let folder = tempfile::tempdir().unwrap();
            let [from, to] = ["new.json", "cars.json"].map(|name| folder.path().join(name));
            fs::write(&from, "new").unwrap();
            fs::write(&to, "theirs").unwrap();

            let error = move_file(&from, &to).unwrap_err();
            assert_eq!(error.kind(), ErrorKind::AlreadyExists);
            assert_eq!(fs::read_to_string(&from).unwrap(), "new");
            assert_eq!(fs::read_to_string(&to).unwrap(), "theirs");

            fs::remove_file(&to).unwrap();
            move_file(&from, &to).unwrap();
            assert!(!from.exists());
            assert_eq!(fs::read_to_string(&to).unwrap(), "new");
        }
    }

    #[test]
    fn a_move_that_failed_for_another_reason_is_not_tried_in_another_way() {
        let folder = tempfile::tempdir().unwrap();
        let [from, to] = ["new.json", "cars.json"].map(|name| folder.path().join(name));
        fs::write(&from, "new").unwrap();

        let error = link_if_unsupported(Err(Errno::ACCESS), &from, &to).unwrap_err();
        assert_eq!(error.kind(), ErrorKind::PermissionDenied);
        assert!(from.exists() && !to.exists());
    }

    // The manual page of `link(2)` lists `EPERM` for a disk that has no hard
    // links.
    #[test]
    fn only_some_errors_mean_that_a_disk_has_no_hard_links() {
        for (error, expected) in [
            (Errno::PERM, true),
            (Errno::OPNOTSUPP, true),
            (Errno::EXIST, false),
            (Errno::ACCESS, false),
        ] {
            assert_eq!(allows_no_links(&Error::from(error)), expected, "{error}");
        }
    }
}
