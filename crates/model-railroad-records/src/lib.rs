//! Reads the locations, tracks, cars, and locomotives in the Operations files
//! of a [JMRI](https://www.jmri.org/) profile. The `profile.properties` files
//! say which folders hold the Operations files and the roster. Open the files
//! yourself and pass in their contents.
//!
//! Not done yet: reading the roster.

mod cars;
mod locations;
mod locomotives;
mod profile;
mod record_file;
mod rolling_stock;

pub use cars::{Car, read_cars};
pub use locations::{Location, Track, TrackType, read_locations};
pub use locomotives::{Locomotive, read_locomotives};
pub use profile::{PathSetting, Prefix, ProfileError, ProfileFolders};
pub use record_file::RecordFileError;
pub use rolling_stock::{RollingStock, RollingStockList};
