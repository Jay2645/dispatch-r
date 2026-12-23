//! Plain records of a layout's cars and locomotives. The records have the same
//! fields for every railroad program. The rules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`, section 1.

use crate::ItemEntry;

/// A car or locomotive. A locomotive's DCC details are in a separate record.
/// Each text field holds exactly what a person typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipmentRecord {
    /// The key that the layout's program gives the car or locomotive. Every car
    /// has a different key, and every locomotive has a different key. A car can
    /// still have the same key as a locomotive.
    pub key: String,
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The full road number, such as `12345-0042`.
    pub road_number: String,
    /// The type, such as Boxcar or Diesel.
    pub type_name: String,
    /// The key of the place where the car or locomotive is, such as a track or
    /// a shelf. The value is `None` if the program did not record a place.
    pub place: Option<String>,
    /// True if the program marks the location as unknown. `place` is then the
    /// last place that the program recorded.
    pub location_unknown: bool,
    /// True if the program marks the car or locomotive as out of service.
    pub out_of_service: bool,
    /// The person who owns the model.
    pub owner: String,
    /// The color, such as Red.
    pub color: String,
    /// The comment. It can start with a label code.
    pub comment: String,
}

/// The equipment record of a locomotive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocomotiveRecord {
    /// What the model is and where it is.
    pub equipment: EquipmentRecord,
    /// The key of the locomotive's DCC record. The value is `None` if the
    /// equipment record does not name a DCC record.
    pub dcc_key: Option<String>,
}

/// The part of a locomotive's DCC record that this crate uses. Each text field
/// holds exactly what a person typed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DccRecord {
    /// The key that the layout's program gives the DCC record. Every DCC record
    /// has a different key.
    pub key: String,
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The full road number, such as `2650-0042`.
    pub road_number: String,
    /// The person who owns the model.
    pub owner: String,
    /// The comment. It can start with a label code.
    pub comment: String,
}

impl<'a> From<&'a EquipmentRecord> for ItemEntry<'a> {
    fn from(record: &'a EquipmentRecord) -> Self {
        Self {
            place: record.place.as_deref(),
            road_number: &record.road_number,
            comment: &record.comment,
        }
    }
}

// The place is `None` because a DCC record has no field for one.
impl<'a> From<&'a DccRecord> for ItemEntry<'a> {
    fn from(record: &'a DccRecord) -> Self {
        Self {
            place: None,
            road_number: &record.road_number,
            comment: &record.comment,
        }
    }
}
