//! Reads a [JMRI](https://www.jmri.org/) profile. This crate finds the files of
//! the profile and turns the locations, cars, locomotives, and roster into
//! Dispatch-R's records. `docs/reference/jmri-inventory-files.md` describes
//! JMRI's files, and `docs/architecture/0006-reading-and-saving-a-layout.md`
//! describes the records.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod profile_files;
mod read_records;
mod to_records;
mod type_names;

pub use profile_files::{JmriStorage, JmriStorageError, ProfileFiles};
pub use to_records::{car_records, dcc_records, locomotive_records, places};
