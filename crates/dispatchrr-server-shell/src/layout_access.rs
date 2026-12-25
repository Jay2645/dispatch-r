//! A storage module asks Dispatch-R for the files that it needs. This code
//! opens a file only if it is in one of the layout's folders. If the file is on
//! a network share, a person must approve the share first. If a person opens
//! the layout `\\server\club\layout`, the share `\\server\club` needs no
//! approval.
//!
//! A layout can have a link to any folder on this computer, and that link
//! should work. We do not use the
//! [cap-std](https://github.com/bytecodealliance/cap-std) crate because it
//! refuses a link to an absolute path. We do not use the
//! [strict-path](https://github.com/DK26/strict-path-rs) crate because it
//! follows a link before checking it. Following a link can contact another
//! computer.

use std::error::Error;
use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::{fmt, fs, io, path};

use crate::network_share::{NetworkShare, PathTarget};

// A link can point to another link. Linux follows at most this many links.
const MOST_LINKS: usize = 40;

/// Opens files only in the folders that a layout may use.
#[derive(Debug, Clone)]
pub struct LayoutAccess {
    layout_folder: PathBuf,
    other_folders: Vec<PathBuf>,
    approved: Vec<NetworkShare>,
}

/// Why a file or folder was not opened.
#[derive(Debug)]
pub enum AccessError {
    /// This path is outside the layout's folders.
    Outside(PathBuf),
    /// This path leads to another computer, and nobody has approved the share.
    /// If the path does not show which share it leads to, the share is `None`.
    /// A person cannot approve a share that Dispatch-R cannot name.
    NotApproved(PathBuf, Option<NetworkShare>),
    /// This file or folder could not be read.
    Unreadable(PathBuf, io::Error),
}

impl LayoutAccess {
    /// At first, the layout may use only the folder that the person opened.
    /// `approved` has the shares that a person approved on this computer. Never
    /// take these from the layout, because the layout can come from a stranger.
    pub fn new(layout_folder: PathBuf, approved: Vec<NetworkShare>) -> Self {
        Self {
            layout_folder,
            other_folders: Vec::new(),
            approved,
        }
    }

    /// The folder that the person opened.
    pub fn layout_folder(&self) -> &Path {
        &self.layout_folder
    }

    /// Sets the other folders that the layout may use. If you call this again,
    /// the new folders replace the old ones.
    pub fn set_other_folders(&mut self, folders: Vec<PathBuf>) {
        self.other_folders = folders;
    }

    /// Reads a whole file. Returns `None` if there is no such file.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the file may not be opened or cannot be
    /// read.
    pub fn read(&self, file: &Path) -> Result<Option<Vec<u8>>, AccessError> {
        let Some(found) = self.find(file)? else {
            return Ok(None);
        };

        if_present(fs::read(found)).map_err(|error| unreadable(file, error))
    }

    /// Lists the path of every file and folder directly inside a folder.
    /// Returns `None` if there is no such folder.
    ///
    /// # Errors
    ///
    /// Returns an [`AccessError`] if the folder may not be opened or cannot be
    /// read.
    pub fn list(&self, folder: &Path) -> Result<Option<Vec<PathBuf>>, AccessError> {
        let Some(found) = self.find(folder)? else {
            return Ok(None);
        };

        let entries = if_present(fs::read_dir(found)).map_err(|error| unreadable(folder, error))?;

        let Some(entries) = entries else {
            return Ok(None);
        };

        let paths = entries.map(|entry| Ok(folder.join(entry?.file_name())));
        let paths: io::Result<_> = paths.collect();
        paths.map(Some).map_err(|error| unreadable(folder, error))
    }

    // Follows every link in the path and returns the path of the real file or
    // folder. Returns `None` if part of the path is missing.
    fn find(&self, path: &Path) -> Result<Option<PathBuf>, AccessError> {
        let mut folders = self.other_folders.iter().chain([&self.layout_folder]);

        if !folders.any(|folder| is_inside(folder, path)) {
            return Err(AccessError::Outside(path.to_owned()));
        }

        follow_links(path, |target| self.check_network(path, target))
    }

    // A person already chose to open the layout's folder. If the path to that
    // folder names a network share, do not ask the person to approve the share.
    // A link to any other share still needs approval.
    fn check_network(&self, asked: &Path, target: &Path) -> Result<(), AccessError> {
        if is_inside(&self.layout_folder, target) {
            return Ok(());
        }

        let checked = check_local(asked, target);

        let Err(AccessError::NotApproved(_, Some(share))) = &checked else {
            return checked;
        };

        let own = PathTarget::of(&self.layout_folder) == PathTarget::Network(share.clone());
        let is_allowed = self.approved.contains(share) || own;
        if is_allowed { Ok(()) } else { checked }
    }
}

fn check_local(asked: &Path, target: &Path) -> Result<(), AccessError> {
    let share = match PathTarget::of(target) {
        PathTarget::Local => return Ok(()),
        PathTarget::Network(share) => Some(share),
        PathTarget::Unknown => None,
    };

    Err(AccessError::NotApproved(asked.to_owned(), share))
}

// A path can start in an allowed folder and then use `..` to leave it. On
// Windows, a name made of two dots and a space can also mean `..`. In a path
// that starts with `\\?\`, a name can have a `/` in it. Adding such a name to
// another path would split the name in two.
fn is_inside(folder: &Path, path: &Path) -> bool {
    let mut parts = path.components();
    let starts_with_folder = folder.components().all(|part| parts.next() == Some(part));
    // Check the names after the allowed folder one at a time. If we made a new
    // path that started with the name `j::$INDEX_ALLOCATION`, Windows would
    // look on drive J.
    starts_with_folder
        && parts.all(|part| matches!(part, Component::Normal(name) if is_plain_name(name)))
}

fn is_plain_name(name: &OsStr) -> bool {
    let name = name.to_string_lossy();
    !name.trim_matches(['.', ' ']).is_empty() && !name.contains('/')
}

// Calls `check` on the path before opening anything. Then follows one link at a
// time, and checks where each link leads. Returns `None` if part of the path is
// missing.
fn follow_links(
    path: &Path,
    check: impl Fn(&Path) -> Result<(), AccessError>,
) -> Result<Option<PathBuf>, AccessError> {
    let mut next = path.to_owned();

    for _ in 0..=MOST_LINKS {
        check(&next)?;
        // Windows reads `layouts\..\cars` as `cars` before it opens anything.
        // On Windows, `path::absolute` makes the same change.
        next = path::absolute(&next).map_err(|error| unreadable(path, error))?;
        // Windows adds the current drive or share to a path such as `\cars`.
        // The share can be on another computer.
        check(&next)?;

        if cfg!(windows) && has_name_windows_trims(&next) {
            return Err(AccessError::NotApproved(path.to_owned(), None));
        }

        // On Windows, `cars.txt:a` is extra data stored with the file
        // `cars.txt`. If `cars.txt` is a link, Windows can report that
        // `cars.txt:a` is missing. If we opened that path, Windows would still
        // follow the link.
        let link = if_present(follow_first_link(&next)).map_err(|error| unreadable(path, error))?;

        match link {
            None => return Ok(None),
            Some(None) => return Ok(Some(next)),
            Some(Some(target)) => next = target,
        }
    }

    Err(unreadable(path, io::Error::other("too many links")))
}

// Returns `true` if a name in the path ends with a dot or a space.
// `follow_links` checks one name at a time. If it asked Windows about `link `
// with a space at the end, Windows would remove the space and answer about
// `link` instead. If we then opened `link \cars.txt`, Windows would keep the
// space and go through `link `. If a path starts with `\\?\`, Windows keeps
// every dot and space, and this function returns `false`.
fn has_name_windows_trims(path: &Path) -> bool {
    let text = path.to_string_lossy();
    let is_dots = |name: &str| name == "." || name == "..";

    !text.starts_with(r"\\?\")
        && text
            .split(['/', '\\'])
            .any(|name| !is_dots(name) && name.ends_with(['.', ' ']))
}

// Replaces the first link in the path with its target, without opening the
// target. Returns `None` if the path has no links.
fn follow_first_link(path: &Path) -> io::Result<Option<PathBuf>> {
    // Remove a slash at the end of the path. With the slash, Linux would follow
    // a link at the end.
    let path = path.components().as_path();
    let mut parts: Vec<_> = path.ancestors().collect();
    parts.reverse();

    for part in parts {
        // A path such as `shelf/..` has no file name to look up. The loop has
        // already checked `shelf` for a link.
        if part.file_name().is_none() || !fs::symlink_metadata(part)?.is_symlink() {
            continue;
        }

        let target = fs::read_link(part)?;

        if leads_to_server_drive(part, &target) {
            let message = format!(
                "a link leads to {}. That drive may be on another computer",
                target.display()
            );
            return Err(io::Error::other(message));
        }

        let target = part.parent().unwrap_or(part).join(target);
        let rest = path.strip_prefix(part).map_err(io::Error::other)?;

        if rest.as_os_str().is_empty() {
            return Ok(Some(target));
        }

        // After the link, the path can continue with a name such as
        // `j::$INDEX_ALLOCATION`. If we used `join`, it would read that name as
        // a path on drive J and drop the target of the link.
        let mut joined = target.join("").into_os_string();
        joined.push(rest);
        return Ok(Some(joined.into()));
    }

    Ok(None)
}

// On a share, a link to `D:\Shelf` can lead to drive D of the other computer.
// If we followed the link, we would open drive D of this computer.
//
// TODO: Find out if the link is on a mapped drive. For now, we treat a mapped
// drive such as `Z:` as a folder on this computer.
fn leads_to_server_drive(link: &Path, target: &Path) -> bool {
    let text = target.to_string_lossy();
    let is_full = text.starts_with(r"\\") || text.get(1..2) == Some(":");
    let is_on_share = matches!(PathTarget::of(link), PathTarget::Network(_));
    is_on_share && is_full && PathTarget::of(target) == PathTarget::Local
}

fn if_present<T>(result: io::Result<T>) -> io::Result<Option<T>> {
    match result {
        Ok(found) => Ok(Some(found)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

fn unreadable(path: &Path, error: io::Error) -> AccessError {
    AccessError::Unreadable(path.to_owned(), error)
}

impl fmt::Display for AccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessError::Outside(path) => {
                write!(f, "{} is outside the layout's folders", path.display())
            }
            AccessError::NotApproved(path, Some(share)) => write!(
                f,
                "{}: the network folder {share} has not been approved",
                path.display()
            ),
            AccessError::NotApproved(path, None) => write!(
                f,
                "{} was not opened because we cannot tell which network share it leads to",
                path.display()
            ),
            AccessError::Unreadable(path, error) => {
                write!(f, "{} could not be read: {error}", path.display())
            }
        }
    }
}

impl Error for AccessError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            AccessError::Outside(_) | AccessError::NotApproved(..) => None,
            AccessError::Unreadable(_, error) => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::has_name_windows_trims;

    #[test]
    fn a_name_that_ends_in_a_dot_or_a_space_is_found_in_any_place_of_the_path() {
        let paths = [
            r"C:\Club\link \cars.txt",
            r"C:\Club\link \",
            r"C:\Club\link ",
            r"C:\Club\link.\cars.txt",
            r"C:\Club\...\cars.txt",
            r"C:\Club\.. \cars.txt",
            r"\\server\share\link \cars.txt",
            "/club/link /cars.txt",
            r"//?/C:/Club/link /cars.txt",
            r"\??\C:\Club\link \cars.txt",
            r"\\.\C:\Club\link \cars.txt",
        ];

        for path in paths {
            assert!(has_name_windows_trims(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn a_path_without_such_a_name_or_with_the_exact_prefix_is_not_refused() {
        let paths = [
            r"C:\Club\link\cars.txt",
            r"C:\Club\.\..\cars.txt",
            r"C:\Club\.cars\a b",
            r"\\?\C:\Club\link \cars.txt",
            r"\\?\C:\Club\link.\",
            "",
        ];

        for path in paths {
            assert!(!has_name_windows_trims(Path::new(path)), "{path}");
        }
    }
}
