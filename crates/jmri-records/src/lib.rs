//! Reads the files of a [JMRI](https://www.jmri.org/) profile. Operations is
//! the part of JMRI that plans trains, and its files list the locations,
//! tracks, cars, and locomotives. JMRI also keeps a roster. The roster lists
//! the address and decoder type of each locomotive. The profile's
//! `profile.properties` files tell you where to find the Operations files and
//! the roster. Open each file in your program. Then pass the contents to the
//! function for that file.
//!
//! [`add_cars`] takes the text of the car file and returns new text with your
//! cars added. It formats each car the way JMRI does. [`change_cars`] and
//! [`delete_cars`] edit the cars that are already in the file.
//! [`add_locomotives`] adds your locomotives to the engine file, and any new
//! names to JMRI's lists.
//!
//! [`Edits`] changes only the parts of a file that you ask it to. It returns
//! the new text. Your program has to save it to the file.

pub use roxmltree;

mod cars;
mod cars_edit;
mod edit;
mod locations;
mod locomotives;
mod locomotives_edit;
mod profile;
mod record_file;
mod rolling_stock;
mod roster;

pub use cars::{Car, read_cars};
pub use cars_edit::{
    CarChange, CarDetails, CarEditError, NewCar, add_cars, change_cars, delete_cars,
};
pub use edit::{EditError, Edits, NewElement};
pub use locations::{Location, Track, TrackType, read_locations};
pub use locomotives::{Locomotive, read_locomotives};
pub use locomotives_edit::{LocomotiveEditError, LocomotiveFiles, NewLocomotive, add_locomotives};
pub use profile::{
    JmriFolders, PathSetting, PathSettingError, Prefix, ProfileError, ProfileFolders,
};
pub use record_file::{RecordFileError, parse_xml};
pub use rolling_stock::{Place, RollingStock, RollingStockList, TrainStatus};
pub use roster::{RosterAddress, RosterEntry, read_roster};
