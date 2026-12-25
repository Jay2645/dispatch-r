//! Adds, changes, and deletes cars in [JMRI](https://www.jmri.org/)'s
//! `operations/OperationsCarRoster.xml`. See "A new car" in
//! `docs/reference/jmri-inventory-files.md` for what JMRI writes. New roads,
//! types, colors, lengths, and owners are added to JMRI's lists.

use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use roxmltree::Node;

use crate::cars::CAR_FILE;
use crate::edit::{EditError, Edits, NewElement};
use crate::record_file::{RecordFileError, children};
use crate::rolling_stock::{RollingStock, joined_key};

mod change;
pub(crate) mod name_lists;

pub use change::{CarChange, CarValue, change_cars, delete_cars};
use name_lists::{NameList, add_names};

/// A car to add.
#[derive(Debug, Clone, Default)]
pub struct NewCar<'a> {
    /// The values that cars and locomotives have in common.
    pub common: RollingStock,
    /// The weight of the model car in ounces, such as `2.5`.
    pub weight: &'a str,
    /// Whether the car is a caboose.
    pub caboose: bool,
    /// Whether the car is a passenger car.
    pub passenger: bool,
}

/// The order in which JMRI writes a car's attributes.
const ATTRIBUTE_ORDER: [&str; 29] = [
    "id",
    "roadName",
    "roadNumber",
    "type",
    "length",
    "color",
    "weight",
    "weightTons",
    "built",
    "locationId",
    "secLocationId",
    "moves",
    "date",
    "selected",
    "owner",
    "value",
    "rfid",
    "locUnknown",
    "outOfService",
    "blocking",
    "comment",
    "passenger",
    "hazardous",
    "caboose",
    "fred",
    "utility",
    "kernel",
    "leadKernel",
    "load",
];

/// Why the cars could not be edited.
#[derive(Debug)]
pub enum CarEditError {
    /// The file could not be read, or one of its lists is missing.
    File(RecordFileError),
    /// The file has no car with this key.
    NoSuchCar(String),
    /// The car with this key has entries or attributes inside it that could not
    /// be written back.
    HasChildren(String),
    /// Another car already has this ID.
    IdInUse(String),
    /// A car's weight is not written as ounces, such as `2.5`.
    BadWeight(String),
    /// The cars could not be put into the file's text.
    Edit(EditError),
}

impl fmt::Display for CarEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CarEditError::File(error) => error.fmt(f),
            CarEditError::NoSuchCar(key) => write!(f, "there is no car {key:?}"),
            CarEditError::HasChildren(key) => {
                write!(f, "rewriting the car {key:?} would lose data")
            }
            CarEditError::IdInUse(id) => write!(f, "another car already has the ID {id:?}"),
            CarEditError::BadWeight(weight) => write!(f, "{weight:?} is not a weight"),
            CarEditError::Edit(error) => error.fmt(f),
        }
    }
}

impl Error for CarEditError {}

impl From<RecordFileError> for CarEditError {
    fn from(error: RecordFileError) -> Self {
        CarEditError::File(error)
    }
}

impl From<EditError> for CarEditError {
    fn from(error: EditError) -> Self {
        CarEditError::Edit(error)
    }
}

/// Adds cars to the text of `operations/OperationsCarRoster.xml`, adds their
/// new names to JMRI's lists, and returns the new text. `scale` is the scale
/// number in `operations/Operations.xml`, from 1 to 12.
///
/// # Errors
///
/// If the file cannot be read, returns [`CarEditError::File`]. If another car
/// has the same road name and number, joined, returns
/// [`CarEditError::IdInUse`]. If a value has a character that XML forbids,
/// returns [`CarEditError::Edit`]. A weight that is not a number gives
/// [`CarEditError::BadWeight`].
///
/// A `scale` that is not from 1 to 12 is not an error. A car that is weighed by
/// its model then gets no `weightTons`.
///
/// The function returns no error for a road number that JMRI refuses, or that a
/// locomotive has. The caller has to check both.
pub fn add_cars(contents: &[u8], scale: u32, cars: &[NewCar<'_>]) -> Result<String, CarEditError> {
    let document = CAR_FILE.parse(contents)?;
    let list = CAR_FILE.find_list(&document)?;
    let root = document.root_element();
    let load = empty_load(root)?;
    let mut ids: HashSet<String> = children(list, "car").map(joined).collect();
    let mut names = Vec::new();
    let mut edits = Edits::new(&document);

    // JMRI sorts the cars by ID. If several new cars belong at the same spot in
    // the file, this order is the order they are written in.
    let mut cars: Vec<_> = cars.iter().map(|car| (car.common.key(), car)).collect();
    cars.sort_by(|(id, _), (other, _)| id.cmp(other));

    for (id, car) in cars {
        if !ids.insert(id.clone()) {
            return Err(CarEditError::IdInUse(id));
        }

        let ounces =
            ounces(car.weight).ok_or_else(|| CarEditError::BadWeight(car.weight.to_owned()))?;

        let length = car.common.length.unwrap_or_default().to_string();
        let tons = weight_tons(car, ounces, scale);
        let attributes = attributes(&id, car, &length, tons.as_deref(), load);
        let new = NewElement {
            name: "car",
            attributes: &attributes,
        };
        // The road name and number of each car in the file decide where the new
        // car goes. A stored `id` may be out of date, and JMRI rebuilds it.
        let after = children(list, "car").find(|car| joined(*car) > id);

        match after {
            Some(sibling) => edits.insert_before(sibling, &new)?,
            None => edits.append_child(list, &new)?,
        }

        names.extend(listed_names(car));
    }

    add_names::<CarEditError>(&mut edits, root, CAR_FILE.name, names)?;
    Ok(edits.apply()?)
}

/// The names that JMRI's lists must hold for a new car, such as its road and
/// color.
fn listed_names(car: &NewCar<'_>) -> impl Iterator<Item = (NameList, String)> {
    let named = [
        (NameList::Roads, car.common.road_name.clone()),
        (NameList::Types, car.common.type_name.clone()),
        (NameList::Colors, car.common.color.clone()),
        (
            NameList::Lengths,
            car.common.length.unwrap_or_default().to_string(),
        ),
    ];

    // If a new car has no owner, the list of owners gets an empty name. If the
    // list has no empty name, JMRI asks the person who edits the car whether to
    // add one.
    let owner = (NameList::Owners, car.common.owner.clone());
    named
        .into_iter()
        .filter(|(_, value)| !value.is_empty())
        .chain([owner])
}

/// If a car has no load, JMRI gives it the default load. The default is usually
/// `E`.
fn empty_load<'a>(root: Node<'a, '_>) -> Result<&'a str, CarEditError> {
    let missing = RecordFileError::MissingList {
        file: CAR_FILE.name,
        element: "defaults",
    };
    children(root, "loads")
        .flat_map(|loads| children(loads, "defaults"))
        .find_map(|defaults| defaults.attribute("empty"))
        .ok_or(CarEditError::File(missing))
}

pub(crate) fn value_of<'a>(element: Node<'a, '_>, name: &str) -> &'a str {
    element.attribute(name).unwrap_or_default()
}

pub(crate) fn joined(car: Node<'_, '_>) -> String {
    joined_key(value_of(car, "roadName"), value_of(car, "roadNumber"))
}

/// JMRI writes some attributes only if they are true. The function returns the
/// value to write for one of them.
pub(crate) fn flag(set: bool) -> &'static str {
    if set { "true" } else { "" }
}

/// The attributes of a new car, in the order JMRI writes them.
fn attributes<'a>(
    id: &'a str,
    car: &'a NewCar<'a>,
    length: &'a str,
    tons: Option<&'a str>,
    load: &'a str,
) -> Vec<(&'static str, &'a str)> {
    // JMRI writes these even if they are empty. The others in this function
    // that JMRI always writes are never empty.
    let always = ["id", "roadName", "roadNumber", "type", "date", "load"];

    let mut attributes = vec![
        ("id", id),
        ("roadName", &car.common.road_name),
        ("roadNumber", &car.common.road_number),
        ("type", &car.common.type_name),
        ("length", length),
        ("color", &car.common.color),
        ("weight", car.weight),
        ("weightTons", tons.unwrap_or_default()),
        ("built", &car.common.built),
        ("locationId", car.common.location_id()),
        ("secLocationId", car.common.track_id()),
        ("moves", "0"),
        ("date", ""),
        ("selected", "false"),
        ("owner", &car.common.owner),
        ("locUnknown", flag(car.common.location_unknown)),
        ("outOfService", flag(car.common.out_of_service)),
        ("comment", &car.common.comment),
        ("passenger", flag(car.passenger)),
        ("caboose", flag(car.caboose)),
        ("load", load),
    ];
    attributes.retain(|(name, value)| !value.is_empty() || always.contains(name));
    attributes
}

/// The number of ounces in a weight, or `None` if the text is not a weight.
/// Empty text is a car with no weight, which is 0 ounces.
fn ounces(text: &str) -> Option<f64> {
    if text.is_empty() {
        return Some(0.0);
    }

    let plain = text
        .chars()
        .all(|letter| letter.is_ascii_digit() || letter == '.');
    text.parse().ok().filter(|_| plain)
}

/// Works out a new car's weight in tons, as JMRI would. If the scale is not
/// known, returns `None`, and the car is written without `weightTons`.
fn weight_tons(car: &NewCar<'_>, ounces: f64, scale: u32) -> Option<String> {
    if car.caboose || car.passenger {
        return Some((u64::from(car.common.length.unwrap_or_default()) * 9 / 10).to_string());
    }

    // A car with no weight is 0 tons even if the scale is unknown.
    if car.weight.is_empty() {
        return Some("0".to_owned());
    }

    // The numbers 1 to 12 stand for Z, N, TT, HOn3, OO, HO, Sn3, S, On3, O,
    // Gauge 1, and G.
    let factor = match scale {
        1 => 130.0,
        2 => 80.0,
        3 => 36.0,
        4..=6 => 20.0,
        7 => 16.0,
        8 => 14.0,
        9 => 8.0,
        10 => 5.0,
        11 | 12 => 2.0,
        _ => return None,
    };

    Some(format!("{}", (ounces * factor).trunc()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rolling_stock::Place;

    // `change_cars` places a new attribute by `ATTRIBUTE_ORDER`, and `add_cars`
    // has a list of its own. Both lists have to agree.
    #[test]
    fn a_new_car_has_its_attributes_in_the_order_that_jmri_writes() {
        let car = NewCar {
            common: RollingStock {
                road_name: "A".to_owned(),
                road_number: "1".to_owned(),
                type_name: "B".to_owned(),
                length: Some(1),
                color: "C".to_owned(),
                built: "1".to_owned(),
                owner: "D".to_owned(),
                comment: "E".to_owned(),
                place: Some(Place {
                    location_id: "1".to_owned(),
                    track_id: Some("1s1".to_owned()),
                }),
                out_of_service: true,
                location_unknown: true,
            },
            weight: "1",
            caboose: true,
            passenger: true,
        };
        let ranks: Vec<_> = attributes("A1", &car, "1", Some("1"), "E")
            .iter()
            .map(|(name, _)| ATTRIBUTE_ORDER.iter().position(|other| other == name))
            .collect();

        assert!(ranks.iter().all(Option::is_some));
        assert!(ranks.is_sorted());
    }
}
