//! The layout in these tests has four-digit label codes after the road number.
//! Some of its locations and tracks have a different setting. The rules are in
//! records 0003 and 0005 in `docs/architecture`.

mod common;

use std::num::NonZeroU8;
use std::sync::LazyLock;

use common::place;
use dispatchrr_equipment::{
    CopyForm, ItemEntry, LabelCodes, LayoutSettings, Place, PlaceLookup, PlaceSettings, Role,
};

const THREE: NonZeroU8 = NonZeroU8::MIN.saturating_add(2);
const FOUR: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);
const FIVE: NonZeroU8 = NonZeroU8::MIN.saturating_add(4);
const AFTER_NUMBER: LabelCodes = LabelCodes::AfterRoadNumber(FOUR);

const SHOP: Option<&str> = Some("2");
const NO_CODES: Option<&str> = Some("3");
const IN_COMMENT: Option<&str> = Some("4");

static PLACES: LazyLock<[Place; 6]> = LazyLock::new(|| {
    [
        place("2", None),
        place("2s1", SHOP),
        place("2s2", SHOP),
        place("3", None),
        place("3s1", NO_CODES),
        place("4", None),
    ]
});

fn places() -> PlaceLookup<'static> {
    PlaceLookup::new(&*PLACES)
}

fn settings() -> LayoutSettings {
    let place = |(id, role, label_codes): (&str, _, _)| {
        (id.to_owned(), PlaceSettings { role, label_codes })
    };
    let places = [
        ("2", Some(Role::Shop), None),
        ("3", Some(Role::Storage), Some(LabelCodes::Unused)),
        ("4", Some(Role::Storage), Some(LabelCodes::InComment(THREE))),
        ("5", None, Some(LabelCodes::InComment(FOUR))),
        ("2s1", Some(Role::Fault), None),
        ("2s2", Some(Role::Stage), Some(LabelCodes::Unused)),
        ("3s1", None, Some(AFTER_NUMBER)),
        ("3s2", None, Some(LabelCodes::AfterRoadNumber(FIVE))),
    ];

    LayoutSettings {
        label_codes: AFTER_NUMBER,
        copy_form: CopyForm::Plain,
        places: places.map(place).into(),
    }
}

fn item<'a>(place: Option<&'a str>, road_number: &'a str, comment: &'a str) -> ItemEntry<'a> {
    ItemEntry {
        place,
        road_number,
        comment,
    }
}

fn needs_code(place: Option<&str>, road_number: &str, comment: &str) -> bool {
    let item = item(place, road_number, comment);
    let reading = settings().read_item(&item, &places());
    reading.needs_label_code()
}

#[test]
fn an_item_without_a_code_needs_one_where_codes_are_used() {
    assert!(needs_code(None, "3150", ""));
    assert!(needs_code(None, "3150-1", ""));
    assert!(needs_code(IN_COMMENT, "3150", "red"));
}

#[test]
fn an_item_does_not_need_a_code_where_codes_are_not_used() {
    assert!(!needs_code(NO_CODES, "3150", ""));
    assert!(needs_code(Some("3s1"), "3150", ""));
}

#[test]
fn an_item_in_the_shop_needs_a_code_if_codes_are_used_there() {
    assert!(needs_code(SHOP, "3150", ""));
    assert!(needs_code(Some("2s1"), "3150", ""));
    assert!(!needs_code(Some("2s2"), "3150", ""));
}

#[test]
fn a_code_where_the_item_is_now_comes_before_one_from_elsewhere() {
    let cases = [
        (None, "3150-0042-1", "", Some("0042"), "3150"),
        (IN_COMMENT, "3150", "042 red", Some("042"), "3150"),
        (IN_COMMENT, "3150-0042", "red", Some("0042"), "3150"),
        (None, "3150", "042 red", Some("042"), "3150"),
        (IN_COMMENT, "3150-0042", "107 red", Some("107"), "3150-0042"),
        (None, "3150-0042", "107 red", Some("0042"), "3150"),
        (NO_CODES, "3150-0042", "107 red", Some("0042"), "3150"),
        (NO_CODES, "3150", "red", None, "3150"),
        // At a location without label codes, the `2650` in `ATSF-2650` is read
        // as a copy number.
        (NO_CODES, "ATSF-2650", "", None, "ATSF"),
    ];

    for (location, road_number, comment, code, base) in cases {
        let reading = settings().read_item(&item(location, road_number, comment), &places());
        assert_eq!(reading.label_code.as_deref(), code);
        assert_eq!(reading.road_number.base, base);
        assert!(!reading.needs_label_code());
    }
}

#[test]
fn the_layouts_setting_comes_before_those_of_other_locations_and_tracks() {
    let layout = LayoutSettings {
        label_codes: LabelCodes::InComment(FOUR),
        ..settings()
    };
    let reading = layout.read_item(&item(NO_CODES, "3150-2650", "0042 red"), &places());
    assert_eq!(reading.label_code.as_deref(), Some("0042"));
}

#[test]
fn a_list_is_read_like_each_of_its_items() {
    let items = [item(None, "1-0007", ""), item(IN_COMMENT, "2", "107 red")];
    let readings = items.map(|item| settings().read_item(&item, &places()));
    assert_eq!(settings().read_items(&items, &places()), readings);
}

#[test]
fn a_code_after_the_road_number_counts_when_the_item_shows_another_code() {
    let items = [
        item(None, "3150-0041", ""),
        item(IN_COMMENT, "3151-0050", "100 ton hopper"),
        item(NO_CODES, "ATSF-2650", ""),
    ];
    let next = settings().next_label_code(&items, &places(), AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0051"));

    let mut only_comments = LayoutSettings {
        label_codes: LabelCodes::InComment(FOUR),
        ..settings()
    };
    only_comments
        .places
        .retain(|_, place| !matches!(place.label_codes, Some(LabelCodes::AfterRoadNumber(_))));
    let next = only_comments.next_label_code(&items, &places(), AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0001"));
}

#[test]
fn a_code_in_the_form_of_one_track_counts_after_the_item_moves() {
    let moved = item(None, "3150-00042", "");
    let next = settings().next_label_code(&[moved], &places(), LabelCodes::AfterRoadNumber(FIVE));

    assert!(!settings().read_item(&moved, &places()).needs_label_code());
    assert_eq!(next.as_deref(), Some("00043"));
}

#[test]
fn a_number_in_a_comment_does_not_count_if_the_item_shows_another_code() {
    let repainted = item(None, "3150-0042", "1978 repaint");
    let next = settings().next_label_code(&[repainted], &places(), AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0043"));
}

#[test]
fn a_year_in_a_comment_is_not_a_code_if_no_comment_has_codes() {
    let mut layout = settings();
    layout
        .places
        .retain(|_, place| !matches!(place.label_codes, Some(LabelCodes::InComment(_))));
    let repainted = item(None, "3150", "1978 repaint");

    assert!(layout.read_item(&repainted, &places()).needs_label_code());
    let next = layout.next_label_code(&[repainted], &places(), AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0001"));
}

#[test]
fn the_next_code_is_one_past_the_highest_until_none_are_left() {
    let cases = [
        (["1-0042", "2-0007", "3"], Some("0043")),
        (["1-0099-2", "2-0099-1", "3"], Some("0100")),
        (["1", "2", "3"], Some("0001")),
        (["1-9998", "2-0001", "3"], Some("9999")),
        (["1-9999", "2-0001", "3"], None),
    ];

    for (road_numbers, expected) in cases {
        let items = road_numbers.map(|road_number| item(None, road_number, ""));
        let next = settings().next_label_code(&items, &places(), AFTER_NUMBER);
        assert_eq!(next.as_deref(), expected);
    }
}

#[test]
fn a_code_written_on_any_item_is_never_the_next_code() {
    let cases = [
        ("106", "107", "108-300", Some("108")),
        ("106", "107", "3152-108A", Some("109")),
        ("106", "107", "ATSF-265-108-(1)", Some("109")),
        ("997", "998", "3152-999-A", None),
    ];

    for (shown, in_comment, road_number, expected) in cases {
        let items = [
            item(IN_COMMENT, "3150", shown),
            item(None, "3151-0042", in_comment),
            item(IN_COMMENT, road_number, "042 red"),
        ];
        let next = settings().next_label_code(&items, &places(), LabelCodes::InComment(THREE));
        assert_eq!(next.as_deref(), expected);
    }
}

#[test]
fn codes_with_a_different_number_of_digits_are_counted_apart() {
    let items = [item(None, "3150-0042", ""), item(IN_COMMENT, "3151", "107")];
    let next = |label_codes| settings().next_label_code(&items, &places(), label_codes);

    assert_eq!(next(AFTER_NUMBER).as_deref(), Some("0043"));
    assert_eq!(next(LabelCodes::InComment(FOUR)).as_deref(), Some("0043"));
    assert_eq!(next(LabelCodes::InComment(THREE)).as_deref(), Some("108"));
    assert_eq!(next(LabelCodes::Unused), None);
}
