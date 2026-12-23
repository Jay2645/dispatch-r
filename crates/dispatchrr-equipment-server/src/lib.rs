//! The server side of the equipment and places module. It applies the rules in
//! `dispatchrr-equipment` to the records that `jmri-records` reads from a
//! [JMRI](https://www.jmri.org/) profile.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod inventory_items;
mod layout_records;
mod settings_file;
mod to_records;

pub use inventory_items::InventoryRecords;
pub use layout_records::LayoutRecords;
pub use settings_file::{SettingsError, read_settings};
