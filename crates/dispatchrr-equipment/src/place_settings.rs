//! A place can be for running trains, storage, or repairs. Some layouts put a
//! label code after the road number, and others put it in the comment. This
//! module uses a layout's settings to find the role and label code of each car
//! and locomotive. The rules are in `docs/architecture/0005-inventory.md`,
//! sections 1, 3, and 4.

use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU8;
use std::{fmt, iter};

use serde::{Deserialize, Serialize};

use crate::suggested_codes::could_be_base_number;
use crate::{
    CopyForm, NamedPlace, Place, PlaceLookup, RoadNumber, RoadNumberSettings, code_in_comment,
};

/// The confirmed settings for a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutSettings {
    /// Where most cars and locomotives on this layout have their label codes. A
    /// place can have a different setting.
    pub label_codes: LabelCodes,
    /// How copies of the same car are numbered, such as `3150-1`.
    pub copy_form: CopyForm,
    /// The settings of each place. The map lists them under the key of the
    /// place.
    pub places: BTreeMap<String, PlaceSettings>,
}

/// The settings of a place. A place can contain other places. For example, a
/// town contains its tracks. If a setting is `None`, the setting of the outer
/// place applies.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlaceSettings {
    /// The role of the place. If this is `None` here and in all the outer
    /// places, nobody has confirmed the role yet.
    pub role: Option<Role>,
    /// Where cars and locomotives here have their label codes. If this is
    /// `None` here and in all the outer places, the layout's setting applies.
    pub label_codes: Option<LabelCodes>,
}

/// A mistake found by comparing a layout's settings with its places.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsMistake {
    /// The settings name a place that the layout does not have.
    MissingPlace {
        /// The key of the place in the settings.
        key: String,
    },
    /// A place with the role `Fault` contains other places.
    FaultHasPlaces(NamedPlace),
    /// A place with the role `Stage` contains other places.
    StageHasPlaces(NamedPlace),
}

impl fmt::Display for SettingsMistake {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (place, role) = match self {
            Self::MissingPlace { key } => {
                return write!(f, "the layout has no place with the ID {key}");
            }
            Self::FaultHasPlaces(place) => (place, "fault"),
            Self::StageHasPlaces(place) => (place, "stage"),
        };

        write!(
            f,
            "{} ({}) cannot have the role {role:?} because it contains other places",
            place.key, place.name
        )
    }
}

/// What a location or track is used for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Trains run here.
    Layout,
    /// Cars and locomotives are stored here.
    Storage,
    /// A repair shop. Its tracks can have the role `Fault` or `Stage`.
    Shop,
    /// Everything on this track has the same fault, such as a broken coupler.
    Fault,
    /// Everything on this track is at the same stage of work, such as painting.
    Stage,
}

/// Where a label code is written. `InComment(4)` is for comments that start
/// with a four-digit code.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LabelCodes {
    /// No label codes are used.
    Unused,
    /// The code is after the road number, as in `12345-0042`.
    AfterRoadNumber(NonZeroU8),
    /// The code is at the start of the comment.
    InComment(NonZeroU8),
}

/// The place, road number, and comment of a car or locomotive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemEntry<'a> {
    /// The key of the track, shelf, or other place where the item is. Pass
    /// `None` if the item has no place. A key that matches no place is treated
    /// as `None`.
    pub place: Option<&'a str>,
    /// The full road number, such as `12345-0042`.
    pub road_number: &'a str,
    /// The text of the comment field.
    pub comment: &'a str,
}

/// The role, label code, and road number of a car or locomotive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemReading {
    /// A car on a track gets the role of the track. If the track has no role,
    /// the car gets the role of the yard around it.
    pub role: Option<Role>,
    /// Where label codes are written at the item's place.
    pub label_codes: LabelCodes,
    /// The label code from the road number or the comment. A car keeps its code
    /// when it moves to a place with a different setting.
    pub label_code: Option<String>,
    /// The parts of the road number.
    pub road_number: RoadNumber,
}

impl LayoutSettings {
    /// Compares the settings with the places of the layout and lists every
    /// mistake. Missing places come first.
    pub fn check_places(&self, places: &PlaceLookup<'_>) -> Vec<SettingsMistake> {
        let missing = self
            .places
            .keys()
            .filter(|key| places.get(key).is_none())
            .map(|key| SettingsMistake::MissingPlace { key: key.clone() });

        // A place marked `Fault` or `Stage` cannot contain other places.
        let with_places_inside = self.places.iter().filter_map(|(key, settings)| {
            let place = NamedPlace::from(places.get(key)?);

            if places.contents(key).is_empty() {
                return None;
            }

            match settings.role? {
                Role::Fault => Some(SettingsMistake::FaultHasPlaces(place)),
                Role::Stage => Some(SettingsMistake::StageHasPlaces(place)),
                Role::Layout | Role::Storage | Role::Shop => None,
            }
        });

        missing.chain(with_places_inside).collect()
    }

    /// Finds the role and label code of a car or locomotive. It also splits the
    /// road number into its parts. For a long list, `read_items` is faster.
    pub fn read_item(&self, item: &ItemEntry<'_>, places: &PlaceLookup<'_>) -> ItemReading {
        self.read_with(item, places, &self.settings_in_use())
    }

    /// Does the same as `read_item` for a whole list of cars and locomotives.
    pub fn read_items(
        &self,
        items: &[ItemEntry<'_>],
        places: &PlaceLookup<'_>,
    ) -> Vec<ItemReading> {
        let settings = self.settings_in_use();
        items
            .iter()
            .map(|item| self.read_with(item, places, &settings))
            .collect()
    }

    // Tries the setting for the item's current place first, then the layout's
    // default, and then the settings of other places. A car that moved can
    // still have a code from its old place.
    fn read_with(
        &self,
        item: &ItemEntry<'_>,
        places: &PlaceLookup<'_>,
        settings: &[LabelCodes],
    ) -> ItemReading {
        let path = item.place.map(|key| places.path(key)).unwrap_or_default();
        let role = self.innermost_role(&path);
        let label_codes = path
            .iter()
            .find_map(|place| self.places.get(&place.key)?.label_codes)
            .unwrap_or(self.label_codes);

        let (road_number, label_code) = match self.read_code(item, label_codes) {
            (road_number, None) => settings
                .iter()
                .find_map(|&form| self.read_moved_code(item, form))
                .unwrap_or((road_number, None)),
            reading => reading,
        };

        ItemReading {
            role,
            label_codes,
            label_code,
            road_number,
        }
    }

    // Looks for a role at the item's place first, and then at each place around
    // it. Returns the first role found. `path` lists the places in that order.
    pub(crate) fn innermost_role(&self, path: &[&Place]) -> Option<Role> {
        path.iter()
            .find_map(|place| self.places.get(&place.key)?.role)
    }

    // Looks for a code that the item got at another place. Skips road numbers,
    // such as the `2650` in `ATSF-2650`.
    pub(crate) fn read_moved_code(
        &self,
        item: &ItemEntry<'_>,
        label_codes: LabelCodes,
    ) -> Option<(RoadNumber, Option<String>)> {
        let (road_number, code) = self.read_code(item, label_codes);
        let is_road_number = road_number.code.is_some() && !could_be_base_number(&road_number.base);
        (code.is_some() && !is_road_number).then_some((road_number, code))
    }

    // Splits the road number into its parts. The label code comes from the road
    // number or the comment, depending on `label_codes`.
    fn read_code(
        &self,
        item: &ItemEntry<'_>,
        label_codes: LabelCodes,
    ) -> (RoadNumber, Option<String>) {
        let code_digits = match label_codes {
            LabelCodes::AfterRoadNumber(digits) => Some(digits),
            LabelCodes::Unused | LabelCodes::InComment(_) => None,
        };

        let copy_form = self.copy_form;
        let settings = RoadNumberSettings {
            code_digits,
            copy_form,
        };
        let road_number = RoadNumber::read(item.road_number, settings);

        let code = match label_codes {
            LabelCodes::Unused => None,
            LabelCodes::AfterRoadNumber(_) => road_number.code.clone(),
            LabelCodes::InComment(digits) => {
                code_in_comment(item.comment, digits).map(str::to_owned)
            }
        };

        (road_number, code)
    }

    // Lists the layout's default setting, and then the settings of its places.
    pub(crate) fn settings_in_use(&self) -> Vec<LabelCodes> {
        let places = self.places.values();
        let others: BTreeSet<_> = places.filter_map(|place| place.label_codes).collect();
        iter::once(self.label_codes).chain(others).collect()
    }
}
