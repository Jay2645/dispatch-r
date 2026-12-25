//! Changes and deletes the cars that are in the car file. See "A changed car or
//! locomotive" in `docs/reference/jmri-inventory-files.md`.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use roxmltree::Node;

use super::name_lists::{NameList, add_names};
use super::{ATTRIBUTE_ORDER, CarEditError, KEPT_WHEN_EMPTY, joined, ounces, value_of};
use crate::cars::{CAR_FILE, Car};
use crate::edit::{EditError, Edits, NewElement};
use crate::record_file::{children, is_true};
use crate::rolling_stock::{RollingStock, joined_key};

/// The values that you can change on a car.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CarDetails {
    /// The values that cars and locomotives have in common.
    pub common: RollingStock,
    /// The weight of the model car in ounces, such as `2.5`.
    pub weight: String,
    /// The weight of the real car in tons. [`read_cars`](crate::read_cars) does
    /// not read it. If this value is `None` before and after a change, the file
    /// keeps the weight it has.
    pub weight_tons: Option<u32>,
}

impl From<&Car> for CarDetails {
    fn from(car: &Car) -> Self {
        CarDetails {
            common: car.common.clone(),
            weight: car.weight.clone(),
            weight_tons: None,
        }
    }
}

/// A change to one car.
#[derive(Debug, Clone, Copy)]
pub struct CarChange<'a> {
    /// The values that the car had when the person started to edit it. The road
    /// name and road number in them say which car to change.
    pub before: &'a CarDetails,
    /// The new values for the car. Only the values that differ from `before`
    /// are written. To clear a value, give empty text or `None`.
    pub after: &'a CarDetails,
}

/// Gives cars new values in the text of `operations/OperationsCarRoster.xml`
/// and returns the new text. If a new road, type, color, length, or owner is
/// missing from [JMRI](https://www.jmri.org/)'s lists, the function adds it.
///
/// # Errors
///
/// If the file has no car for one of the changes, returns
/// [`CarEditError::NoSuchCar`]. If another car already has the new road name
/// and number, returns [`CarEditError::IdInUse`]. If two changes are for the
/// same car, the function returns [`CarEditError::Edit`]. The other errors are
/// the same as those of [`add_cars`](super::add_cars). If a changed car has
/// entries inside it, returns [`CarEditError::HasChildren`].
///
/// If you change a car's weight or length but not its `weight_tons`, the file's
/// `weightTons` stays as it was. If a JMRI train uses a car that you rename,
/// JMRI's clone of the car keeps the old road name and number. Before you call
/// this function, make sure that no locomotive has a new road name and number.
/// Make sure that JMRI accepts each new road number, and that JMRI's trains can
/// handle each changed car. If you keep your own record of a car by its key,
/// give the record the new key.
///
/// The function does not compare `before` with the file. If someone else may
/// have changed the car, compare the two before you call this function.
pub fn change_cars(contents: &[u8], changes: &[CarChange<'_>]) -> Result<String, CarEditError> {
    let document = CAR_FILE.parse(contents)?;
    let list = CAR_FILE.find_list(&document)?;
    let cars = cars_by_key(list);
    let mut rewrites = HashMap::new();
    let mut names = Vec::new();

    for change in changes {
        let key = change.before.common.key();
        let car = *cars.get(&key).ok_or(CarEditError::NoSuchCar(key))?;

        let Entry::Vacant(entry) = rewrites.entry(car.id()) else {
            return Err(EditError::Overlap.into());
        };

        let rewrite = entry.insert(Rewrite::of(car)?);

        for (name, value) in changed(change) {
            if name == "weight" && ounces(&value).is_none() {
                return Err(CarEditError::BadWeight(value));
            }

            rewrite.give(name, &value);
            names.extend(listed_name(name, value));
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
        Ok(Rewrite { car, attributes })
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

    /// Sets an attribute to its new value. If the value is empty and JMRI does
    /// not always write the attribute, removes it.
    fn give(&mut self, name: &'static str, value: &str) {
        if value.is_empty() && !KEPT_WHEN_EMPTY.contains(&name) {
            self.attributes.retain(|(other, _)| *other != name);
            return;
        }

        self.set(name, value);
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

/// The attributes that get a new value.
fn changed(change: &CarChange<'_>) -> impl Iterator<Item = (&'static str, String)> {
    let moved = change.before.common.place != change.after.common.place;
    let before = attributes_of(change.before);

    attributes_of(change.after)
        .into_iter()
        .zip(before)
        .filter(move |((name, new), (_, old))| {
            // A track belongs to one location. If a car moves, we write both
            // the location and the track.
            new != old || moved && ["locationId", "secLocationId"].contains(name)
        })
        .map(|(new, _)| new)
}

fn attributes_of(details: &CarDetails) -> Vec<(&'static str, String)> {
    let tons = details.weight_tons.map(|tons| tons.to_string());
    let mut attributes = details.common.attributes().to_vec();
    attributes.push(("weight", details.weight.clone()));
    attributes.push(("weightTons", tons.unwrap_or_default()));
    attributes
}

/// The name to add to one of JMRI's lists for a new value. If the new owner is
/// empty, the name is empty, as it is for a new car.
fn listed_name(attribute: &str, name: String) -> Option<(NameList, String)> {
    let list = match attribute {
        "roadName" => NameList::Roads,
        "type" => NameList::Types,
        "color" => NameList::Colors,
        "length" => NameList::Lengths,
        "owner" => NameList::Owners,
        _ => return None,
    };

    let needed = !name.is_empty() || list == NameList::Owners;
    needed.then_some((list, name))
}
