//! The server side of the inventory module. This crate searches a layout's cars
//! and locomotives.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod item_search;

pub use item_search::{FoundItems, ITEMS_PER_PAGE, ItemSearch};
