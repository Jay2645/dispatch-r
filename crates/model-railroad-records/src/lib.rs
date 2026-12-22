//! Reads the files of a [JMRI](https://www.jmri.org/) profile. Operations is
//! the part of JMRI that plans trains, and its files list the locations,
//! tracks, cars, and locomotives. The roster is JMRI's separate list of
//! locomotives. The `profile.properties` files say which folders hold the
//! Operations files and the roster. Open the files yourself and pass in their
//! contents.
//!
//! The crate does not read the DCC address of a roster entry yet.

mod cars;
mod locations;
mod locomotives;
mod profile;
mod record_file;
mod rolling_stock;
mod roster;

pub use cars::{Car, read_cars};
pub use locations::{Location, Track, TrackType, read_locations};
pub use locomotives::{Locomotive, read_locomotives};
pub use profile::{PathSetting, Prefix, ProfileError, ProfileFolders};
pub use record_file::RecordFileError;
pub use rolling_stock::{RollingStock, RollingStockList};
pub use roster::{RosterEntry, read_roster};
