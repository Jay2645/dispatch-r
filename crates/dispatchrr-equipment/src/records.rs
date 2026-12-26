//! Plain records of a layout's cars and locomotives. The records have the same
//! fields for every railroad program. The rules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`, section 1.

use serde::{Deserialize, Serialize};

use crate::{CommonType, ItemEntry};

/// A car or locomotive. Its DCC details are in a separate record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipmentRecord {
    /// The key that the layout's program gives the car or locomotive. Every car
    /// has a different key, and every locomotive has a different key. A car can
    /// still have the same key as a locomotive.
    pub key: String,
    /// This field holds the road name, color, and other facts about the car or
    /// locomotive. An [`InventoryItem`](crate::InventoryItem) holds the same
    /// facts for the Find screen.
    pub details: ModelDetails,
    /// The key of the DCC record. The value is `None` if the equipment record
    /// does not name a DCC record.
    pub dcc_key: Option<String>,
    /// The key of the place where the car or locomotive is, such as a track or
    /// a shelf. The value is `None` if the program did not record a place.
    pub place: Option<String>,
}

/// An equipment record and a DCC record both have these fields. Each text field
/// holds exactly what a person typed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommonDetails {
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The full road number, such as `12345-0042`.
    pub full_road_number: String,
    /// The model, such as `GP38-2`. If a record has no model, the text is
    /// empty. The text is always empty in the equipment record of a car.
    pub model: String,
    /// The person who owns the car or locomotive.
    pub owner: String,
    /// The comment. It can start with a label code. Some comments have simple
    /// HTML formatting.
    pub comment: String,
}

/// This type holds the road name, color, and other facts about a car or
/// locomotive from a layout's program. Each text field holds exactly what a
/// person typed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelDetails {
    /// This field holds the road name, road number, model, owner, and comment.
    #[serde(flatten)]
    pub common: CommonDetails,
    /// The type of car or locomotive, such as `HopCoal`. The text comes
    /// straight from the layout's program.
    pub type_name: String,
    /// The [`CommonType`] that matches `type_name`. If no common type matches,
    /// the value is `None`.
    pub common_type: Option<CommonType>,
    /// The color, such as Red.
    pub color: String,
    /// True if the layout's program marks the location as unknown. The last
    /// recorded place is then in `place`. If an item on the Find screen is in
    /// the shop, the last recorded place is in `shop`.
    pub location_unknown: bool,
    /// True if the layout's program marks the car or locomotive as out of
    /// service.
    pub out_of_service: bool,
}

// TODO: Let a DCC record say that it belongs to a car. The list of DCC records
// can be older than the list of cars. If the car was deleted or no longer names
// the record, we show the record as a locomotive.
/// This crate reads only the fields below from a DCC record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DccRecord {
    /// The key that the layout's program gives the DCC record. Every DCC record
    /// has a different key.
    pub key: String,
    /// This field holds the road name, road number, model, owner, and comment.
    pub common: CommonDetails,
}

impl<'a> From<&'a EquipmentRecord> for ItemEntry<'a> {
    fn from(record: &'a EquipmentRecord) -> Self {
        Self {
            place: record.place.as_deref(),
            road_number: &record.details.common.full_road_number,
            comment: &record.details.common.comment,
        }
    }
}

// The place is `None` because a DCC record has no field for one.
impl<'a> From<&'a DccRecord> for ItemEntry<'a> {
    fn from(record: &'a DccRecord) -> Self {
        Self {
            place: None,
            road_number: &record.common.full_road_number,
            comment: &record.common.comment,
        }
    }
}
