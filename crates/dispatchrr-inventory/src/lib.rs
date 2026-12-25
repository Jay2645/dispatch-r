//! This crate searches a layout's cars and locomotives. The search can run in a
//! browser. The crate works only with the data that it is given.
//!
//! TODO: Connect the Find screen to this search. Keep a copy of the list on the
//! phone. A person can then search on a phone that has no connection.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod inventory_search;
mod item_list;
mod item_search;

pub use inventory_search::{ITEMS_PER_PAGE, InventoryResults, InventorySearch, LayoutPart};
pub use item_list::ItemList;
pub use item_search::{FoundItems, ItemSearch};
