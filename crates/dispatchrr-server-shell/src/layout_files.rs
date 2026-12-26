//! Reads and writes the files of a layout for a save. The
//! `dispatchrr-layout-save` crate decides the order of the steps. This code
//! carries out each step with [`LayoutAccess`]. If Dispatch-R may not open or
//! change a file, `LayoutAccess` refuses the step.

use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use dispatchrr_layout_save::FileSteps;

use crate::layout_access::{AccessError, LayoutAccess};

const WAIT: Duration = Duration::from_millis(500);

/// Reads and writes the files of one layout. You can give each path relative to
/// the layout's folder. Run a save on a thread that may block, because a save
/// waits for the disk.
#[derive(Debug, Clone)]
pub struct LayoutFiles {
    access: LayoutAccess,
}

impl LayoutFiles {
    /// Opens and changes only the files that `access` allows.
    pub fn new(access: LayoutAccess) -> Self {
        Self { access }
    }

    fn full_path(&self, path: &Path) -> PathBuf {
        self.access.layout_folder().join(path)
    }
}

impl FileSteps for LayoutFiles {
    type Error = AccessError;

    fn read(&self, file: &Path) -> Result<Option<Vec<u8>>, AccessError> {
        self.access.read(&self.full_path(file))
    }

    // A save compares the paths in this list with the paths of its own files.
    // If the save uses paths relative to the layout's folder, this list has to
    // use them too.
    fn list(&self, folder: &Path) -> Result<Option<Vec<PathBuf>>, AccessError> {
        let paths = self.access.list(&self.full_path(folder))?;
        let names = |paths: Vec<PathBuf>| {
            let names = paths.iter().filter_map(|path| path.file_name());
            names.map(|name| folder.join(name)).collect()
        };
        Ok(paths.map(names))
    }

    fn write_new(&self, file: &Path, contents: &[u8]) -> Result<(), AccessError> {
        self.access.write_new(&self.full_path(file), contents)
    }

    fn exchange(&self, one: &Path, other: &Path) -> Result<bool, AccessError> {
        self.access
            .exchange(&self.full_path(one), &self.full_path(other))
    }

    fn move_aside(&self, file: &Path, unused_name: &Path) -> Result<(), AccessError> {
        self.access
            .rename(&self.full_path(file), &self.full_path(unused_name))
    }

    fn put_at_free_name(&self, file: &Path, name: &Path) -> Result<(), AccessError> {
        self.access
            .rename(&self.full_path(file), &self.full_path(name))
    }

    fn remove(&self, file: &Path) -> Result<(), AccessError> {
        self.access.remove(&self.full_path(file))
    }

    fn write_again(&self, file: &Path, contents: &[u8]) -> Result<(), AccessError> {
        self.access.write_again(&self.full_path(file), contents)
    }

    fn flush_folder_of(&self, file: &Path) -> Result<(), AccessError> {
        self.access.flush_folder_of(&self.full_path(file))
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "a network share does not report when it is ready"
    )]
    fn wait(&self) {
        thread::sleep(WAIT);
    }
}
