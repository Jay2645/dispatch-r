//! Finds where a [JMRI](https://www.jmri.org/) profile keeps its Operations
//! files and roster by reading its `profile.properties` files, and reads the
//! locations and tracks in Operations. It will grow to read the cars and
//! locomotives in Operations, and the roster. It takes the contents of each
//! file, not its path.

mod locations;
mod profile;

pub use locations::{Location, LocationsError, Track, TrackType, read_locations};
pub use profile::{PathSetting, Prefix, ProfileError, ProfileFolders};
