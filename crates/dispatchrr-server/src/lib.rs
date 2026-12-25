//! This crate is the Dispatch-R server program. It opens a layout through a
//! storage module and lists the layout's cars and locomotives. [`open_layout`]
//! reads the layout's files. While the server runs, [`layout_refresh`] reads
//! them again every ten seconds.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

pub mod layout_refresh;
pub mod open_layout;
