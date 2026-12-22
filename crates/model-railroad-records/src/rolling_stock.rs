//! What cars and locomotives have in common in JMRI's Operations files, and the
//! list used for both.

use std::collections::HashSet;

use roxmltree::Node;

use crate::record_file::{attribute_or_empty, attribute_or_none, length};

/// The values JMRI's Operations files hold for every car and locomotive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollingStock {
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The road number, such as `12345`, or `12345-7` on a layout that adds a
    /// suffix to tell two models with the same number apart.
    pub road_number: String,
    /// The type, such as Boxcar or Diesel.
    pub type_name: String,
    /// The scale length, in the layout's length unit, or `None` if the file
    /// gives no whole number.
    pub length: Option<u32>,
    /// The color, usually one from the color list JMRI offers.
    pub color: String,
    /// When the car or locomotive was built, usually a year but sometimes a
    /// month and year.
    pub built: String,
    /// Whoever owns the model.
    pub owner: String,
    /// The comment typed in JMRI, which may contain simple HTML formatting.
    pub comment: String,
    /// The ID of the current location, or `None` if there is none.
    pub location_id: Option<String>,
    /// The ID of the current track, or `None` if there is none. If the location
    /// has no track with this ID, JMRI treats the car or locomotive as being on
    /// no track.
    pub track_id: Option<String>,
    /// Whether JMRI marks the location as unknown.
    pub location_unknown: bool,
    /// Whether JMRI marks the car or locomotive as out of service.
    pub out_of_service: bool,
}

impl RollingStock {
    /// The road name and road number joined, such as `ATSF12345-7`. JMRI uses
    /// this as the ID of the car or locomotive. If the `id` in the file is
    /// different, JMRI replaces it.
    pub fn key(&self) -> String {
        format!("{}{}", self.road_name, self.road_number)
    }
}

/// The cars or locomotives in an Operations file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollingStockList<T> {
    /// The cars or locomotives, in the order of the file, without duplicates.
    /// Not done yet: leaving out clones, the temporary copies that JMRI adds
    /// when a train uses a quick-service track.
    pub entries: Vec<T>,
    /// The cars or locomotives with the same ID as an earlier one in the file.
    /// JMRI drops these duplicates when it loads the file.
    pub duplicates: Vec<T>,
}

impl<T> RollingStockList<T> {
    pub(crate) fn new(
        all: impl Iterator<Item = T>,
        common: impl Fn(&T) -> &RollingStock,
    ) -> RollingStockList<T> {
        let mut keys = HashSet::new();
        let (entries, duplicates) = all.partition(|entry| keys.insert(common(entry).key()));
        RollingStockList {
            entries,
            duplicates,
        }
    }
}

pub(crate) fn rolling_stock(node: Node<'_, '_>) -> RollingStock {
    RollingStock {
        road_name: attribute_or_empty(node, "roadName"),
        road_number: attribute_or_empty(node, "roadNumber"),
        type_name: attribute_or_empty(node, "type"),
        length: length(node),
        color: attribute_or_empty(node, "color"),
        built: attribute_or_empty(node, "built"),
        owner: attribute_or_empty(node, "owner"),
        comment: attribute_or_empty(node, "comment"),
        location_id: attribute_or_none(node, "locationId"),
        track_id: attribute_or_none(node, "secLocationId"),
        location_unknown: node.attribute("locUnknown") == Some("true"),
        out_of_service: node.attribute("outOfService") == Some("true"),
    }
}
