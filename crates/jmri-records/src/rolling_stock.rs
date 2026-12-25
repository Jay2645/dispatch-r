//! The values that cars and locomotives have in common in
//! [JMRI](https://www.jmri.org/)'s Operations files. `RollingStockList` is the
//! list of cars or locomotives read from one of those files.

use std::collections::{HashMap, HashSet};

use roxmltree::Node;

use crate::record_file::{children, is_true, text_or_empty, whole_number};

/// The location and the track where a car or a locomotive is.
#[derive(Debug, Clone, Copy)]
pub struct CarPlace<'a> {
    /// JMRI's number for the location, such as `4`.
    pub location_id: &'a str,
    /// The ID of the track. If the car or locomotive is not on a track, this is
    /// `None`.
    pub track_id: Option<&'a str>,
}

/// The values that a new car and a new locomotive both have. If you have
/// nothing to record in a field, set it to empty text or `None`.
#[derive(Debug, Clone, Copy)]
pub struct NewRollingStock<'a> {
    /// The road name, such as `ATSF`.
    pub road_name: &'a str,
    /// The road number. If the number has a suffix such as `-7`, include the
    /// suffix.
    pub road_number: &'a str,
    /// The type, such as Boxcar or Diesel.
    pub type_name: &'a str,
    /// The name of a color, such as `Silver`.
    pub color: &'a str,
    /// When the car or locomotive was built, such as `1957`.
    pub built: &'a str,
    /// The name of the person who owns the car or locomotive.
    pub owner: &'a str,
    /// Any note about the car or locomotive.
    pub comment: &'a str,
    /// Where the car or locomotive is. If it is at no location, this is `None`.
    pub place: Option<CarPlace<'a>>,
    /// Whether the car or locomotive is out of service.
    pub out_of_service: bool,
}

impl<'a> NewRollingStock<'a> {
    /// The ID that JMRI makes from the road name and number.
    pub(crate) fn id(&self) -> String {
        joined_key(self.road_name, self.road_number)
    }

    /// The location's ID. If there is no location, this is empty text.
    pub(crate) fn location_id(&self) -> &'a str {
        self.place.map_or("", |place| place.location_id)
    }

    /// The track's ID. If there is no track, this is empty text.
    pub(crate) fn track_id(&self) -> &'a str {
        self.place
            .and_then(|place| place.track_id)
            .unwrap_or_default()
    }
}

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
    /// The ID of the current location, or `None` if there is none. If no
    /// location has this ID, JMRI treats the car or locomotive as being at no
    /// location.
    pub location_id: Option<String>,
    /// The ID of the current track, or `None` if there is none. If the location
    /// has no track with this ID, JMRI treats the car or locomotive as being on
    /// no track.
    pub track_id: Option<String>,
    /// The ID of the train that the car or locomotive is on, or `None` if the
    /// file has no train ID.
    pub train_id: Option<String>,
    /// The name of the train that the car or locomotive is on, or empty if it
    /// is not on a train.
    pub train_name: String,
    /// The ID of the location where the car or locomotive will be set out next,
    /// or `None` if it has no destination.
    pub destination_id: Option<String>,
    /// The ID of the track where the car or locomotive will be set out next, or
    /// `None` if no track is chosen.
    pub destination_track_id: Option<String>,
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
            train_id: id(current, "trainId"),
            train_name: text_or_empty(current, "train"),
            destination_id: id(current, "destinationId"),
            destination_track_id: id(current, "secDestinationId"),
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

impl<T> Default for RollingStockList<T> {
    fn default() -> Self {
        RollingStockList {
            entries: Vec::new(),
            duplicates: Vec::new(),
        }
    }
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

        let lowest_clones = lowest_clones(clones);
        let current = |item| {
            lowest_clones
                .get(&road_name_and_number(item))
                .map_or(item, |(_, clone)| *clone)
        };

        RollingStockList {
            entries: entries
                .into_iter()
                .map(|item| read_item(item, current(item)))
                .collect(),
            duplicates: duplicates
                .into_iter()
                .map(|item| read_item(item, item))
                .collect(),
        }
    }
}

pub(crate) fn joined_key(road_name: &str, road_number: &str) -> String {
    format!("{road_name}{road_number}")
}

fn road_name_and_number<'a>(element: Node<'a, '_>) -> (&'a str, &'a str) {
    (
        element.attribute("roadName").unwrap_or_default(),
        element.attribute("roadNumber").unwrap_or_default(),
    )
}

/// Finds the clone with the lowest number for each car or locomotive that has
/// clones. The key is the road name and road number of the original.
fn lowest_clones<'a, 'input>(
    clones: Vec<Node<'a, 'input>>,
) -> HashMap<(&'a str, &'a str), (u32, Node<'a, 'input>)> {
    let mut lowest_clones = HashMap::new();

    for clone in clones {
        let Some((original, number)) = original_and_clone_number(clone) else {
            continue;
        };

        let lowest = lowest_clones.entry(original).or_insert((number, clone));

        if number < lowest.0 {
            *lowest = (number, clone);
        }
    }

    lowest_clones
}

/// Splits a clone's road number, such as `200-(Clone)0002`. Returns the road
/// name and road number of the original, and the number JMRI gave the clone.
fn original_and_clone_number<'a>(clone: Node<'a, '_>) -> Option<((&'a str, &'a str), u32)> {
    let (road_name, road_number) = road_name_and_number(clone);
    let (original_number, clone_number) = road_number.rsplit_once("-(Clone)")?;
    Some(((road_name, original_number), clone_number.parse().ok()?))
}

fn id(element: Node<'_, '_>, attribute: &str) -> Option<String> {
    element
        .attribute(attribute)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
}
