//! Adds locomotives to [JMRI](https://www.jmri.org/)'s
//! `operations/OperationsEngineRoster.xml`. This module does not change
//! `roster.xml`. See "A new locomotive" in
//! `docs/reference/jmri-inventory-files.md` for what JMRI writes.
//!
//! JMRI keeps one type, length, weight, horsepower, and B-unit setting for each
//! model. If a new locomotive would change one of these for the locomotives
//! already in the file, the locomotive is refused.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::error::Error;
use std::fmt;

use roxmltree::Node;

use crate::cars::CAR_FILE;
use crate::cars_edit::name_lists::{NameList, add_names};
use crate::cars_edit::{CarPlace, flag, joined, value_of};
use crate::edit::{EditError, Edits, NewElement};
use crate::locomotives::LOCOMOTIVE_FILE;
use crate::record_file::{RecordFileError, children};
use crate::rolling_stock::joined_key;

/// A locomotive to add. If you have nothing to record in a field, set it to
/// empty text or `None`. If a type, length, horsepower, weight, or B-unit
/// setting is left out, the model's value is used.
#[derive(Debug, Clone, Copy)]
pub struct NewLocomotive<'a> {
    /// The road name, such as `ATSF`.
    pub road_name: &'a str,
    /// The road number. If the number has a suffix such as `-7`, include the
    /// suffix.
    pub road_number: &'a str,
    /// The model, such as `GP7`.
    pub model: &'a str,
    /// The type, such as Diesel.
    pub type_name: &'a str,
    /// The scale length, in the layout's length unit.
    pub length: Option<u32>,
    /// The horsepower of the real locomotive.
    pub horsepower: Option<u32>,
    /// The weight of the real locomotive in tons.
    pub weight_tons: Option<u32>,
    /// Whether the locomotive is a B unit, which has no cab.
    pub b_unit: Option<bool>,
    /// The name of a color, such as `Silver`.
    pub color: &'a str,
    /// When the locomotive was built, such as `1957`.
    pub built: &'a str,
    /// The name of the person who owns the model locomotive.
    pub owner: &'a str,
    /// Any note about the locomotive.
    pub comment: &'a str,
    /// The locomotive's location. If it is at no location, this is `None`.
    pub place: Option<CarPlace<'a>>,
    /// Whether the locomotive is out of service.
    pub out_of_service: bool,
}

/// The new text of the two files that hold JMRI's locomotives and lists.
#[derive(Debug)]
pub struct LocomotiveFiles {
    /// The text of `operations/OperationsEngineRoster.xml`.
    pub engine_file: String,
    /// The text of `operations/OperationsCarRoster.xml`, with JMRI's lists.
    pub car_file: String,
}

/// Why the locomotives could not be added.
#[derive(Debug)]
pub enum LocomotiveEditError {
    /// A file could not be read, or one of its lists is missing.
    File(RecordFileError),
    /// Another locomotive already has this ID.
    IdInUse(String),
    /// This locomotive needs a model to hold its horsepower or other settings.
    NeedsModel(String),
    /// New locomotives of this model disagree about a setting that it shares.
    ModelDisagrees(String),
    /// The new values would change the locomotives of this model in the file.
    ChangesModel(String),
    /// The locomotives could not be written into the text of the files.
    Edit(EditError),
}

impl fmt::Display for LocomotiveEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LocomotiveEditError::File(error) => error.fmt(f),
            LocomotiveEditError::IdInUse(id) => {
                write!(f, "another locomotive already has the ID {id:?}")
            }
            LocomotiveEditError::NeedsModel(id) => write!(
                f,
                "give the locomotive {id:?} a model, or clear its horsepower, weight, and B-unit setting"
            ),
            LocomotiveEditError::ModelDisagrees(model) => write!(
                f,
                "the new locomotives of the model {model:?} need the same model settings"
            ),
            LocomotiveEditError::ChangesModel(model) => write!(
                f,
                "if the model {model:?} gets the new values, its locomotives in the file change too"
            ),
            LocomotiveEditError::Edit(error) => error.fmt(f),
        }
    }
}

impl Error for LocomotiveEditError {}

impl From<RecordFileError> for LocomotiveEditError {
    fn from(error: RecordFileError) -> Self {
        LocomotiveEditError::File(error)
    }
}

impl From<EditError> for LocomotiveEditError {
    fn from(error: EditError) -> Self {
        LocomotiveEditError::Edit(error)
    }
}

/// The names and values of the attributes that belong to a model.
type ModelValues = BTreeMap<&'static str, String>;

const MODEL_ATTRIBUTES: [&str; 5] = ["type", "length", "weightTons", "hp", "bUnit"];

/// JMRI writes these attributes for a locomotive with no model. It does not
/// write a weight.
const NO_MODEL: [(&str, &str); 4] = [
    ("type", ""),
    ("length", "0"),
    ("hp", ""),
    ("bUnit", "false"),
];

/// Adds locomotives to the text of `operations/OperationsEngineRoster.xml`.
/// Returns new text for that file and for the car file.
///
/// # Errors
///
/// If a file cannot be read, returns [`LocomotiveEditError::File`]. JMRI makes
/// an ID from the road name and number. If another locomotive has that ID,
/// returns [`LocomotiveEditError::IdInUse`]. If a locomotive with no model has
/// a horsepower, weight, or B-unit setting, returns
/// [`LocomotiveEditError::NeedsModel`]. If new locomotives of one model differ
/// in a value that the whole model shares, returns
/// [`LocomotiveEditError::ModelDisagrees`]. If a new locomotive would change a
/// shared value of the locomotives in the file, returns
/// [`LocomotiveEditError::ChangesModel`]. If a value has a character that XML
/// forbids, returns [`LocomotiveEditError::Edit`].
///
/// Before you call this function, check that no car has the same road name and
/// number. Also check that JMRI accepts each road number.
pub fn add_locomotives(
    engine_file: &[u8],
    car_file: &[u8],
    locomotives: &[NewLocomotive<'_>],
) -> Result<LocomotiveFiles, LocomotiveEditError> {
    let engine_document = LOCOMOTIVE_FILE.parse(engine_file)?;
    let list = LOCOMOTIVE_FILE.find_list(&engine_document)?;
    let car_document = CAR_FILE.parse(car_file)?;
    CAR_FILE.find_list(&car_document)?;

    let given = given_by_model(locomotives)?;
    let mut engine_edits = Edits::new(&engine_document);

    let mut ids: HashSet<String> = children(list, "engine").map(joined).collect();
    let mut engine_names = Vec::new();
    let mut car_names = Vec::new();

    // JMRI sorts the locomotives by ID. If several new locomotives belong at
    // the same spot in the file, they are written in the order of their IDs.
    let mut locomotives: Vec<_> = locomotives
        .iter()
        .map(|new| (joined_key(new.road_name, new.road_number), new))
        .collect();
    locomotives.sort_by(|(id, _), (other, _)| id.cmp(other));

    for (id, new) in locomotives {
        if !ids.insert(id.clone()) {
            return Err(LocomotiveEditError::IdInUse(id));
        }

        let values = values_of(new, list, &given)?;
        let attributes = attributes(&id, new, &values);
        let element = NewElement {
            name: "engine",
            attributes: &attributes,
        };
        // To place a new locomotive, this code compares road names and numbers,
        // because a stored `id` may be out of date.
        let after = children(list, "engine").find(|engine| joined(*engine) > id);

        match after {
            Some(sibling) => engine_edits.insert_before(sibling, &element)?,
            None => engine_edits.append_child(list, &element)?,
        }

        engine_names.extend(listed(NameList::Models, new.model));
        engine_names.extend(listed(NameList::Types, value(&values, "type")));
        engine_names.extend(listed(NameList::Lengths, value(&values, "length")));
        car_names.extend(listed(NameList::Roads, new.road_name));
        car_names.extend(listed(NameList::Colors, new.color));
        // If a new locomotive has no owner, the list of owners gets an empty
        // name.
        car_names.push((NameList::Owners, new.owner.to_owned()));
    }

    let mut car_edits = Edits::new(&car_document);
    add_names::<LocomotiveEditError>(
        &mut engine_edits,
        engine_document.root_element(),
        LOCOMOTIVE_FILE.name,
        engine_names,
    )?;
    add_names::<LocomotiveEditError>(
        &mut car_edits,
        car_document.root_element(),
        CAR_FILE.name,
        car_names,
    )?;
    Ok(LocomotiveFiles {
        engine_file: engine_edits.apply()?,
        car_file: car_edits.apply()?,
    })
}

/// The model values of one new locomotive, such as its weight.
fn own_values(new: &NewLocomotive<'_>) -> ModelValues {
    let values = [
        Some(new.type_name.to_owned()).filter(|name| !name.is_empty()),
        new.length.map(|length| length.to_string()),
        new.weight_tons.map(|tons| tons.to_string()),
        new.horsepower.map(|horsepower| horsepower.to_string()),
        new.b_unit.map(|b_unit| b_unit.to_string()),
    ];

    MODEL_ATTRIBUTES
        .into_iter()
        .zip(values)
        .filter_map(|(name, value)| Some((name, value?)))
        .collect()
}

/// The model values of all the new locomotives, grouped by model.
fn given_by_model<'a>(
    locomotives: &[NewLocomotive<'a>],
) -> Result<HashMap<&'a str, ModelValues>, LocomotiveEditError> {
    let mut models: HashMap<&str, ModelValues> = HashMap::new();

    for new in locomotives {
        if new.model.is_empty() {
            check_no_model(new)?;
            continue;
        }

        let values = models.entry(new.model).or_default();

        for (name, value) in own_values(new) {
            if values
                .insert(name, value.clone())
                .is_some_and(|old| old != value)
            {
                return Err(LocomotiveEditError::ModelDisagrees(new.model.to_owned()));
            }
        }
    }

    Ok(models)
}

/// If a locomotive has no model, JMRI ignores these settings.
fn check_no_model(new: &NewLocomotive<'_>) -> Result<(), LocomotiveEditError> {
    let dropped = new.horsepower.is_some() || new.weight_tons.is_some() || new.b_unit == Some(true);

    if dropped {
        let id = joined_key(new.road_name, new.road_number);
        return Err(LocomotiveEditError::NeedsModel(id));
    }

    Ok(())
}

/// The model's values to write on a new locomotive. If the model has no value,
/// it is left out, so that JMRI can use its own. If the model is in the file, a
/// different value is an error, because JMRI would change the whole model.
fn values_of(
    new: &NewLocomotive<'_>,
    list: Node<'_, '_>,
    given: &HashMap<&str, ModelValues>,
) -> Result<ModelValues, LocomotiveEditError> {
    if new.model.is_empty() {
        let mut values: ModelValues = NO_MODEL.map(|(name, value)| (name, value.into())).into();
        values.extend(own_values(new));
        return Ok(values);
    }

    let given = given.get(new.model).cloned().unwrap_or_default();
    let same_model = |engine: &Node<'_, '_>| value_of(*engine, "model") == new.model;
    let mut engines = children(list, "engine").filter(same_model).peekable();

    if engines.peek().is_none() {
        return Ok(given);
    }

    let mut values = ModelValues::new();

    // A later entry replaces an earlier one, as in JMRI.
    for engine in engines {
        for name in MODEL_ATTRIBUTES {
            values.extend(engine.attribute(name).map(|value| (name, value.to_owned())));
        }
    }

    if given
        .iter()
        .any(|(name, value)| values.get(name) != Some(value))
    {
        return Err(LocomotiveEditError::ChangesModel(new.model.to_owned()));
    }

    Ok(values)
}

fn value<'a>(values: &'a ModelValues, name: &str) -> &'a str {
    values.get(name).map_or("", String::as_str)
}

/// The name to add to one of JMRI's lists. If the name is empty, there is
/// nothing to add.
fn listed(list: NameList, name: &str) -> Option<(NameList, String)> {
    (!name.is_empty()).then(|| (list, name.to_owned()))
}

/// The attributes of a new locomotive, in the order JMRI writes them.
fn attributes<'a>(
    id: &'a str,
    new: &NewLocomotive<'a>,
    values: &'a ModelValues,
) -> Vec<(&'static str, &'a str)> {
    let of_model = |name| values.get(name).map(String::as_str);
    let filled = |text: &'a str| Some(text).filter(|text| !text.is_empty());
    let location = new.place.and_then(|place| filled(place.location_id));
    let track = new.place.and_then(|place| place.track_id).and_then(filled);

    let attributes = [
        ("id", Some(id)),
        ("roadName", Some(new.road_name)),
        ("roadNumber", Some(new.road_number)),
        ("type", of_model("type")),
        ("length", of_model("length")),
        ("color", filled(new.color)),
        ("weightTons", of_model("weightTons").and_then(filled)),
        ("built", filled(new.built)),
        ("locationId", location),
        ("secLocationId", track),
        ("moves", Some("0")),
        ("date", Some("")),
        ("selected", Some("false")),
        ("owner", filled(new.owner)),
        ("outOfService", filled(flag(new.out_of_service))),
        ("comment", filled(new.comment)),
        ("model", Some(new.model)),
        ("hp", of_model("hp")),
        ("bUnit", of_model("bUnit")),
    ];
    attributes
        .into_iter()
        .filter_map(|(name, value)| Some((name, value?)))
        .collect()
}
