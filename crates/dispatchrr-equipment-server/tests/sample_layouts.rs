//! These tests use three of our sample layouts. We read the files of each
//! layout and worked out the right answers by hand.

use std::error::Error;
use std::{fs, io};

use dispatchrr_equipment::{LabelCodes, SuggestedCodes};
use dispatchrr_equipment_server::LayoutRecords;
use model_railroad_records::{read_cars, read_locations, read_locomotives};

const NO_LOCOMOTIVES: &[u8] = b"<operations-config><engines/></operations-config>";

fn sample_file(layout: &str, list: &str) -> io::Result<Vec<u8>> {
    let layouts = "../model-railroad-records/tests/layouts";
    fs::read(format!(
        "{layouts}/{layout}.jmri/operations/Operations{list}Roster.xml"
    ))
}

fn suggest(layout: &str, locomotives: &[u8]) -> Result<SuggestedCodes, Box<dyn Error>> {
    let records = LayoutRecords {
        locations: &read_locations(&sample_file(layout, "Location")?)?,
        cars: &read_cars(&sample_file(layout, "Car")?)?.entries,
        locomotives: &read_locomotives(locomotives)?.entries,
    };
    Ok(records.suggest_codes())
}

// These layouts have no label codes and no copy numbers.
fn no_codes_or_copies() -> SuggestedCodes {
    SuggestedCodes {
        label_codes: Some(LabelCodes::Unused),
        locations: [].into(),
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
fn a_train_changes_nothing_on_the_small_layout() {
    let locomotives = sample_file("sample_train", "Engine").unwrap();
    let suggested = suggest("sample_train", &locomotives).unwrap();
    assert_eq!(suggested, no_codes_or_copies());
}

#[test]
fn a_layout_with_only_cars_gets_a_suggestion() {
    let suggested = suggest("techline", NO_LOCOMOTIVES).unwrap();
    assert_eq!(suggested, no_codes_or_copies());
}
