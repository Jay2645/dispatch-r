//! The values that cars and locomotives have in common in
//! [JMRI](https://www.jmri.org/)'s Operations files. `RollingStockList` is the
//! list of cars or locomotives read from one of those files.

use std::collections::{HashMap, HashSet};

use roxmltree::Node;

use crate::record_file::{children, flag, is_true, text_or_empty, whole_number};

/// The location and track where a car or locomotive is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The ID of the location, such as `4`. If no location has this ID, JMRI
    /// ignores the ID.
    pub location_id: String,
    /// The ID of the track. If there is no track, this value is `None`. If the
    /// location has no track with this ID, JMRI ignores the ID.
    pub track_id: Option<String>,
}

/// The train and destination that JMRI has for a car or locomotive. A car or
/// locomotive can have a destination without a train.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TrainStatus {
    /// The ID of the train that the car or locomotive is on. If the file has no
    /// train ID, this value is `None`.
    pub train_id: Option<String>,
    /// The name of the car's or locomotive's train. If the car or locomotive is
    /// not on a train, the name is empty.
    pub train_name: String,
    /// The ID of the location where the car or locomotive will be set out next.
    /// If there is no destination, this value is `None`.
    pub destination_id: Option<String>,
    /// The ID of the track where the car or locomotive will be set out next. If
    /// no track is chosen, this value is `None`.
    pub destination_track_id: Option<String>,
}

/// A car or locomotive that you read from a file has these values. A car or
/// locomotive that you add has them too. An empty text field means that nothing
/// is recorded.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RollingStock {
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The road number, such as `12345`, or `12345-7` on a layout that adds a
    /// suffix to tell two models with the same number apart.
    pub road_number: String,
    /// The type, such as Boxcar or Diesel.
    pub type_name: String,
    /// The scale length in the layout's length unit. If a file gives no whole
    /// number, this value is `None`. A new car with `None` is saved with the
    /// length 0, which JMRI writes for a car with no length.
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
    /// Where the car or locomotive is. If it has no location, this value is
    /// `None`.
    pub place: Option<Place>,
    /// Whether JMRI marks the location as unknown.
    pub location_unknown: bool,
    /// Whether JMRI marks the car or locomotive as out of service.
    pub out_of_service: bool,
}

impl TrainStatus {
    // `current` is the entry that shows where the car or locomotive is now.
    pub(crate) fn from_element(current: Node<'_, '_>) -> TrainStatus {
        TrainStatus {
            train_id: id(current, "trainId"),
            train_name: text_or_empty(current, "train"),
            destination_id: id(current, "destinationId"),
            destination_track_id: id(current, "secDestinationId"),
        }
    }
}

impl RollingStock {
    // `element` is the entry for the car or locomotive. JMRI numbers the clones
    // of a car or locomotive in the order it makes them. JMRI deletes each
    // clone after a train delivers it. If there are clones, `current` is the
    // clone with the lowest number. If there are no clones, `current` is
    // `element`. `locUnknown` is how JMRI marks a car or locomotive that has
    // gone missing. JMRI does not write `locUnknown` on a clone. We look for
    // `locUnknown` on both `current` and `element`. A track ID means nothing
    // without a location ID. If there is no location ID, we drop the track ID.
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
            place: id(current, "locationId").map(|location_id| Place {
                location_id,
                track_id: id(current, "secLocationId"),
            }),
            location_unknown: is_true(element, "locUnknown") || is_true(current, "locUnknown"),
            out_of_service: is_true(element, "outOfService"),
        }
    }

    // The location and track IDs to write to the file. If an ID is empty, we
    // leave it out of the file.
    pub(crate) fn location_id(&self) -> &str {
        self.place.as_ref().map_or("", |place| &place.location_id)
    }

    pub(crate) fn track_id(&self) -> &str {
        let track = self
            .place
            .as_ref()
            .and_then(|place| place.track_id.as_deref());
        track.unwrap_or_default()
    }

    /// The road name and road number joined, such as `ATSF12345-7`. JMRI uses
    /// this as the ID of the car or locomotive. If the `id` in the file is
    /// different, JMRI replaces it.
    pub fn key(&self) -> String {
        joined_key(&self.road_name, &self.road_number)
    }

    /// For each value of a car or locomotive, the name and the text of the XML
    /// attribute that stores it. If there is no length, the text is 0.
    pub(crate) fn attributes(&self) -> [(&'static str, String); 12] {
        [
            ("roadName", self.road_name.clone()),
            ("roadNumber", self.road_number.clone()),
            ("type", self.type_name.clone()),
            ("length", self.length.unwrap_or_default().to_string()),
            ("color", self.color.clone()),
            ("built", self.built.clone()),
            ("locationId", self.location_id().to_owned()),
            ("secLocationId", self.track_id().to_owned()),
            ("owner", self.owner.clone()),
            ("locUnknown", flag(self.location_unknown).to_owned()),
            ("outOfService", flag(self.out_of_service).to_owned()),
            ("comment", self.comment.clone()),
        ]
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
