//! Looks up facts about a model of a car, such as its length. A person who adds
//! a car can use that length and does not need a ruler. The lookup finds the
//! row with the same road name and road number, which is often a real car.
//!
//! The lengths come from `data/lengths.toml`, a table that is part of the
//! program. The crate never uses the network.
//!
//! TODO: Look up a car by its type. Most road numbers are not in the table.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod own_table;

pub use own_table::{OwnTable, TableError};
