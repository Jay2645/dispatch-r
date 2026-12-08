//! Works out where a [JMRI](https://www.jmri.org/) profile keeps its Operations
//! files and its roster. It will grow to read the locations, cars and locomotives
//! in Operations, and the roster. It does not open files: you read each file and
//! pass in its contents.

mod profile;

pub use profile::{PathSetting, Prefix, ProfileError, ProfileFolders};
