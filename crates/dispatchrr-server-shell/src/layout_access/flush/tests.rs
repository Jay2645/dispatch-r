//! Tests for the flush of a folder.

use std::io::ErrorKind;

use super::{flush_folder_of, open_folder, skip_if_unsupported};

#[test]
fn a_folder_that_cannot_be_flushed_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    open_folder(folder.path()).unwrap().sync_all().unwrap();
    flush_folder_of(&folder.path().join("layout.json")).unwrap();
    let missing = folder.path().join("missing/layout.json");
    let error = flush_folder_of(&missing).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NotFound);
}

// The manual page of `fsync(2)` lists `EINVAL` for a file that cannot be
// flushed. We also tried to flush a folder on a share that the program rclone
// (https://rclone.org/) had connected. That flush failed with `EOPNOTSUPP`.
#[cfg(unix)]
#[test]
fn only_a_share_that_cannot_flush_a_folder_is_not_an_error() {
    use rustix::io::Errno;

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

#[cfg(windows)]
#[test]
fn a_person_needs_only_the_right_to_add_files_on_windows() {
    let folder = tempfile::tempdir().unwrap();
    // Everyone (S-1-1-0) loses the right to write the attributes.
    let status = std::process::Command::new("icacls")
        .arg(folder.path())
        .args(["/deny", "*S-1-1-0:(WA,WEA)"])
        .status()
        .unwrap();
    assert!(status.success());
    open_folder(folder.path()).unwrap().sync_all().unwrap();
}

// See https://learn.microsoft.com/windows/win32/debug/system-error-codes for
// the meaning of each error code.
#[cfg(windows)]
#[test]
fn only_a_folder_that_cannot_be_flushed_is_not_an_error_on_windows() {
    for error in [1, 5, 50, 87] {
        skip_if_unsupported(Err(std::io::Error::from_raw_os_error(error))).unwrap();
    }

    // These Windows error codes mean a failed write, a device that is not
    // ready, a full disk, or a lost network connection.
    for other in [29, 21, 112, 64] {
        let error = std::io::Error::from_raw_os_error(other);
        skip_if_unsupported(Err(error)).unwrap_err();
    }
}
