//! These tests check the settings suggested for short lists of cars. Sections 1
//! and 4 of `docs/architecture/0005-inventory.md` have the rules.

mod common;

use std::num::NonZeroU8;

use common::place;
use dispatchrr_equipment::{
    CopyForm, ItemEntry, LabelCodes, Place, PlaceLookup, SuggestedCodes, suggest_codes,
};

const FOUR: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);
const AFTER_NUMBER: Option<LabelCodes> = Some(LabelCodes::AfterRoadNumber(FOUR));
const IN_COMMENT: Option<LabelCodes> = Some(LabelCodes::InComment(FOUR));
const UNUSED: Option<LabelCodes> = Some(LabelCodes::Unused);

// Each entry has the key of a place, a road number, and a comment.
type Car = (&'static str, String, String);

// Makes cars from a road number and a comment. Each `#` becomes a different
// two-digit number.
fn cars(count: usize, place: &'static str, number: &str, comment: &str) -> Vec<Car> {
    let car = |digits: usize| {
        let fill = |text: &str| text.replace('#', &digits.to_string());
        (place, fill(number), fill(comment))
    };
    (10..10 + count).map(car).collect()
}

fn item((place, road_number, comment): &Car) -> ItemEntry<'_> {
    ItemEntry {
        place: Some(place),
        road_number,
        comment,
    }
}

fn suggest(cars: &[Car]) -> SuggestedCodes {
    let places = ["1", "2", "3", "4"].map(|key| place(key, None));
    let tracks = ["1s1", "1s2"].map(|key| place(key, Some("1")));
    suggest_in(&[&places[..], &tracks].concat(), cars)
}

fn suggest_in(places: &[Place], cars: &[Car]) -> SuggestedCodes {
    let items: Vec<_> = cars.iter().map(item).collect();
    suggest_codes(&items, &PlaceLookup::new(places))
}

fn house() -> [Place; 7] {
    [
        place("house", None),
        place("basement", Some("house")),
        place("shelf", Some("basement")),
        place("box", Some("shelf")),
        place("tote", Some("shelf")),
        place("closet", Some("house")),
        place("drawer", Some("closet")),
    ]
}

fn label_codes(number: &str, comment: &str) -> Option<LabelCodes> {
    suggest(&cars(20, "1", number, comment)).label_codes
}

fn copy_form(numbers: &[&str]) -> Option<CopyForm> {
    let cars: Vec<_> = numbers
        .iter()
        .flat_map(|number| cars(1, "1", number, ""))
        .collect();
    suggest(&cars).copy_form
}

#[test]
fn codes_that_most_cars_have_are_found_with_their_number_of_digits() {
    let two = LabelCodes::InComment(NonZeroU8::MIN.saturating_add(1));

    assert_eq!(label_codes("31#-00#", ""), AFTER_NUMBER);
    assert_eq!(label_codes("-00#", ""), AFTER_NUMBER);
    assert_eq!(label_codes("31#", "00# needs weight"), IN_COMMENT);
    assert_eq!(label_codes("31#-1", "#"), Some(two));
    assert_eq!(label_codes("31#", "needs weight"), UNUSED);
}

#[test]
fn a_code_has_at_most_eight_digits() {
    let eight = LabelCodes::AfterRoadNumber(NonZeroU8::MIN.saturating_add(7));

    assert_eq!(label_codes("31#-000000#", ""), Some(eight));
    assert_eq!(label_codes("31#-0000000#", ""), UNUSED);
}

#[test]
fn cars_in_a_set_can_share_a_code_after_the_road_number() {
    let set = [
        cars(10, "1", "3150-0042-#", ""),
        cars(10, "1", "31#-00#", ""),
    ]
    .concat();
    assert_eq!(suggest(&set).label_codes, AFTER_NUMBER);
}

#[test]
fn nothing_is_suggested_unless_more_than_half_or_almost_none_have_a_code() {
    for (coded, expected) in [
        (0, UNUSED),
        (2, UNUSED),
        (3, None),
        (10, None),
        (11, AFTER_NUMBER),
    ] {
        let list = [
            cars(coded, "1", "31#-00#", ""),
            cars(20 - coded, "1", "32#", ""),
        ]
        .concat();
        assert_eq!(suggest(&list).label_codes, expected, "{coded}");
    }
}

#[test]
fn a_few_repeated_codes_are_accepted() {
    for (repeats, expected) in [(2, AFTER_NUMBER), (3, None)] {
        let list = [
            cars(20 - repeats, "1", "31#-00#", ""),
            cars(repeats, "1", "32#-0010", ""),
        ];
        assert_eq!(suggest(&list.concat()).label_codes, expected, "{repeats}");
    }
}

#[test]
fn a_repeated_code_counts_toward_more_than_half() {
    let coded = [cars(10, "1", "31#-00#", ""), cars(1, "1", "32#-0010", "")].concat();
    let list = [coded, cars(9, "1", "33#", "")].concat();
    assert_eq!(suggest(&list).label_codes, AFTER_NUMBER);
}

#[test]
fn nothing_is_suggested_for_fewer_than_ten_cars() {
    assert_eq!(suggest(&cars(9, "1", "31#-00#", "")).label_codes, None);
    assert_eq!(
        suggest(&cars(10, "1", "31#-00#", "")).label_codes,
        AFTER_NUMBER
    );
    assert_eq!(suggest(&[]).label_codes, None);
}

#[test]
fn numbers_that_are_not_codes_do_not_look_like_codes() {
    assert_eq!(label_codes("31#", "19# repaint"), None);
    assert_eq!(label_codes("31#", "18#"), None);
    assert_eq!(label_codes("31#", "20#"), None);
    assert_eq!(label_codes("31#", "4000 gallons"), None);
    assert_eq!(label_codes("ATSF-26#", ""), None);
    assert_eq!(label_codes("31#-00#", "00#"), None);
}

#[test]
fn a_few_copies_and_years_leave_label_codes_unused() {
    let list = [
        cars(18, "1", "31#", ""),
        cars(2, "1", "3150-1", "1978 repaint"),
    ]
    .concat();
    let suggested = suggest(&list);

    assert_eq!(suggested.label_codes, UNUSED);
    assert_eq!(suggested.copy_form, Some(CopyForm::Plain));
}

#[test]
fn one_digit_after_the_road_number_is_not_a_label_code() {
    let list = [cars(3, "1", "31#-1", ""), cars(17, "1", "32#", "")].concat();
    assert_eq!(suggest(&list).label_codes, UNUSED);
}

#[test]
fn only_a_location_that_clearly_differs_is_listed() {
    let coded = [cars(30, "1", "31#-00#", ""), cars(10, "2", "32#-01#", "")].concat();
    let other = [cars(10, "3", "33#", "02#"), cars(9, "4", "34#", "")].concat();
    let suggested = suggest(&[coded, other].concat());

    assert_eq!(suggested.label_codes, AFTER_NUMBER);
    assert_eq!(
        suggested.places.into_iter().collect::<Vec<_>>(),
        [("3".to_owned(), LabelCodes::InComment(FOUR))]
    );
}

#[test]
fn locations_are_listed_when_the_layout_has_no_clear_setting() {
    let list = [cars(10, "1", "31#-00#", ""), cars(10, "2", "32#", "")].concat();
    let suggested = suggest(&list);

    assert_eq!(suggested.label_codes, None);
    assert_eq!(suggested.places.get("1").copied(), AFTER_NUMBER);
    assert_eq!(suggested.places.get("2").copied(), UNUSED);
}

#[test]
fn cars_on_all_the_tracks_of_a_location_count_together() {
    let coded = [cars(5, "1s1", "31#-00#", ""), cars(5, "1s2", "32#-01#", "")];
    let list = [coded.concat(), cars(10, "2", "33#", "")].concat();
    let places = suggest(&list).places;

    assert_eq!(places.get("1").copied(), AFTER_NUMBER);
    assert_eq!(places.len(), 2);
}

#[test]
fn cars_in_a_place_that_does_not_exist_count_only_for_the_layout() {
    let list = [cars(10, "1", "31#-00#", ""), cars(10, "attic", "32#", "")].concat();
    let suggested = suggest(&list);

    assert_eq!(suggested.label_codes, None);
    assert_eq!(suggested.places.into_keys().collect::<Vec<_>>(), ["1"]);
}

#[test]
fn a_location_is_compared_with_the_location_around_it() {
    let shelf = [cars(6, "box", "31#", "00#"), cars(6, "tote", "32#", "01#")].concat();
    let drawer = cars(30, "drawer", "33#-02#", "");

    // Everything in the basement is on the shelf, so both have the same answer.
    // Only the basement is listed.
    let suggested = suggest_in(&house(), &[shelf.clone(), drawer.clone()].concat());
    assert_eq!(suggested.label_codes, AFTER_NUMBER);
    let suggested: Vec<_> = suggested.places.into_iter().collect();
    assert_eq!(
        suggested,
        [("basement".to_owned(), LabelCodes::InComment(FOUR))]
    );

    // Half of the cars in the basement have no code, so the basement has no
    // clear answer. The shelf is then compared with the house.
    let bare = cars(12, "basement", "34#", "");
    let suggested = suggest_in(&house(), &[shelf, bare, drawer].concat());
    assert_eq!(suggested.label_codes, AFTER_NUMBER);
    let suggested: Vec<_> = suggested.places.into_iter().collect();
    assert_eq!(
        suggested,
        [("shelf".to_owned(), LabelCodes::InComment(FOUR))]
    );
}

#[test]
fn a_track_that_differs_from_its_clear_location_is_listed() {
    let list = [cars(30, "box", "31#-00#", ""), cars(10, "tote", "32#", "")].concat();
    let suggested = suggest_in(&house(), &list);
    assert_eq!(suggested.label_codes, AFTER_NUMBER);
    assert_eq!(
        suggested.places.into_iter().collect::<Vec<_>>(),
        [("tote".to_owned(), LabelCodes::Unused)]
    );
}

#[test]
fn a_track_is_compared_with_the_nearest_place_around_it() {
    // The basement and the shelf hold the same cars and get the same answer.
    // The basement is listed, but the shelf is not. The tote has a different
    // answer and gets its own entry.
    let list = [
        cars(30, "drawer", "31#-00#", ""),
        cars(20, "box", "32#", "00#"),
        cars(10, "tote", "33#-01#", ""),
    ]
    .concat();
    let suggested = suggest_in(&house(), &list);
    assert_eq!(suggested.label_codes, AFTER_NUMBER);
    assert_eq!(
        suggested.places.into_iter().collect::<Vec<_>>(),
        [
            ("basement".to_owned(), LabelCodes::InComment(FOUR)),
            ("tote".to_owned(), LabelCodes::AfterRoadNumber(FOUR)),
        ]
    );
}

#[test]
fn a_track_with_fewer_than_ten_cars_is_not_listed() {
    let list = [cars(30, "box", "31#-00#", ""), cars(9, "tote", "32#", "")].concat();
    let suggested = suggest_in(&house(), &list);
    assert_eq!(suggested.places, [].into());
}

#[test]
fn places_inside_each_other_are_compared_only_once() {
    let places = [
        place("shelf", Some("closet")),
        place("closet", Some("shelf")),
    ];
    let list = [
        cars(10, "shelf", "31#-00#", ""),
        cars(30, "attic", "32#", ""),
    ]
    .concat();
    let suggested = suggest_in(&places, &list);
    assert_eq!(suggested.places, [].into());
}

#[test]
fn the_copy_form_comes_from_copies_with_the_same_base_number() {
    assert_eq!(copy_form(&["3150-1", "3150-2"]), Some(CopyForm::Plain));
    assert_eq!(
        copy_form(&["3150", "3150-(1)"]),
        Some(CopyForm::Parentheses)
    );
    assert_eq!(copy_form(&["3150", "3150-1", "3150-(2)"]), None);
    assert_eq!(copy_form(&["3150", "3150-1042"]), None);
    assert_eq!(copy_form(&["3150", "3151"]), None);
    assert_eq!(copy_form(&["3150-0042-1", "3150-0042-2"]), None);
}

#[test]
fn a_number_after_letters_is_not_a_copy_number() {
    let numbers = ["C-1", "C-2", "3150", "3150-(1)"];
    assert_eq!(copy_form(&numbers), Some(CopyForm::Parentheses));
}

#[test]
fn a_european_check_digit_is_not_a_copy_number() {
    assert_eq!(copy_form(&["21 80 124 7 567-8", "21 80 124 7 568-6"]), None);
}
