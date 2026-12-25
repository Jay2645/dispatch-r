//! Copies a sample layout for the tests in this folder. Each copy keeps its
//! files in a folder named `drive`. We treat that folder as a drive that
//! someone can unplug.

use std::path::Path;
use std::{fs, io};

pub const LAYOUTS: &str = "../jmri-records/tests/layouts";
pub const SETTINGS: &str = "profile/profile.properties";
pub const ON_DRIVE: &str = "jmri-implementation.user-files=profile:drive";
pub const FILES: [&str; 4] = [
    "operations/OperationsLocationRoster.xml",
    "operations/OperationsCarRoster.xml",
    "operations/OperationsEngineRoster.xml",
    "roster.xml",
];

pub fn copy_layout(name: &str, profile: &Path) -> io::Result<()> {
    let original = Path::new(LAYOUTS).join(name);
    fs::create_dir_all(profile.join("drive").join("operations"))?;
    fs::create_dir(profile.join("profile"))?;
    fs::write(profile.join(SETTINGS), ON_DRIVE)?;

    for name in FILES {
        fs::copy(original.join(name), profile.join("drive").join(name))?;
    }

    Ok(())
}
