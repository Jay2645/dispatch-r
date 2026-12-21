//! Finds where a [JMRI](https://www.jmri.org/) profile keeps its Operations
//! files and its roster by reading its `profile.properties` files. It will grow
//! to read the locations, cars and locomotives in Operations, and the roster.
//! It takes the contents of each file, not its path.

mod profile;

pub use profile::{PathSetting, Prefix, ProfileError, ProfileFolders};
