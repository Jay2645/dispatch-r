//! These tests use three of our sample layouts. We read the files of each
//! layout and worked out the right answers by hand.

use std::error::Error;
use std::{fs, io};

use dispatchrr_equipment::{ItemEntry, LabelCodes, PlaceLookup, SuggestedCodes, suggest_codes};
use dispatchrr_jmri_storage::{car_records, locomotive_records, places};
use jmri_records::{read_cars, read_locations, read_locomotives};

const NO_LOCOMOTIVES: &[u8] = b"<operations-config><engines/></operations-config>";

fn sample_file(layout: &str, list: &str) -> io::Result<Vec<u8>> {
    fs::read(format!(
        "../jmri-records/tests/layouts/{layout}.jmri/operations/Operations{list}Roster.xml"
    ))
}

fn suggest(layout: &str, locomotives: &[u8]) -> Result<SuggestedCodes, Box<dyn Error>> {
    let locations = read_locations(&sample_file(layout, "Location")?)?;
    let cars = read_cars(&sample_file(layout, "Car")?)?.entries;
    let cars = car_records(&cars, &locations);
    let locomotives = read_locomotives(locomotives)?.entries;
    let locomotives = locomotive_records(&locomotives, &locations);

    let locomotives = locomotives.iter().map(|locomotive| &locomotive.equipment);
    let items = cars.iter().chain(locomotives).map(ItemEntry::from);
    let items: Vec<_> = items.collect();
    Ok(suggest_codes(
        &items,
        &PlaceLookup::new(&places(&locations)),
    ))
}

// These layouts have no label codes and no copy numbers.
fn no_codes_or_copies() -> SuggestedCodes {
    SuggestedCodes {
        label_codes: Some(LabelCodes::Unused),
        places: [].into(),
        copy_form: None,
    }
}

#[test]
fn the_small_layout_has_no_label_codes_or_copies() {
    let locomotives = sample_file("sample", "Engine").unwrap();
    let suggested = suggest("sample", &locomotives).unwrap();
    assert_eq!(suggested, no_codes_or_copies());
}

#[test]
fn a_train_does_not_change_the_suggestion() {
    let locomotives = sample_file("sample_train", "Engine").unwrap();
    let suggested = suggest("sample_train", &locomotives).unwrap();
    assert_eq!(suggested, no_codes_or_copies());
}

#[test]
fn a_layout_with_only_cars_gets_a_suggestion() {
    let suggested = suggest("techline", NO_LOCOMOTIVES).unwrap();
    assert_eq!(suggested, no_codes_or_copies());
}
