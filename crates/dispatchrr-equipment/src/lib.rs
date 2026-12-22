//! This crate holds the rules for equipment and places that Dispatch-R's server
//! and its browser screens share. It splits a road number into its parts, and
//! does no I/O.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod road_number;

pub use road_number::{CopyForm, RoadNumber, RoadNumberSettings, code_in_comment};
