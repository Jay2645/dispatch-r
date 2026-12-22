//! The values that cars and locomotives have in common in
//! [JMRI](https://www.jmri.org/)'s Operations files. `RollingStockList` is the
//! list of cars or locomotives read from one of those files.

use std::collections::HashSet;

use roxmltree::Node;

use crate::record_file::{children, is_true, text_or_empty, whole_number};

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
    // `element` is the entry for the car or locomotive. JMRI numbers its clones
    // in the order it makes them, and deletes each one after a train delivers
    // it. The clone with the lowest number shows where the car or locomotive is
    // now. `current` is that clone, or `element` if there are no clones.
    // `locUnknown` is how JMRI marks a car or locomotive that has gone missing.
    // JMRI leaves `locUnknown` off the clones, so we check `element` as well.
    pub(crate) fn from_elements(element: Node<'_, '_>, current: Node<'_, '_>) -> RollingStock {
        RollingStock {
            road_name: text_or_empty(element, "roadName"),
            road_number: text_or_empty(element, "roadNumber"),
            type_name: text_or_empty(element, "type"),
            length: whole_number(element, "length"),
            color: text_or_empty(element, "color"),
            built: text_or_empty(element, "built"),
            owner: text_or_empty(element, "owner"),
            comment: text_or_empty(element, "comment"),
            location_id: id(current, "locationId"),
            track_id: id(current, "secLocationId"),
            location_unknown: is_true(element, "locUnknown") || is_true(current, "locUnknown"),
            out_of_service: is_true(element, "outOfService"),
        }
    }

    /// The road name and road number joined, such as `ATSF12345-7`. JMRI uses
    /// this as the ID of the car or locomotive. If the `id` in the file is
    /// different, JMRI replaces it.
    pub fn key(&self) -> String {
        joined_key(&self.road_name, &self.road_number)
    }
}

/// The cars or locomotives in an Operations file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RollingStockList<T> {
    /// The cars or locomotives, in the order they appear in the file. If two
    /// have the same ID, we keep only the first. We skip JMRI's clones, which
    /// are temporary copies of a car or locomotive.
    pub entries: Vec<T>,
    /// The cars or locomotives with the same ID as an earlier one in the file.
    /// JMRI drops these duplicates when it loads the file.
    pub duplicates: Vec<T>,
}

impl<T> RollingStockList<T> {
    pub(crate) fn read<'a, 'input>(
        list: Node<'a, 'input>,
        name: &'static str,
        read_item: impl Fn(Node<'a, 'input>, Node<'a, 'input>) -> T,
    ) -> RollingStockList<T> {
        let (clones, items): (Vec<_>, Vec<_>) =
            children(list, name).partition(|element| is_true(*element, "clone"));

        let mut keys = HashSet::new();
        let (entries, duplicates): (Vec<_>, Vec<_>) = items.into_iter().partition(|item| {
            let (road_name, road_number) = road_name_and_number(*item);
            keys.insert(joined_key(road_name, road_number))
        });

        RollingStockList {
            entries: entries
                .into_iter()
                .map(|item| read_item(item, lowest_clone(item, &clones).unwrap_or(item)))
                .collect(),
            duplicates: duplicates
                .into_iter()
                .map(|item| read_item(item, item))
                .collect(),
        }
    }
}

fn joined_key(road_name: &str, road_number: &str) -> String {
    format!("{road_name}{road_number}")
}

fn road_name_and_number<'a>(element: Node<'a, '_>) -> (&'a str, &'a str) {
    (
        element.attribute("roadName").unwrap_or_default(),
        element.attribute("roadNumber").unwrap_or_default(),
    )
}

fn lowest_clone<'a, 'input>(
    item: Node<'a, 'input>,
    clones: &[Node<'a, 'input>],
) -> Option<Node<'a, 'input>> {
    let own_clones = clones
        .iter()
        .filter_map(|clone| Some((clone_number(*clone, item)?, *clone)));
    let (_, lowest) = own_clones.min_by_key(|(number, _)| *number)?;
    Some(lowest)
}

/// If `clone` was made from `item`, returns the number JMRI gave the clone,
/// such as 2 for `200-(Clone)0002`. Otherwise, returns `None`.
fn clone_number(clone: Node<'_, '_>, item: Node<'_, '_>) -> Option<u32> {
    let (clone_road_name, clone_road_number) = road_name_and_number(clone);
    let (road_name, road_number) = road_name_and_number(item);

    if clone_road_name != road_name {
        return None;
    }

    clone_road_number
        .strip_prefix(road_number)?
        .strip_prefix("-(Clone)")?
        .parse()
        .ok()
}

fn id(element: Node<'_, '_>, attribute: &str) -> Option<String> {
    element
        .attribute(attribute)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}
