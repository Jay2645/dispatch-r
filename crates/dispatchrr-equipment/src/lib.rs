//! This crate holds the rules for equipment and places that Dispatch-R's server
//! and its browser screens share. It splits road numbers into their parts and
//! links the engines in Operations to their roster entries. It does no I/O.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod road_number;
mod roster_link;

pub use road_number::{CopyForm, RoadNumber, RoadNumberSettings, code_in_comment};
pub use roster_link::{LocomotiveEntry, RosterLink, link_engines_to_roster};
