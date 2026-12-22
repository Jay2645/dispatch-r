//! The values that cars and locomotives have in common in
//! [JMRI](https://www.jmri.org/)'s Operations files. `RollingStockList` is the
//! list of cars or locomotives read from one of those files.

use std::collections::HashSet;

use roxmltree::Node;

use crate::record_file::{is_true, text_or_empty, whole_number};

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
    pub(crate) fn from_element(element: Node<'_, '_>) -> RollingStock {
        RollingStock {
            road_name: text_or_empty(element, "roadName"),
            road_number: text_or_empty(element, "roadNumber"),
            type_name: text_or_empty(element, "type"),
            length: whole_number(element, "length"),
            color: text_or_empty(element, "color"),
            built: text_or_empty(element, "built"),
            owner: text_or_empty(element, "owner"),
            comment: text_or_empty(element, "comment"),
            location_id: id(element, "locationId"),
            track_id: id(element, "secLocationId"),
            location_unknown: is_true(element, "locUnknown"),
            out_of_service: is_true(element, "outOfService"),
        }
    }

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
        common: fn(&T) -> &RollingStock,
    ) -> RollingStockList<T> {
        let mut keys = HashSet::new();
        let (entries, duplicates) = all.partition(|item| keys.insert(common(item).key()));
        RollingStockList {
            entries,
            duplicates,
        }
    }
}

fn id(element: Node<'_, '_>, attribute: &str) -> Option<String> {
    element
        .attribute(attribute)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}
