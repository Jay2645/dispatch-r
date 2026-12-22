//! Reads the `profile.properties` files of a [JMRI](https://www.jmri.org/)
//! profile to find its Operations files and roster. It also reads the
//! locations, tracks, cars, and locomotives in Operations. It will grow to read
//! the roster. It takes the contents of each file, not its path.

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
