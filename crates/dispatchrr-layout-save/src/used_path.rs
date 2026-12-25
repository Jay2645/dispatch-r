//! Before a save, checks whether any file or folder that Dispatch-R read has
//! changed.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use crate::FileFingerprint;
use crate::temporary_name::is_temporary;

/// A file or folder that Dispatch-R read to prepare a change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UsedPath {
    /// A file and the fingerprint that it had when Dispatch-R read it. If there
    /// was no such file, the fingerprint is `None`.
    File(PathBuf, Option<FileFingerprint>),
    /// A folder and the paths that were directly inside it when Dispatch-R read
    /// it. If there was no such folder, the list is `None`.
    Folder(PathBuf, Option<BTreeSet<PathBuf>>),
}

/// The files and folders that failed the check. `E` is the caller's error type.
#[derive(Debug)]
pub struct CheckFailure<E> {
    /// Each file and folder that changed after Dispatch-R read it.
    pub changed: Vec<PathBuf>,
    /// Each file and folder that could not be read, with the reason.
    pub unreadable: Vec<(PathBuf, E)>,
}

/// Checks that no file or folder has changed since Dispatch-R read it, apart
/// from temporary names. `read` returns a file's contents and `list` returns
/// the paths inside a folder. If nothing is at the path, both return `None`.
///
/// # Errors
///
/// Returns a [`CheckFailure`] if a file or folder changed or cannot be read.
pub fn check_unchanged<E>(
    used: &[UsedPath],
    read: impl Fn(&Path) -> Result<Option<Vec<u8>>, E>,
    list: impl Fn(&Path) -> Result<Option<Vec<PathBuf>>, E>,
) -> Result<(), CheckFailure<E>> {
    let mut failure = CheckFailure {
        changed: Vec::new(),
        unreadable: Vec::new(),
    };

    for used_path in used {
        let (path, is_same) = match used_path {
            UsedPath::File(path, before) => (path, is_same_file(read(path), *before)),
            UsedPath::Folder(path, before) => (path, is_same_folder(list(path), before.as_ref())),
        };

        match is_same {
            Ok(true) => {}
            Ok(false) => failure.changed.push(path.clone()),
            Err(error) => failure.unreadable.push((path.clone(), error)),
        }
    }

    if !failure.changed.is_empty() || !failure.unreadable.is_empty() {
        return Err(failure);
    }

    Ok(())
}

fn is_same_file<E>(
    now: Result<Option<Vec<u8>>, E>,
    before: Option<FileFingerprint>,
) -> Result<bool, E> {
    Ok(now?.as_deref().map(FileFingerprint::of) == before)
}

fn is_same_folder<E>(
    now: Result<Option<Vec<PathBuf>>, E>,
    before: Option<&BTreeSet<PathBuf>>,
) -> Result<bool, E> {
    let now = now?.map(|paths| without_temporary_names(&paths));
    Ok(now == before.map(without_temporary_names))
}

fn without_temporary_names<'a>(paths: impl IntoIterator<Item = &'a PathBuf>) -> BTreeSet<PathBuf> {
    let paths = paths.into_iter().filter(|path| !is_temporary(path));
    paths.cloned().collect()
}
