//! Reads what a JMRI layout folder keeps about a collection, and keeps each file whole.
//!
//! A [`Document`] holds a file's original bytes with an index of its elements and the byte
//! ranges of their attribute values. The typed views ([`Places`], [`Cars`], [`Engines`],
//! [`Roster`]) read from that index and never change it. The one change a document allows,
//! [`Document::set_attributes`], takes a list of changes and returns new bytes in which only
//! those values differ.
//!
//! [`find_locations`] says where a folder keeps its Operations files and its roster, from the
//! contents of its settings files. The crate does no I/O: whoever uses it reads and writes the
//! files.
//!
//! A value that cannot be read does not stop its file: the entry is read without it and the
//! views list a [`Problem`] for it.
//!
//! # Example
//!
//! Read a cars file and change one value, keeping every other byte:
//!
//! ```
//! use layout_folder::{Cars, Document};
//!
//! # fn main() -> Result<(), layout_folder::Error> {
//! let text = "<operations-config>\n  <cars>\n    \
//!     <car roadName=\"ATSF\" roadNumber=\"12345\" color=\"Red\"/>\n  </cars>\n</operations-config>\n";
//! let document = Document::parse("OperationsCarRoster.xml", text.as_bytes().to_vec())?;
//!
//! let cars = Cars::from_document(&document)?;
//! let car = cars.get("ATSF12345").expect("the car is in the file");
//! assert_eq!(car.color.as_deref(), Some("Red"));
//!
//! let changed = document.set_attributes(&[(car.stock.element, "color", "Blue")])?;
//! assert_eq!(changed, text.replace("Red", "Blue").into_bytes());
//! # Ok(())
//! # }
//! ```

mod cars;
mod document;
mod engines;
mod error;
mod folder;
mod places;
mod problem;
mod roster;
mod stock;
mod values;

pub use cars::{Car, Cars};
pub use document::{Change, Document, ElementId, RawAttribute};
pub use engines::{Engine, Engines};
pub use error::Error;
pub use folder::{
    CARS_FILE, ENGINES_FILE, FolderLocation, LOCATIONS_FILE, Locations, OPERATIONS_FOLDER,
    ROSTER_FILES_FOLDER, ROSTER_INDEX_FILE, SETTINGS_FILE, find_locations,
};
pub use places::{LengthUnit, Location, Places, Scale, Settings, Track, TrackKind};
pub use problem::Problem;
pub use roster::{FunctionLabel, Roster, RosterAddress, RosterEntry};
pub use stock::{IdClash, StandIn, Stock, StockList, Whereabouts};
