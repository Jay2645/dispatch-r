//! Reads the files of a [JMRI](https://www.jmri.org/) profile. Operations is
//! the part of JMRI that plans trains, and its files list the locations,
//! tracks, cars, and locomotives. JMRI also keeps a roster, where each
//! locomotive is listed with its address and the type of decoder in it. The
//! profile's `profile.properties` files tell you where to find the Operations
//! files and the roster. Open each file in your program, then call the function
//! for that file with its contents.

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
pub use profile::{
    JmriFolders, PathSetting, PathSettingError, Prefix, ProfileError, ProfileFolders,
};
pub use record_file::RecordFileError;
pub use rolling_stock::{RollingStock, RollingStockList};
pub use roster::{RosterAddress, RosterEntry, read_roster};
