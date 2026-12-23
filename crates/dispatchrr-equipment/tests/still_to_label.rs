//! The layout in these tests has four-digit label codes after the road number.
//! Some of its locations and tracks have a different setting. The rules are in
//! records 0003 and 0005 in `docs/architecture`.

use std::num::NonZeroU8;

use dispatchrr_equipment::{CopyForm, ItemEntry, LabelCodes, LayoutSettings, PlaceSettings, Role};

const THREE: NonZeroU8 = NonZeroU8::MIN.saturating_add(2);
const FOUR: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);
const FIVE: NonZeroU8 = NonZeroU8::MIN.saturating_add(4);
const AFTER_NUMBER: LabelCodes = LabelCodes::AfterRoadNumber(FOUR);

const SHOP: Option<&str> = Some("2");
const NO_CODES: Option<&str> = Some("3");
const IN_COMMENT: Option<&str> = Some("4");

fn settings() -> LayoutSettings {
    let place = |(id, role, label_codes): (&str, _, _)| {
        (id.to_owned(), PlaceSettings { role, label_codes })
    };
    let locations = [
        ("2", Some(Role::Shop), None),
        ("3", Some(Role::Storage), Some(LabelCodes::Unused)),
        ("4", Some(Role::Storage), Some(LabelCodes::InComment(THREE))),
        ("5", None, Some(LabelCodes::InComment(FOUR))),
    ];
    let tracks = [
        ("2s1", Some(Role::Fault), None),
        ("2s2", Some(Role::Stage), Some(LabelCodes::Unused)),
        ("3s1", None, Some(AFTER_NUMBER)),
        ("3s2", None, Some(LabelCodes::AfterRoadNumber(FIVE))),
    ];

    LayoutSettings {
        label_codes: AFTER_NUMBER,
        copy_form: CopyForm::Plain,
        locations: locations.map(place).into(),
        tracks: tracks.map(place).into(),
    }
}

fn item<'a>(location: Option<&'a str>, road_number: &'a str, comment: &'a str) -> ItemEntry<'a> {
    ItemEntry {
        location,
        track: None,
        road_number,
        comment,
    }
}

fn needs_code(location: Option<&str>, road_number: &str, comment: &str) -> bool {
    let item = item(location, road_number, comment);
    settings().read_item(&item).needs_label_code()
}

fn track_needs_code(location: Option<&str>, track: &str) -> bool {
    let item = ItemEntry {
        track: Some(track),
        ..item(location, "3150", "")
    };
    settings().read_item(&item).needs_label_code()
}

fn next_code(road_numbers: &[&str]) -> Option<String> {
    let items: Vec<_> = road_numbers
        .iter()
        .map(|number| item(None, number, ""))
        .collect();
    settings().next_label_code(&items, AFTER_NUMBER)
}

#[test]
fn an_item_without_a_code_needs_one_where_codes_are_used() {
    assert!(needs_code(None, "3150", ""));
    assert!(needs_code(None, "3150-1", ""));
    assert!(needs_code(IN_COMMENT, "3150", "red"));
}

#[test]
fn an_item_with_a_code_does_not_need_one() {
    assert!(!needs_code(None, "3150-0042", ""));
    assert!(!needs_code(None, "3150-0042-1", ""));
    assert!(!needs_code(IN_COMMENT, "3150", "042 red"));
}

#[test]
fn an_item_does_not_need_a_code_where_codes_are_not_used() {
    assert!(!needs_code(NO_CODES, "3150", ""));
    assert!(track_needs_code(NO_CODES, "3s1"));
}

#[test]
fn an_item_in_the_shop_needs_a_code_if_codes_are_used_there() {
    assert!(needs_code(SHOP, "3150", ""));
    assert!(track_needs_code(SHOP, "2s1"));
    assert!(!track_needs_code(SHOP, "2s2"));
}

#[test]
fn an_item_that_moved_keeps_its_code_and_needs_no_other() {
    let cases = [
        (IN_COMMENT, "3150-0042", "red", Some("0042"), "3150"),
        (None, "3150", "042 red", Some("042"), "3150"),
        (NO_CODES, "3150-0042", "", Some("0042"), "3150"),
        (NO_CODES, "3150", "red", None, "3150"),
        // With `Unused`, the `2650` is read as a copy number.
        (NO_CODES, "ATSF-2650", "", None, "ATSF"),
    ];

    for (location, road_number, comment, code, base) in cases {
        let reading = settings().read_item(&item(location, road_number, comment));
        assert_eq!(reading.label_code.as_deref(), code);
        assert_eq!(reading.road_number.base, base);
        assert!(!reading.needs_label_code());
    }
}

#[test]
fn a_code_where_the_item_is_now_comes_first() {
    let both = |location| {
        let item = item(location, "3150-0042", "107 red");
        settings().read_item(&item).label_code
    };
    assert_eq!(both(IN_COMMENT).as_deref(), Some("107"));
    assert_eq!(both(None).as_deref(), Some("0042"));
    assert_eq!(both(NO_CODES).as_deref(), Some("0042"));
}

#[test]
fn the_layouts_setting_comes_before_those_of_other_locations_and_tracks() {
    let layout = LayoutSettings {
        label_codes: LabelCodes::InComment(FOUR),
        ..settings()
    };
    let reading = layout.read_item(&item(NO_CODES, "3150-2650", "0042 red"));
    assert_eq!(reading.label_code.as_deref(), Some("0042"));
}

#[test]
fn a_list_is_read_like_each_of_its_items() {
    let items = [item(None, "1-0007", ""), item(IN_COMMENT, "2", "107 red")];
    let readings = items.map(|item| settings().read_item(&item));
    assert_eq!(settings().read_items(&items), readings);
}

#[test]
fn the_code_of_an_item_that_moved_still_counts_for_the_next_code() {
    let items = [item(None, "1-0007", ""), item(NO_CODES, "12345-0042", "")];
    let next = settings().next_label_code(&items, AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0043"));
}

#[test]
fn a_code_after_the_road_number_counts_when_the_item_shows_another_code() {
    let items = [
        item(None, "3150-0041", ""),
        item(IN_COMMENT, "3151-0042", "100 ton hopper"),
        item(NO_CODES, "ATSF-2650", ""),
    ];
    let next = settings().next_label_code(&items, AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0043"));

    let only_comments = LayoutSettings {
        label_codes: LabelCodes::InComment(FOUR),
        tracks: [].into(),
        ..settings()
    };
    let next = only_comments.next_label_code(&items, AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0001"));
}

#[test]
fn a_code_in_the_form_of_one_track_counts_after_the_item_moves() {
    let moved = item(None, "3150-00042", "");
    let next = settings().next_label_code(&[moved], LabelCodes::AfterRoadNumber(FIVE));

    assert!(!settings().read_item(&moved).needs_label_code());
    assert_eq!(next.as_deref(), Some("00043"));
}

#[test]
fn a_number_in_a_comment_does_not_count_if_the_item_shows_another_code() {
    let repainted = item(None, "3150-0042", "1978 repaint");
    let code = settings().read_item(&repainted).label_code;
    assert_eq!(code.as_deref(), Some("0042"));
    let next = settings().next_label_code(&[repainted], AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0043"));
}

#[test]
fn a_year_in_a_comment_is_not_a_code_if_no_comment_has_codes() {
    let layout = LayoutSettings {
        locations: [].into(),
        ..settings()
    };
    let repainted = item(None, "3150", "1978 repaint");

    assert!(layout.read_item(&repainted).needs_label_code());
    let next = layout.next_label_code(&[repainted], AFTER_NUMBER);
    assert_eq!(next.as_deref(), Some("0001"));
}

#[test]
fn the_next_code_is_one_past_the_highest() {
    assert_eq!(
        next_code(&["1-0042", "2-0007", "3"]).as_deref(),
        Some("0043")
    );
    assert_eq!(
        next_code(&["1-0099-2", "2-0099-1"]).as_deref(),
        Some("0100")
    );
    assert_eq!(next_code(&["3150"]).as_deref(), Some("0001"));
}

#[test]
fn there_is_no_next_code_after_the_last_one() {
    assert_eq!(next_code(&["1-9998"]).as_deref(), Some("9999"));
    assert_eq!(next_code(&["1-9999", "2-0001"]), None);
}

#[test]
fn codes_with_a_different_number_of_digits_are_counted_apart() {
    let items = [item(None, "3150-0042", ""), item(IN_COMMENT, "3151", "107")];
    let next = |label_codes| settings().next_label_code(&items, label_codes);

    assert_eq!(next(AFTER_NUMBER).as_deref(), Some("0043"));
    assert_eq!(next(LabelCodes::InComment(FOUR)).as_deref(), Some("0043"));
    assert_eq!(next(LabelCodes::InComment(THREE)).as_deref(), Some("108"));
    assert_eq!(next(LabelCodes::Unused), None);
}
