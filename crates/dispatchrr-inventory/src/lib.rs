//! A person searches the inventory in the browser, and the server sends back
//! the results. This crate has the types for the search and for the results.
//! The crate does no I/O because it also runs in a browser.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod inventory_search;

pub use inventory_search::{ITEMS_PER_PAGE, InventoryResults, InventorySearch, LayoutPart};
