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
    /// JMRI has the item in Operations, in the roster, or in both.
    pub listed_in: ListedIn,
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

impl InventoryItem {
    /// JMRI's ID for the item's roster entry. The value is `None` if the item
    /// is not in the roster.
    pub fn roster_id(&self) -> Option<&str> {
        match &self.listed_in {
            ListedIn::Operations => None,
            ListedIn::Roster(id) | ListedIn::Both(id) => Some(id),
        }
    }

    /// Returns true for a locomotive that is only in Operations or only in the
    /// roster. The answer for a car is always false because the roster has only
    /// locomotives.
    pub fn is_unpaired(&self) -> bool {
        self.equipment == EquipmentType::Locomotive && !matches!(self.listed_in, ListedIn::Both(_))
    }
}

/// JMRI can have a locomotive in Operations, in the roster, or in both. Cars
/// are only in Operations. `Roster` and `Both` hold the ID of the roster entry.
/// JMRI shows this ID as the name of the locomotive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListedIn {
    /// The item is only in Operations.
    Operations,
    /// The locomotive is only in the roster. It has no place, type, or color.
    Roster(String),
    /// The locomotive is in Operations and in the roster. Its details are from
    /// Operations. The roster fills in the label code if Operations has none.
    Both(String),
}

/// A car or a locomotive.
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
