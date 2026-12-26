//! Makes a made-up layout in a temporary folder.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use dispatchrr_server_shell::layout_access::LayoutAccess;
use dispatchrr_server_shell::layout_files::LayoutFiles;
use tempfile::TempDir;

pub const CARS: &str = "dispatch-r/records/cars.json";
pub const NOTES: &str = "dispatch-r/records/notes.json";
pub const PLACES: &str = "dispatch-r/records/places.json";
pub const LOG: &str = "dispatch-r/log.json";
/// This file belongs to the home program. No save may touch it.
pub const ROSTER: &str = "roster.xml";

/// Each entry holds a file's name, old contents, and new contents.
pub const FILES: [(&str, Option<&str>, Option<&str>); 4] = [
    (CARS, Some("old cars"), Some("new cars")),
    (PLACES, None, Some("new places")),
    (NOTES, Some("old notes"), None),
    (LOG, Some("old log"), Some("new log")),
];

pub fn layout() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir_all(folder.path().join("dispatch-r/records")).unwrap();
    fs::write(folder.path().join(ROSTER), "their roster").unwrap();

    for (name, old, _) in FILES {
        if let Some(old) = old {
            fs::write(folder.path().join(name), old).unwrap();
        }
    }

    folder
}

pub fn files_of(folder: &TempDir) -> LayoutFiles {
    LayoutFiles::new(LayoutAccess::new(folder.path().to_owned(), Vec::new()))
}

/// Returns the path and contents of every file in the layout.
pub fn contents(folder: &Path) -> BTreeMap<PathBuf, String> {
    let mut found = BTreeMap::new();
    let mut folders = vec![folder.to_owned()];

    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(next).unwrap() {
            let path = entry.unwrap().path();

            if path.is_dir() {
                folders.push(path);
                continue;
            }

            let name = path.strip_prefix(folder).unwrap().to_owned();
            found.insert(name, fs::read_to_string(path).unwrap());
        }
    }

    found
}
