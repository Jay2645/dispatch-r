//! Keeps an XML file whole, so that one value can be changed and every other byte left as it was.
//!
//! A [`Document`] holds a file's original bytes with an index of its elements and the byte
//! ranges of their attribute values. Unknown elements and attributes stay in it and can be
//! listed. The one change a document allows, [`Document::set_attributes`], takes a list of
//! changes and returns new bytes in which only those values differ. The crate does no I/O:
//! whoever uses it reads and writes the files.
//!
//! # Examples
//!
//! Change one value, keeping every other byte:
//!
//! ```
//! use layout_folder::Document;
//!
//! # fn main() -> Result<(), layout_folder::Error> {
//! let text = "<shelf>\n  <box name=\"Tools\" size=\"big\"/>\n</shelf>\n";
//! let document = Document::parse("shelf.xml", text.as_bytes().to_vec())?;
//! let shelf = document.root();
//! let tools = document.child_named(shelf, "box").expect("the box is in the file");
//!
//! let changed = document.set_attributes(&[(tools, "size", "small")])?;
//! assert_eq!(changed, text.replace("big", "small").into_bytes());
//! # Ok(())
//! # }
//! ```
//!
//! Find where a folder keeps its files:
//!
//! ```
//! use layout_folder::{FolderLocation, find_locations};
//! use std::path::PathBuf;
//!
//! # fn main() -> Result<(), layout_folder::Error> {
//! let shared = b"jmri-implementation.user-files=profile\\:layout-data\n";
//! let found = find_locations(Some(shared), None, false)?;
//! assert_eq!(found.user_files, FolderLocation::Profile(PathBuf::from("layout-data")));
//! # Ok(())
//! # }
//! ```

mod document;
mod error;
mod folder;

pub use document::{Change, Document, ElementId, RawAttribute};
pub use error::Error;
pub use folder::{
    CARS_FILE, ENGINES_FILE, FolderLocation, LOCATIONS_FILE, Locations, OPERATIONS_FOLDER,
    ROSTER_FILES_FOLDER, ROSTER_INDEX_FILE, SETTINGS_FILE, find_locations,
};
