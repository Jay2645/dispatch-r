//! The server sends the browser the whole list of cars and locomotives. The
//! browser searches the list itself.

use dispatchrr_equipment::InventoryItem;
use serde::{Deserialize, Serialize};

use crate::LayoutPart;

/// The server sends this list if a browser asks for `equipment/items`. If the
/// JSON has an unknown field, the browser ignores the field. A newer server can
/// add fields.
// TODO: Add the layout's ID and the other facts that a program needs to change
// the layout or to follow its events. Section 5 of
// `docs/architecture/0012-the-public-interface.md` lists these facts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemList {
    /// This list has every car and locomotive of the layout. If the server has
    /// no copy of the places, the cars, or the locomotives, `items` is `None`.
    /// If the layout has no items, the list is empty.
    pub items: Option<Vec<InventoryItem>>,
    /// When the server last read the layout, it could not read these parts.
    pub unreadable: Vec<UnreadablePart>,
}

/// The server could not read this part of the layout.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnreadablePart {
    /// The part is one type of record or the layout's folder.
    pub part: LayoutPart,
    /// The name of the file, such as `cars.txt`. If the file failed only once,
    /// the name is `None`. Another program may be saving the file. If the
    /// server cannot name the file, the name is also `None`.
    pub file: Option<String>,
    /// If this is true, the server has older records of this part. For the
    /// folder, this is true only if the server has an older list. If `items` is
    /// `None`, the answer leaves out the older records.
    pub has_older_copy: bool,
}
