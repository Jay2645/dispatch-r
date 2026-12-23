//! Some layouts put label codes after the road number, and others put them in
//! the comment. This module suggests where a layout keeps its label codes and
//! how it numbers copies of the same car. A person then confirms or changes
//! each suggestion. Sections 1 and 4 of `docs/architecture/0005-inventory.md`
//! have the rules.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::num::NonZeroU8;

use crate::{
    CopyForm, ItemEntry, ItemReading, LabelCodes, LayoutSettings, PlaceLookup, RoadNumber,
};

// A layout or location with fewer cars and locomotives than this gets no
// suggestion for its label codes.
const ENOUGH_ITEMS: usize = 10;

// Label codes are suggested when more than half of the items have one.
const HALF_PERCENT: usize = 50;

// A year in a comment or the `12` in `3150-12` can look like a label code. If
// no more than this percentage of the items have such a number, `Unused` is
// suggested.
const MAX_CHANCE_PERCENT: usize = 10;

// Only the cars in a set share a label code. If more than this percentage of
// the numbers repeat, they are probably not label codes.
const MAX_REPEAT_PERCENT: usize = 10;

/// Settings that nobody has confirmed yet. Copy one into `LayoutSettings` only
/// after a person confirms it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SuggestedCodes {
    /// Where most cars and locomotives have their label codes. The value is
    /// `None` if there is no clear answer. A layout with fewer than ten cars
    /// and locomotives also gets `None`.
    pub label_codes: Option<LabelCodes>,
    /// Label code settings for the locations that need their own. Look up each
    /// setting by the key of its location. A location with no clear answer is
    /// left out.
    pub places: BTreeMap<String, LabelCodes>,
    /// How copies are numbered. The value is `None` if there are no copies or
    /// both forms are used.
    pub copy_form: Option<CopyForm>,
}

/// Suggests settings from the cars and locomotives on a layout.
pub fn suggest_codes(items: &[ItemEntry<'_>], places: &PlaceLookup<'_>) -> SuggestedCodes {
    let label_codes = suggest_label_codes(items);
    let by_location = suggest_for_locations(items, places);

    let mut different = BTreeMap::new();

    for (&key, &suggested) in &by_location {
        // Looks outward for the nearest location with a clear answer.
        let mut around = places.path(key).into_iter().skip(1);
        let outer = around.find_map(|place| by_location.get(place.key.as_str()));

        if Some(suggested) != outer.copied().or(label_codes) {
            different.insert(key.to_owned(), suggested);
        }
    }

    SuggestedCodes {
        label_codes,
        places: different,
        copy_form: suggest_copy_form(items),
    }
}

// Judges each location by everything inside it. A track uses the setting of its
// location and gets no suggestion.
fn suggest_for_locations<'a>(
    items: &[ItemEntry<'_>],
    places: &PlaceLookup<'a>,
) -> BTreeMap<&'a str, LabelCodes> {
    let mut items_by_location: BTreeMap<&str, Vec<ItemEntry<'_>>> = BTreeMap::new();

    for item in items {
        let path = item.place.map(|key| places.path(key)).unwrap_or_default();

        for location in path.into_iter().filter(|place| !places.is_track(place)) {
            let items = items_by_location.entry(&location.key).or_default();
            items.push(*item);
        }
    }

    items_by_location
        .into_iter()
        .filter_map(|(key, items)| Some((key, suggest_label_codes(&items)?)))
        .collect()
}

fn suggest_label_codes(items: &[ItemEntry<'_>]) -> Option<LabelCodes> {
    if items.len() < ENOUGH_ITEMS {
        return None;
    }

    let mut any_in_use = false;
    let mut likely = Vec::new();

    // One digit, like the `1` in `3150-1`, is more likely a copy number than a
    // label code. Nobody is likely to write more than 8 digits on a label.
    for digits in (2..=8).filter_map(NonZeroU8::new) {
        for label_codes in [
            LabelCodes::AfterRoadNumber(digits),
            LabelCodes::InComment(digits),
        ] {
            let readings = read_items_with_codes(items, label_codes);
            any_in_use |= share_is_over(readings.len(), items.len(), MAX_CHANCE_PERCENT);

            if share_is_over(count_items_with_codes(&readings), items.len(), HALF_PERCENT) {
                likely.push(label_codes);
            }
        }
    }

    match likely.as_slice() {
        [label_codes] => Some(*label_codes),
        [] if !any_in_use => Some(LabelCodes::Unused),
        _ => None,
    }
}

fn read_items_with_codes(items: &[ItemEntry<'_>], label_codes: LabelCodes) -> Vec<ItemReading> {
    let settings = settings_to_try(label_codes, CopyForm::Plain);
    let readings = settings
        .read_items(items, &PlaceLookup::default())
        .into_iter();
    readings
        .filter(|reading| reading.label_code.is_some())
        .collect()
}

// Returns 0 if too many of the numbers repeat.
fn count_items_with_codes(readings: &[ItemReading]) -> usize {
    let likely: Vec<_> = readings
        .iter()
        .filter(|reading| could_be_code(reading))
        .collect();
    let different: HashSet<_> = likely
        .iter()
        .map(|reading| (&reading.label_code, &reading.road_number.item_number))
        .collect();
    let repeats = likely.len() - different.len();

    if share_is_over(repeats, likely.len(), MAX_REPEAT_PERCENT) {
        return 0;
    }

    likely.len()
}

fn share_is_over(part: usize, whole: usize, percent: usize) -> bool {
    part * 100 > whole * percent
}

fn could_be_code(reading: &ItemReading) -> bool {
    if let LabelCodes::InComment(_) = reading.label_codes {
        let is_year = |code: &str| code.len() == 4 && ("1800".."2100").contains(&code);
        return !reading.label_code.as_deref().is_some_and(is_year);
    }

    could_be_base_number(&reading.road_number.base)
}

// In `ATSF-2650`, the number after the hyphen is the road number.
pub(crate) fn could_be_base_number(base: &str) -> bool {
    base.is_empty() || base.contains(|letter: char| letter.is_ascii_digit())
}

fn suggest_copy_form(items: &[ItemEntry<'_>]) -> Option<CopyForm> {
    match (
        has_copies(items, CopyForm::Plain),
        has_copies(items, CopyForm::Parentheses),
    ) {
        (true, false) => Some(CopyForm::Plain),
        (false, true) => Some(CopyForm::Parentheses),
        _ => None,
    }
}

// European road numbers can end in a hyphen and a check digit, which looks like
// a copy number. The digit counts as a copy number only if two items have the
// same base number.
fn has_copies(items: &[ItemEntry<'_>], copy_form: CopyForm) -> bool {
    let settings = settings_to_try(LabelCodes::Unused, copy_form);
    let numbers: Vec<_> = items
        .iter()
        .map(|item| {
            settings
                .read_item(item, &PlaceLookup::default())
                .road_number
        })
        .collect();
    let mut base_counts: HashMap<&str, usize> = HashMap::new();

    for number in &numbers {
        *base_counts.entry(&number.base).or_default() += 1;
    }

    numbers
        .iter()
        .any(|number| is_likely_copy(number) && base_counts.get(number.base.as_str()) > Some(&1))
}

// A copy number has only one digit here, because a longer number can be a label
// code. Returns false for `12345-0042-1`, because the `1` is the number of a
// car in a set.
fn is_likely_copy(number: &RoadNumber) -> bool {
    let has_one_digit = number
        .copy_number
        .as_ref()
        .is_some_and(|copy| copy.len() == 1);
    has_one_digit && !number.base.contains('-') && could_be_base_number(&number.base)
}

fn settings_to_try(label_codes: LabelCodes, copy_form: CopyForm) -> LayoutSettings {
    LayoutSettings {
        label_codes,
        copy_form,
        places: BTreeMap::new(),
    }
}
