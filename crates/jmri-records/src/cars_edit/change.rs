//! Changes and deletes the cars that are in the car file. See "A changed car or
//! locomotive" in `docs/reference/jmri-inventory-files.md`.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use roxmltree::Node;

use super::name_lists::{NameList, add_names};
use super::{ATTRIBUTE_ORDER, CarEditError, flag, joined, ounces, value_of};
use crate::cars::CAR_FILE;
use crate::edit::{EditError, Edits, NewElement};
use crate::record_file::{children, is_true};
use crate::rolling_stock::{Place, joined_key};

/// A new value for one field of a car. To clear the field, give empty text.
#[derive(Debug, Clone, Copy)]
pub enum CarValue<'a> {
    /// The railroad that the car belongs to.
    RoadName(&'a str),
    /// The number that is painted on the car.
    RoadNumber(&'a str),
    /// What sort of car this is, such as a boxcar.
    Type(&'a str),
    /// The scale length.
    Length(u32),
    /// The weight of the real car in tons.
    WeightTons(u32),
    /// The name of a color.
    Color(&'a str),
    /// The weight of the model car in ounces.
    Weight(&'a str),
    /// When the car was built.
    Built(&'a str),
    /// The name of the person who owns the model car.
    Owner(&'a str),
    /// Any note about the car.
    Comment(&'a str),
    /// The car's location, or `None` for no location.
    Place(Option<&'a Place>),
    /// Whether the car is out of service.
    OutOfService(bool),
    /// Whether nobody knows where the car is.
    LocationUnknown(bool),
}

/// The new values for one car.
#[derive(Debug, Clone, Copy)]
pub struct CarChange<'a> {
    /// The car's road name and road number written together, as in `ATSF1`.
    pub key: &'a str,
    /// The values to set. The car keeps its other values.
    pub values: &'a [CarValue<'a>],
}

/// Gives cars new values in the text of `operations/OperationsCarRoster.xml`
/// and returns the new text. If a new road, type, color, length, or owner is
/// missing from [JMRI](https://www.jmri.org/)'s lists, the function adds it.
///
/// # Errors
///
/// If the file has no car with one of the keys, returns
/// [`CarEditError::NoSuchCar`]. If another car already has the new road name
/// and number, returns [`CarEditError::IdInUse`]. If one field of a car gets
/// two values, returns [`CarEditError::Edit`]. The other errors are the same as
/// those of [`add_cars`](super::add_cars). If a changed car has entries inside
/// it, returns [`CarEditError::HasChildren`].
///
/// If you change a car's weight or length, its `weightTons` stays as it was. If
/// a JMRI train uses a car that you rename, JMRI's clone of the car keeps the
/// old road name and number. Before you call this function, make sure that no
/// locomotive has a new road name and number. Make sure that JMRI accepts each
/// new road number, and that JMRI's trains can handle each changed car. If you
/// keep your own record of a car by its key, give the record the new key.
pub fn change_cars(contents: &[u8], changes: &[CarChange<'_>]) -> Result<String, CarEditError> {
    let document = CAR_FILE.parse(contents)?;
    let list = CAR_FILE.find_list(&document)?;
    let cars = cars_by_key(list);
    let mut rewrites = HashMap::new();
    let mut names = Vec::new();

    for change in changes {
        let car = *cars
            .get(change.key)
            .ok_or_else(|| CarEditError::NoSuchCar(change.key.to_owned()))?;

        let rewrite = match rewrites.entry(car.id()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(Rewrite::of(car)?),
        };

        for value in change.values {
            rewrite.apply(*value)?;
            names.extend(listed_name(*value));
        }
    }

    let mut rewrites: Vec<_> = rewrites.into_values().collect();
    set_ids(list, &mut rewrites)?;
    let mut edits = Edits::new(&document);
    write_back(&mut edits, list, rewrites)?;
    let root = document.root_element();
    add_names::<CarEditError>(&mut edits, root, CAR_FILE.name, names)?;
    Ok(edits.apply()?)
}

/// Deletes cars from the text of the car file. If you delete the lead car of a
/// kernel, another car in the kernel becomes the lead.
///
/// # Errors
///
/// If you give a key that no car in the file has, the function returns
/// [`CarEditError::NoSuchCar`]. If the file cannot be read, returns
/// [`CarEditError::File`]. If the new lead car's entry in the file has anything
/// inside it, such as a comment, the function returns
/// [`CarEditError::HasChildren`].
///
/// Before you delete a car with this function, make sure that no JMRI train
/// uses that car. If the car is in a kernel, ask your program's user before you
/// delete it. JMRI's clones of a deleted car stay in the file.
pub fn delete_cars(contents: &[u8], keys: &[&str]) -> Result<String, CarEditError> {
    let document = CAR_FILE.parse(contents)?;
    let list = CAR_FILE.find_list(&document)?;
    let mut cars = cars_by_key(list);
    let mut edits = Edits::new(&document);
    // The entry that JMRI loads for each deleted car.
    let mut loaded = Vec::new();
    let mut removed = Vec::new();

    for key in keys {
        let car = cars
            .remove(*key)
            .ok_or_else(|| CarEditError::NoSuchCar((*key).to_owned()))?;
        loaded.push(car);

        // If only the first of two entries for one car went, JMRI would load
        // the second entry. Another car can have the same ID, and it stays.
        for entry in originals(list).filter(|entry| same_car(*entry, car)) {
            edits.remove(entry)?;
            removed.push(entry);
        }
    }

    let leads = new_leads(list, &loaded, &removed)?;
    write_back(&mut edits, list, leads)?;
    Ok(edits.apply()?)
}

fn same_car(entry: Node<'_, '_>, other: Node<'_, '_>) -> bool {
    ["roadName", "roadNumber"]
        .iter()
        .all(|name| value_of(entry, name) == value_of(other, name))
}

/// If the lead car of a kernel is deleted, JMRI makes the first car left in the
/// kernel its lead.
fn new_leads<'a, 'input>(
    list: Node<'a, 'input>,
    loaded: &[Node<'a, 'input>],
    removed: &[Node<'a, 'input>],
) -> Result<Vec<Rewrite<'a, 'input>>, CarEditError> {
    let mut leaderless: HashSet<&str> = loaded
        .iter()
        .filter(|car| is_true(**car, "leadKernel"))
        .map(|car| value_of(*car, "kernel"))
        .filter(|kernel| !kernel.is_empty())
        .collect();

    children(list, "car")
        .filter(|car| !removed.contains(car))
        .filter(|car| leaderless.remove(value_of(*car, "kernel")))
        .map(|car| {
            let mut rewrite = Rewrite::of(car)?;
            rewrite.set("leadKernel", "true");
            Ok(rewrite)
        })
        .collect()
}

/// Every car in the list except JMRI's clones. A clone is the copy that JMRI
/// makes of a car that a train will set out on the way.
fn originals<'a, 'input>(list: Node<'a, 'input>) -> impl Iterator<Item = Node<'a, 'input>> {
    children(list, "car").filter(|car| !is_true(*car, "clone"))
}

/// If two cars have the same ID, JMRI keeps the first car.
fn cars_by_key<'a, 'input>(list: Node<'a, 'input>) -> HashMap<String, Node<'a, 'input>> {
    let mut cars = HashMap::new();

    for car in originals(list) {
        cars.entry(joined(car)).or_insert(car);
    }

    cars
}

/// One car's entry as it will be written again.
struct Rewrite<'a, 'input> {
    car: Node<'a, 'input>,
    attributes: Vec<(&'a str, String)>,
    /// The attributes that have been given a new value.
    given: HashSet<&'static str>,
}

impl<'a, 'input> Rewrite<'a, 'input> {
    fn of(car: Node<'a, 'input>) -> Result<Self, CarEditError> {
        // Writing the entry again would lose anything that is inside it, and
        // any attribute that has a namespace.
        if car.has_children()
            || car
                .attributes()
                .any(|attribute| attribute.namespace().is_some())
        {
            return Err(CarEditError::HasChildren(joined(car)));
        }

        let attributes = car
            .attributes()
            .map(|attribute| (attribute.name(), attribute.value().to_owned()))
            .collect();
        Ok(Rewrite {
            car,
            attributes,
            given: HashSet::new(),
        })
    }

    fn get(&self, name: &str) -> &str {
        let found = self.attributes.iter().find(|(other, _)| *other == name);
        found.map_or("", |(_, value)| value)
    }

    /// Sets an attribute where it is. A new attribute goes in JMRI's order.
    fn set(&mut self, name: &'static str, value: &str) {
        if let Some(found) = self.attributes.iter_mut().find(|(other, _)| *other == name) {
            value.clone_into(&mut found.1);
            return;
        }

        let rank = |name: &str| ATTRIBUTE_ORDER.iter().position(|other| *other == name);
        let at = self
            .attributes
            .iter()
            .position(|(other, _)| rank(other) > rank(name))
            .unwrap_or(self.attributes.len());
        self.attributes.insert(at, (name, value.to_owned()));
    }

    /// Gives the car one new value. A second value for one field is refused.
    fn apply(&mut self, value: CarValue<'_>) -> Result<(), CarEditError> {
        match value {
            CarValue::RoadName(name) => self.give("roadName", name),
            CarValue::RoadNumber(number) => self.give("roadNumber", number),
            CarValue::Type(name) => self.give("type", name),
            CarValue::Length(length) => self.give("length", &length.to_string()),
            CarValue::WeightTons(tons) => self.give("weightTons", &tons.to_string()),
            CarValue::Weight(weight) if ounces(weight).is_none() => {
                Err(CarEditError::BadWeight(weight.to_owned()))
            }
            CarValue::Weight(weight) => self.give("weight", weight),
            CarValue::Color(name) => self.give("color", name),
            CarValue::Built(built) => self.give("built", built),
            CarValue::Owner(name) => self.give("owner", name),
            CarValue::Comment(comment) => self.give("comment", comment),
            CarValue::OutOfService(out) => self.give("outOfService", flag(out)),
            CarValue::LocationUnknown(unknown) => self.give("locUnknown", flag(unknown)),
            CarValue::Place(place) => {
                let track = place.and_then(|place| place.track_id.as_deref());
                self.give("secLocationId", track.unwrap_or_default())?;
                self.give("locationId", place.map_or("", |place| &place.location_id))
            }
        }
    }

    fn give(&mut self, name: &'static str, value: &str) -> Result<(), CarEditError> {
        if !self.given.insert(name) {
            return Err(EditError::Overlap.into());
        }

        // JMRI writes these three and the length even if they are empty.
        if value.is_empty() && !["roadName", "roadNumber", "type"].contains(&name) {
            self.attributes.retain(|(other, _)| *other != name);
            return Ok(());
        }

        self.set(name, value);
        Ok(())
    }

    fn borrowed(&self) -> Vec<(&str, &str)> {
        self.attributes
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect()
    }
}

/// Gives each changed car the ID that matches its road name and number.
fn set_ids(list: Node<'_, '_>, rewrites: &mut [Rewrite<'_, '_>]) -> Result<(), CarEditError> {
    let mut ids: HashSet<String> = children(list, "car").map(joined).collect();
    let mut renamed = Vec::new();

    for rewrite in rewrites {
        let id = joined_key(rewrite.get("roadName"), rewrite.get("roadNumber"));

        if id == joined(rewrite.car) {
            continue;
        }

        ids.remove(&joined(rewrite.car));
        renamed.push((rewrite, id));
    }

    // Every old ID is free before any new one is taken, so two cars can trade.
    for (rewrite, id) in renamed {
        if !ids.insert(id.clone()) {
            return Err(CarEditError::IdInUse(id));
        }

        rewrite.set("id", &id);
    }

    Ok(())
}

/// Takes the changed cars out of the list and puts each one back in the order
/// of its ID.
fn write_back(
    edits: &mut Edits<'_>,
    list: Node<'_, '_>,
    mut rewrites: Vec<Rewrite<'_, '_>>,
) -> Result<(), EditError> {
    rewrites.sort_by_cached_key(|rewrite| rewrite.get("id").to_owned());
    let staying: Vec<_> = children(list, "car")
        .filter(|car| !rewrites.iter().any(|rewrite| rewrite.car == *car))
        .collect();

    for rewrite in &rewrites {
        edits.remove(rewrite.car)?;
        let attributes = rewrite.borrowed();
        // A car with the same ID was after this one, and it stays after.
        let after = staying
            .iter()
            .find(|car| *joined(**car) >= *rewrite.get("id"));

        let element = NewElement {
            name: "car",
            attributes: &attributes,
        };

        match after {
            Some(after) => edits.insert_before(*after, &element)?,
            None => edits.append_child(list, &element)?,
        }
    }

    Ok(())
}

/// The name to add to one of JMRI's lists for a new value. If the new owner is
/// empty, the name is empty, as it is for a new car.
fn listed_name(value: CarValue<'_>) -> Option<(NameList, String)> {
    let (list, name) = match value {
        CarValue::RoadName(name) => (NameList::Roads, name.to_owned()),
        CarValue::Type(name) => (NameList::Types, name.to_owned()),
        CarValue::Color(name) => (NameList::Colors, name.to_owned()),
        CarValue::Length(length) => (NameList::Lengths, length.to_string()),
        CarValue::Owner(name) => (NameList::Owners, name.to_owned()),
        _ => return None,
    };

    let needed = !name.is_empty() || list == NameList::Owners;
    needed.then_some((list, name))
}
