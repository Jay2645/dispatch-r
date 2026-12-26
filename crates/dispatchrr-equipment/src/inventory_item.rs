//! The Find screen shows and searches a list of cars and locomotives. The
//! server builds this list from the layout's files, and the browser reads it.
//! The rules are in `docs/architecture/0005-inventory.md`.

use serde::{Deserialize, Serialize};

use crate::{ModelDetails, RoadNumber, Role};

/// A car or locomotive on the Find screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InventoryItem {
    /// The type of the item and the keys of its records.
    pub keys: ItemKeys,
    /// True if Dispatch-R could not read the item's DCC record and has no
    /// earlier copy of it. Until Dispatch-R has read the DCC records once, the
    /// value is true for each locomotive.
    pub dcc_unreadable: bool,
    /// This field holds the road name, color, and other facts from the layout's
    /// program.
    pub details: ModelDetails,
    /// The parts of the road number.
    pub road_number: RoadNumber,
    /// The label code from the road number or the comment.
    pub label_code: Option<String>,
    /// True if the item should have a label code and does not have one. If
    /// `dcc_unreadable` is true, the value is always false.
    pub needs_label_code: bool,
    /// The place where a person can find the item. For an item on a shop track,
    /// this is the layout or storage place around the track. If there is none,
    /// it is the repair shop. An item with no recorded place has `None`.
    // TODO: A person may move an item in the shop to another spot, such as a
    // drawer. If a person recorded that spot, show it, and let the search find
    // the item by it. Also keep the place where the item goes back to when the
    // work is done. See section 3 of `docs/architecture/0005-inventory.md`.
    pub place: Option<ItemPlace>,
    /// A car on a track gets the role of the track. If the track has no role,
    /// the car gets the role of the yard around it. If the yard has no role,
    /// the value is `None`.
    pub role: Option<Role>,
    /// The reason that the item is in the shop. The value is `None` if the item
    /// is not in the shop.
    pub shop: Option<ShopState>,
}

impl InventoryItem {
    /// The key of the item's DCC record. The value is `None` for
    /// [`RecordKeys::Equipment`].
    pub fn dcc_key(&self) -> Option<&str> {
        let (ItemKeys::Car(record_keys) | ItemKeys::Locomotive(record_keys)) = &self.keys;

        match record_keys {
            RecordKeys::Dcc(dcc) | RecordKeys::EquipmentAndDcc { dcc, .. } => Some(dcc),
            RecordKeys::Equipment(_) => None,
        }
    }

    /// Returns true for a locomotive with only an equipment record or only a
    /// DCC record. If `dcc_unreadable` is true, the answer is false. The answer
    /// for a car is always false.
    pub fn is_unpaired(&self) -> bool {
        if self.dcc_unreadable {
            return false;
        }

        matches!(
            self.keys,
            ItemKeys::Locomotive(RecordKeys::Equipment(_) | RecordKeys::Dcc(_))
        )
    }
}

/// The keys that the layout's program gives the records of an item.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKeys {
    /// Any car, including a caboose or passenger car.
    Car(RecordKeys),
    /// Any locomotive, including a B unit. If a DCC record is not paired with
    /// an equipment record, we list it as a locomotive.
    Locomotive(RecordKeys),
}

/// The keys of the records that a car or locomotive has. The equipment record
/// lists facts about the model, such as its type, color, and location. The DCC
/// record lists facts about the decoder, such as its address.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RecordKeys {
    /// The key of the equipment record. The item is not paired with a DCC
    /// record.
    Equipment(String),
    /// The key of the DCC record. The locomotive has no equipment record. We do
    /// not know its place, type, or color.
    Dcc(String),
    /// The item has both records. Its details are from the equipment record. If
    /// only the DCC record has a label code, we use that code.
    EquipmentAndDcc {
        /// The key of the equipment record.
        equipment: String,
        /// The key of the DCC record.
        dcc: String,
    },
}

/// The place that an item is in, such as a track or a shelf.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ItemPlace {
    /// The innermost place that the item is in.
    pub place: NamedPlace,
    /// The places that contain the item's place, from the smallest to the
    /// largest. For an item on a track in a town, the list holds only the town.
    pub inside: Vec<NamedPlace>,
}

/// The key and name of a place. A layout can have several places with the same
/// name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NamedPlace {
    /// The key that the layout's program gives the place.
    pub key: String,
    /// The name that a person gave the place.
    pub name: String,
}

/// Why an item is in the shop. The layout's program lists the item on a shop
/// track or at a shop location. The [`ItemPlace`] has this track or location
/// and every place around it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ShopState {
    /// The item is in a place for one fault, such as "Broken coupler".
    Fault(ItemPlace),
    /// The item is in a place for one stage of work, such as "Needs paint".
    Stage(ItemPlace),
    /// We do not know why the item is in the shop. Nobody has marked its place
    /// as a fault or a stage, or the place contains other places.
    Other(ItemPlace),
}
