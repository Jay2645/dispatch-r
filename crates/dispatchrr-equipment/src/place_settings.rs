//! A location or track in [JMRI](https://www.jmri.org/) can be for running
//! trains, storage, or repairs. Some layouts put a label code after the road
//! number, and others put it in the comment field. This module uses a layout's
//! settings to find the role and label code of each car and locomotive. The
//! rules are in `docs/architecture/0005-inventory.md`, sections 1, 3, and 4.

use std::collections::BTreeMap;
use std::num::NonZeroU8;

use crate::{CopyForm, RoadNumber, RoadNumberSettings, code_in_comment};

/// The confirmed settings for a layout.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayoutSettings {
    /// Where most cars and locomotives on this layout have their label codes. A
    /// location or track can have a different setting.
    pub label_codes: LabelCodes,
    /// How copies of the same car are numbered, such as `3150-1`.
    pub copy_form: CopyForm,
    /// The settings of each location. The key is JMRI's location ID.
    pub locations: BTreeMap<String, PlaceSettings>,
    /// The settings of each track. The key is JMRI's track ID.
    pub tracks: BTreeMap<String, PlaceSettings>,
}

/// The settings of a location or track. If a track's setting is `None`, the
/// location's setting applies.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlaceSettings {
    /// The role of the location or track. For a location, `None` means that
    /// nobody has confirmed the role yet.
    pub role: Option<Role>,
    /// Where cars and locomotives here have their label codes. A location set
    /// to `None` uses the layout's setting.
    pub label_codes: Option<LabelCodes>,
}

/// What a location or track is used for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelCodes {
    /// No label codes are used.
    Unused,
    /// The code is after the road number, as in `12345-0042`.
    AfterRoadNumber(NonZeroU8),
    /// The code is at the start of the comment.
    InComment(NonZeroU8),
}

/// A car or locomotive's entry in JMRI.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ItemEntry<'a> {
    /// JMRI's ID for the item's location. Pass `None` if the location was
    /// deleted.
    pub location: Option<&'a str>,
    /// JMRI's ID for the item's track. Pass `None` if the track was deleted or
    /// belongs to a different location than the item.
    pub track: Option<&'a str>,
    /// The full road number, such as `12345-0042`.
    pub road_number: &'a str,
    /// The text of the comment field.
    pub comment: &'a str,
}

/// The role, label code, and road number of a car or locomotive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemReading {
    /// The role of the item's track or location. Items on a shop track get the
    /// role `Shop` until the track is marked `Fault` or `Stage`.
    pub role: Option<Role>,
    /// Where the item's label code is written.
    pub label_codes: LabelCodes,
    /// The label code from the road number or the comment.
    pub label_code: Option<String>,
    /// The parts of the road number.
    pub road_number: RoadNumber,
}

impl LayoutSettings {
    /// Finds the role and label code of a car or locomotive. It also splits the
    /// road number into its parts.
    pub fn read_item(&self, item: &ItemEntry<'_>) -> ItemReading {
        let track = find_settings(&self.tracks, item.track);
        let location = find_settings(&self.locations, item.location);
        let label_codes = track
            .label_codes
            .or(location.label_codes)
            .unwrap_or(self.label_codes);
        let road_number = self.split_road_number(item.road_number, label_codes);

        ItemReading {
            role: track.role.or(location.role),
            label_codes,
            label_code: find_label_code(&road_number, item.comment, label_codes),
            road_number,
        }
    }

    fn split_road_number(&self, text: &str, label_codes: LabelCodes) -> RoadNumber {
        let code_digits = match label_codes {
            LabelCodes::AfterRoadNumber(digits) => Some(digits),
            LabelCodes::Unused | LabelCodes::InComment(_) => None,
        };

        let copy_form = self.copy_form;
        RoadNumber::read(
            text,
            RoadNumberSettings {
                code_digits,
                copy_form,
            },
        )
    }
}

fn find_settings(places: &BTreeMap<String, PlaceSettings>, id: Option<&str>) -> PlaceSettings {
    id.and_then(|id| places.get(id))
        .copied()
        .unwrap_or_default()
}

fn find_label_code(number: &RoadNumber, comment: &str, label_codes: LabelCodes) -> Option<String> {
    match label_codes {
        LabelCodes::Unused => None,
        LabelCodes::AfterRoadNumber(_) => number.code.clone(),
        LabelCodes::InComment(digits) => code_in_comment(comment, digits).map(str::to_owned),
    }
}
