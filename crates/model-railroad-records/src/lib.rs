//! Finds where a [JMRI](https://www.jmri.org/) profile keeps its Operations
//! files and roster by reading its `profile.properties` files, and reads the
//! locations, tracks, cars, and locomotives in Operations. It will grow to read
//! the roster. It takes the contents of each file, not its path.

mod cars;
mod locations;
mod locomotives;
mod operations_file;
mod profile;
mod rolling_stock;

pub use cars::{Car, read_cars};
pub use locations::{Location, Track, TrackType, read_locations};
pub use locomotives::{Locomotive, read_locomotives};
pub use operations_file::OperationsFileError;
pub use profile::{PathSetting, Prefix, ProfileError, ProfileFolders};
pub use rolling_stock::{RollingStock, RollingStockList};
