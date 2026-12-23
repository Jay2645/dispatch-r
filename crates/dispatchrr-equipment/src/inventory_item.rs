//! The Find screen shows and searches a list of cars and locomotives. The
//! server builds this list from the files of [JMRI](https://www.jmri.org/), and
//! the browser reads it. The rules are in
//! `docs/architecture/0005-inventory.md`.

use crate::{RoadNumber, Role};

/// A car or locomotive on the Find screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InventoryItem {
    /// A car or a locomotive.
    pub equipment: EquipmentType,
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The road number as written in JMRI, such as `12345-0042`.
    pub full_road_number: String,
    /// The type in JMRI, such as Boxcar or Diesel.
    pub type_name: String,
    /// The parts of the road number.
    pub road_number: RoadNumber,
    /// The label code from the road number or the comment.
    pub label_code: Option<String>,
    /// True if the item should have a label code but has none.
    pub needs_label_code: bool,
    /// The item's location and track in JMRI. The value is `None` if JMRI has
    /// no location for the item or if the item is in the shop.
    pub place: Option<ItemPlace>,
    /// True if JMRI marks the location as unknown. `place` or `shop` then has
    /// the last location that JMRI recorded.
    pub location_unknown: bool,
    /// The role of the item's track or location. The value is `None` until a
    /// person confirms the role.
    pub role: Option<Role>,
    /// The reason that the item is in the shop. The value is `None` if the item
    /// is not in the shop.
    pub shop: Option<ShopState>,
    /// True if JMRI marks the item as out of service.
    pub out_of_service: bool,
    /// The person who owns the model.
    pub owner: String,
    /// The color, such as Red.
    pub color: String,
    /// The comment typed in JMRI. Some comments have simple HTML formatting.
    pub comment: String,
}

/// Which of JMRI's two lists an item comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquipmentType {
    /// Any car, including a caboose or passenger car.
    Car,
    /// Any locomotive, including a B unit.
    Locomotive,
}

/// The location and track that JMRI has for an item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemPlace {
    /// The location in JMRI, such as a town or a storage shelf.
    pub location: NamedPlace,
    /// The track at the location. The value is `None` if the item isn't on a
    /// track.
    pub track: Option<NamedPlace>,
}

/// A location or track in JMRI. Two of them can have the same name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedPlace {
    /// JMRI's ID, such as `12` for a location or `12s3` for a track.
    pub id: String,
    /// The name shown in JMRI.
    pub name: String,
}

/// The reason that an item is in the shop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShopState {
    /// The item is on a track for one fault, such as "Broken coupler".
    Fault(NamedPlace),
    /// The item is on a track for one stage of work, such as "Needs paint".
    Stage(NamedPlace),
    /// We do not know why the item is in the shop. Either JMRI has no track for
    /// the item, or nobody has marked the track as a fault or a stage.
    Other(ItemPlace),
}
