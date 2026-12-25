//! On the Find screen, a person searches the cars and locomotives of a layout.
//! An [`InventorySearch`] holds what the person searches for. The screen shows
//! the [`InventoryResults`].

use dispatchrr_equipment::InventoryItem;
use serde::{Deserialize, Serialize};

/// How many cars and locomotives are on a page of results.
pub const ITEMS_PER_PAGE: usize = 20;

/// Holds what a person searches for. If a field is missing in the JSON, the
/// field gets its default value. If the JSON has an unknown field, reading the
/// JSON fails.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct InventorySearch {
    /// The text that the person typed.
    pub text: String,
    /// If this is true, the search finds only the items that need a label code.
    pub still_to_label: bool,
    /// The page of results to show. The first page is 1.
    pub page: usize,
}

/// One page of the cars and locomotives that a search found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryResults {
    /// The search that found these items. If a person asks for page 9 and there
    /// are only 4 pages, the results are page 4 and `page` is 4.
    pub search: InventorySearch,
    /// The cars and locomotives on this page.
    pub items: Vec<InventoryItem>,
    /// The number of items on all pages of the results.
    pub total: usize,
    /// How many items on the whole layout need a label code.
    pub still_to_label: usize,
    /// When the server last read the layout, it could not read these parts.
    pub unreadable: Vec<LayoutPart>,
}

/// The server reads a layout one part at a time. These are the parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LayoutPart {
    /// This part is the layout's folder. It also covers the settings in that
    /// folder. If a drive is unplugged, the server may not be able to read any
    /// records. The server then lists only this part.
    Folder,
    /// The places, such as towns, shelves, and tracks.
    Places,
    /// The equipment records of the cars.
    Cars,
    /// The equipment records of the locomotives.
    Locomotives,
    /// The DCC records of the cars and locomotives.
    DccRecords,
}

impl Default for InventorySearch {
    fn default() -> Self {
        Self {
            text: String::new(),
            still_to_label: false,
            page: 1,
        }
    }
}
