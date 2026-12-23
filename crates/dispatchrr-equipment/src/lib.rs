//! Dispatch-R's server and its browser screens both use this crate's rules for
//! equipment and places. The crate splits road numbers into their parts,
//! applies a layout's settings to its equipment, suggests those settings, links
//! the engines in Operations to their roster entries, and counts the
//! locomotives. It does no I/O.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod locomotive_count;
mod place_settings;
mod road_number;
mod role_words;
mod roster_link;
mod suggested_roles;

pub use locomotive_count::count_locomotives;
pub use place_settings::{ItemEntry, ItemReading, LabelCodes, LayoutSettings, PlaceSettings, Role};
pub use road_number::{CopyForm, RoadNumber, RoadNumberSettings, code_in_comment};
pub use roster_link::{LocomotiveEntry, RosterLink, link_engines_to_roster};
pub use suggested_roles::{LocationEntry, SuggestedRoles, TrackEntry, TrackType, suggest_roles};
