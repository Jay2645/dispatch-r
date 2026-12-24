//! The server side of the equipment and places module. It applies the rules in
//! `dispatchrr-equipment` to a layout's records. The records can come from any
//! model railroad program.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod inventory_items;
mod item_search;
mod settings_file;

pub use inventory_items::InventoryRecords;
pub use item_search::{FoundItems, ITEMS_PER_PAGE, ItemSearch};
pub use settings_file::{SettingsError, read_settings};
