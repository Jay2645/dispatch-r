//! Dispatch-R's server and its browser screens both use this crate's rules for
//! equipment and places. The crate does no I/O because it also runs in a
//! browser. It can do these jobs:
//!
//! - find the places around and inside a place
//! - split a road number into its parts
//! - apply a layout's settings to its equipment
//! - find out where an item is and why it is in the shop
//! - check a layout's settings against its places
//! - suggest settings for label codes, and find items that still need a code
//! - suggest a role for a place, using the word lists in the crate's text files
//! - link the equipment record of a car or locomotive to its DCC record
//! - count the locomotives

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

mod common_type;
mod dcc_key_link;
mod inventory_item;
mod locomotive_count;
mod locomotive_link;
mod matching_words;
mod place_settings;
mod places;
mod records;
mod road_number;
mod shop_state;
mod still_to_label;
mod storage;
mod suggested_codes;
mod suggested_roles;

pub use common_type::CommonType;
pub use dcc_key_link::RecordLinks;
pub use inventory_item::{InventoryItem, ItemKeys, ItemPlace, NamedPlace, RecordKeys, ShopState};
pub use locomotive_count::count_locomotives;
pub use locomotive_link::{LinkEntry, RecordLink, link_records};
pub use matching_words::{MatchingWords, TEXT_FILES};
pub use place_settings::{
    ItemEntry, ItemReading, LabelCodes, LayoutSettings, PlaceSettings, Role, SettingsMistake,
};
pub use places::{Place, PlaceLookup, TrackType};
pub use records::{CommonDetails, DccRecord, EquipmentRecord, ModelDetails};
pub use road_number::{CopyForm, RoadNumber, RoadNumberSettings, code_in_comment};
pub use storage::{
    EquipmentFolders, EquipmentResults, EquipmentStorage, LayoutFiles, ReadError, ReadResult,
    RecordType,
};
pub use suggested_codes::{SuggestedCodes, suggest_codes};
pub use suggested_roles::suggest_roles;
