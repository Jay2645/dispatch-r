//! Keeps the files of a made-up layout in memory.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use dispatchrr_equipment::{LayoutFiles, ReadResult};

pub const LAYOUT: &str = "Club.jmri";

pub struct MemoryFiles {
    layout_folder: PathBuf,
    // The contents of each file. If a test needs a file or folder that cannot
    // be read, it uses `None` here.
    contents: BTreeMap<PathBuf, Option<Vec<u8>>>,
    // Folders that have no files in them.
    empty_folders: BTreeSet<PathBuf>,
}

impl MemoryFiles {
    /// Puts these files in the layout's folder.
    pub fn new(files: &[(&str, &str)]) -> Self {
        let empty = Self {
            layout_folder: LAYOUT.into(),
            contents: BTreeMap::new(),
            empty_folders: BTreeSet::new(),
        };
        let files = files.iter();
        files.fold(empty, |made, (path, text)| made.with_file(path, text))
    }

    pub fn with_file(mut self, path: &str, text: &str) -> Self {
        let path = self.layout_folder.join(path);
        self.contents.insert(path, Some(text.as_bytes().to_vec()));
        self
    }

    /// Makes a folder with nothing in it. Pass `""` for the layout's folder.
    pub fn with_folder(mut self, path: &str) -> Self {
        self.empty_folders.insert(self.layout_folder.join(path));
        self
    }

    pub fn with_unreadable(mut self, path: &str) -> Self {
        self.contents.insert(self.layout_folder.join(path), None);
        self
    }
}

impl LayoutFiles for MemoryFiles {
    fn layout_folder(&self) -> &Path {
        &self.layout_folder
    }

    fn read(&self, file: &Path) -> ReadResult<Vec<u8>> {
        match self.contents.get(file) {
            None => Ok(None),
            Some(Some(contents)) => Ok(Some(contents.clone())),
            Some(None) => {
                let message = format!("{} is damaged", file.display());
                Err(Arc::new(io::Error::other(message)))
            }
        }
    }

    fn list(&self, folder: &Path) -> ReadResult<Vec<PathBuf>> {
        if self.read(folder)?.is_some() {
            let message = format!("{} is not a folder", folder.display());
            return Err(Arc::new(io::Error::other(message)));
        }

        let paths = self.contents.keys().chain(&self.empty_folders);
        let inside = paths.filter_map(|path| path.strip_prefix(folder).ok());
        let names = inside.filter_map(|path| path.components().next());
        let entries: BTreeSet<_> = names.map(|name| folder.join(name)).collect();
        let is_there = !entries.is_empty() || self.empty_folders.contains(folder);
        Ok(is_there.then(|| entries.into_iter().collect()))
    }
}
