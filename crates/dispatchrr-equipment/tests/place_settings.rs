//! These tests read items from a layout with a yard, storage shelves, and a
//! shop. The track `3s1` is the first track of location `3`.

mod common;

use std::num::NonZeroU8;

use common::place;
use dispatchrr_equipment::{
    CopyForm, ItemEntry, ItemReading, LabelCodes, LayoutSettings, PlaceLookup, PlaceSettings, Role,
};

const FOUR: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);
const AFTER_NUMBER: LabelCodes = LabelCodes::AfterRoadNumber(FOUR);
const IN_COMMENT: LabelCodes = LabelCodes::InComment(FOUR);

const YARD: Option<&str> = Some("1");
const SHELVES: Option<&str> = Some("2");
const SHOP: Option<&str> = Some("3");
const NOT_CONFIRMED: Option<&str> = Some("4");
const NOT_MENTIONED: Option<&str> = Some("9");

fn settings(copy_form: CopyForm) -> LayoutSettings {
    let place = |(id, role, label_codes): (&str, _, _)| {
        (id.to_owned(), PlaceSettings { role, label_codes })
    };
    let places = [
        ("1", Some(Role::Layout), None),
        ("2", Some(Role::Storage), Some(IN_COMMENT)),
        ("3", Some(Role::Shop), None),
        ("4", None, Some(LabelCodes::Unused)),
        ("1s1", Some(Role::Fault), None),
        ("2s1", Some(Role::Layout), Some(LabelCodes::Unused)),
        ("2s2", None, Some(AFTER_NUMBER)),
        ("3s1", Some(Role::Fault), None),
        ("3s2", Some(Role::Stage), None),
        ("4s1", Some(Role::Storage), None),
    ];

    LayoutSettings {
        label_codes: AFTER_NUMBER,
        copy_form,
        places: places.map(place).into(),
    }
}

fn read(location: Option<&str>, track: Option<&str>, road_number: &str) -> ItemReading {
    let comment = "0077 needs a coupler";
    let item = ItemEntry {
        place: track.or(location),
        road_number,
        comment,
    };
    let places = [
        location.map(|key| place(key, None)),
        track.map(|key| place(key, location)),
    ];
    let places: Vec<_> = places.into_iter().flatten().collect();
    settings(CopyForm::Plain).read_item(&item, &PlaceLookup::new(&places))
}

#[test]
fn a_track_without_a_role_has_the_role_of_its_location() {
    assert_eq!(read(YARD, None, "").role, Some(Role::Layout));
    assert_eq!(read(YARD, Some("1s9"), "").role, Some(Role::Layout));
    assert_eq!(read(SHELVES, Some("2s2"), "").role, Some(Role::Storage));
}

#[test]
fn a_role_on_the_track_replaces_the_role_of_the_location() {
    assert_eq!(read(YARD, Some("1s1"), "").role, Some(Role::Fault));
    assert_eq!(read(SHELVES, Some("2s1"), "").role, Some(Role::Layout));
    assert_eq!(
        read(NOT_CONFIRMED, Some("4s1"), "").role,
        Some(Role::Storage)
    );
}

#[test]
fn a_shop_track_is_a_fault_or_a_stage_once_someone_marks_it() {
    assert_eq!(read(SHOP, Some("3s1"), "").role, Some(Role::Fault));
    assert_eq!(read(SHOP, Some("3s2"), "").role, Some(Role::Stage));
    assert_eq!(read(SHOP, Some("3s9"), "").role, Some(Role::Shop));
    assert_eq!(read(SHOP, None, "").role, Some(Role::Shop));
}

#[test]
fn an_item_has_no_role_until_someone_confirms_one() {
    assert_eq!(read(NOT_CONFIRMED, None, "").role, None);
    assert_eq!(read(NOT_MENTIONED, Some("9s1"), "").role, None);
    assert_eq!(read(None, None, "").role, None);
}

#[test]
fn a_track_or_location_can_have_its_label_codes_in_another_place() {
    assert_eq!(read(None, None, "").label_codes, AFTER_NUMBER);
    assert_eq!(
        read(NOT_MENTIONED, Some("9s1"), "").label_codes,
        AFTER_NUMBER
    );
    assert_eq!(read(YARD, Some("1s1"), "").label_codes, AFTER_NUMBER);
    assert_eq!(read(SHELVES, Some("2s9"), "").label_codes, IN_COMMENT);
    assert_eq!(
        read(SHELVES, Some("2s1"), "").label_codes,
        LabelCodes::Unused
    );
    assert_eq!(read(SHELVES, Some("2s2"), "").label_codes, AFTER_NUMBER);
}

#[test]
fn settings_come_from_the_innermost_place_that_has_them() {
    let places = [
        place("2", None),
        place("shelf", SHELVES),
        place("box", Some("shelf")),
        place("2s1", SHELVES),
        place("tote", Some("2s1")),
    ];
    let cases = [
        ("box", Some(Role::Storage), IN_COMMENT),
        ("tote", Some(Role::Layout), LabelCodes::Unused),
        // The settings mention `4s1`, but no place has that key.
        ("4s1", None, AFTER_NUMBER),
    ];

    for (key, role, label_codes) in cases {
        let item = ItemEntry {
            place: Some(key),
            road_number: "",
            comment: "",
        };
        let reading = settings(CopyForm::Plain).read_item(&item, &PlaceLookup::new(&places));
        let found = (reading.role, reading.label_codes);
        assert_eq!(found, (role, label_codes), "{key}");
    }
}

#[test]
fn a_code_after_the_road_number_is_split_off() {
    let reading = read(YARD, None, "12345-0042");

    assert_eq!(reading.label_code.as_deref(), Some("0042"));
    assert_eq!(reading.road_number.base, "12345");
}

#[test]
fn a_road_number_can_have_a_copy_number_while_the_code_is_in_the_comment() {
    let reading = read(SHELVES, None, "3150-1234");

    assert_eq!(reading.label_code.as_deref(), Some("0077"));
    assert_eq!(reading.road_number.copy_number.as_deref(), Some("1234"));
}

#[test]
fn an_item_keeps_a_code_from_elsewhere_where_codes_are_unused() {
    let reading = read(NOT_CONFIRMED, None, "3150-1234");

    assert_eq!(reading.label_codes, LabelCodes::Unused);
    assert_eq!(reading.label_code.as_deref(), Some("1234"));
    assert_eq!(reading.road_number.copy_number, None);
}

#[test]
fn a_copy_number_is_read_in_the_layouts_form() {
    let item = ItemEntry {
        place: None,
        road_number: "3150-(1)",
        comment: "",
    };

    let reading = settings(CopyForm::Parentheses).read_item(&item, &PlaceLookup::default());
    assert_eq!(reading.road_number.copy_number.as_deref(), Some("1"));
}
