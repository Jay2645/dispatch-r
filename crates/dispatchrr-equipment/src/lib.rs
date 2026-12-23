//! Dispatch-R's server and its browser screens both use this crate's rules for
//! equipment and places. The crate splits road numbers into their parts,
//! applies a layout's settings to its equipment, and suggests settings for
//! label codes. It finds the items that still need a label code, links the
//! engines in Operations to their roster entries, and counts the locomotives.
//! Its text files hold the words to look for in the names of places. The crate
//! does no I/O.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod inventory_item;
mod locomotive_count;
mod matching_words;
mod place_settings;
mod road_number;
mod roster_link;
mod still_to_label;
mod suggested_codes;

pub use inventory_item::{
    EquipmentType, InventoryItem, ItemPlace, ListedIn, NamedPlace, ShopState,
};
pub use locomotive_count::count_locomotives;
pub use matching_words::{MatchingWords, TEXT_FILES};
pub use place_settings::{ItemEntry, ItemReading, LabelCodes, LayoutSettings, PlaceSettings, Role};
pub use road_number::{CopyForm, RoadNumber, RoadNumberSettings, code_in_comment};
pub use roster_link::{LocomotiveEntry, RosterLink, link_engines_to_roster};
pub use suggested_codes::{SuggestedCodes, suggest_codes};
