//! Turns the texts in the form into the [`CarValues`] to save.

use dispatchrr_equipment::{CarValues, NameAndDescription};
use dispatchrr_web_shell::form::Problem;
use dispatchrr_web_shell::words::message;

use crate::car_problems::problem;

/// Holds something for each field that a person can type in. The form has a
/// `CarDraft<Signal<String>>`, and a save starts from a `CarDraft<String>`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct CarDraft<T> {
    pub(crate) road: T,
    pub(crate) number: T,
    pub(crate) name: T,
    pub(crate) description: T,
    pub(crate) car_type: T,
    pub(crate) color: T,
    pub(crate) weight: T,
    pub(crate) built: T,
    pub(crate) owner: T,
}

/// Holds the `id` of each field on the page.
pub(crate) const IDS: CarDraft<&str> = CarDraft {
    road: "car-road",
    number: "car-number",
    name: "car-name",
    description: "car-description",
    car_type: "car-type",
    color: "car-color",
    weight: "car-weight",
    built: "car-built",
    owner: "car-owner",
};

impl<T> CarDraft<T> {
    pub(crate) fn map<U>(self, change: impl Fn(T) -> U) -> CarDraft<U> {
        CarDraft {
            road: change(self.road),
            number: change(self.number),
            name: change(self.name),
            description: change(self.description),
            car_type: change(self.car_type),
            color: change(self.color),
            weight: change(self.weight),
            built: change(self.built),
            owner: change(self.owner),
        }
    }
}

impl CarDraft<String> {
    /// Returns the values to save, or a problem for each empty field that a
    /// person has to fill in.
    pub(crate) fn values(self) -> Result<CarValues, Vec<Problem>> {
        let draft = self.map(|text| text.trim().to_owned());

        let needed = [
            (IDS.road, &draft.road, message("inventory-fill-in-road")),
            (
                IDS.number,
                &draft.number,
                message("inventory-fill-in-number"),
            ),
            (
                IDS.car_type,
                &draft.car_type,
                message("inventory-fill-in-type"),
            ),
        ];
        let missing = needed.into_iter().filter(|(_, text, _)| text.is_empty());
        let missing: Vec<_> = missing
            .map(|(field, _, advice)| problem(Some(field), advice))
            .collect();

        if !missing.is_empty() {
            return Err(missing);
        }

        let name = without_quotes(&draft.name).to_owned();
        let description = draft.description;

        Ok(CarValues {
            road_name: draft.road,
            road_number: draft.number,
            type_name: draft.car_type,
            color: draft.color,
            weight: draft.weight,
            built: draft.built,
            owner: draft.owner,
            comment: NameAndDescription { name, description }.write(""),
            ..CarValues::default()
        })
    }
}

/// Finds the `id` of the field that shows `value_name`, which is the name of a
/// field of [`CarValues`]. The name and the description are saved together in
/// `comment`.
pub(crate) fn field_showing(value_name: &str) -> Option<&'static str> {
    Some(match value_name {
        "road_name" => IDS.road,
        "road_number" => IDS.number,
        "comment" => IDS.description,
        "type_name" => IDS.car_type,
        "color" => IDS.color,
        "weight" => IDS.weight,
        "built" => IDS.built,
        "owner" => IDS.owner,
        _ => return None,
    })
}

// Dispatch-R saves the name between quotes. Some people type the quotes too.
fn without_quotes(name: &str) -> &str {
    let name = name.trim();
    let inside = name.strip_prefix(['"', '“']);
    let inside = inside.and_then(|name| name.strip_suffix(['"', '”']));
    inside
        .filter(|name| !name.contains(['"', '“', '”']))
        .unwrap_or(name)
        .trim()
}
