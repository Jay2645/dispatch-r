//! These tests look up where an item is and why it is in the shop. Most of them
//! use a made-up house with places inside other places.

mod common;

use common::place;
use dispatchrr_equipment::{
    CopyForm, ItemPlace, LabelCodes, LayoutSettings, NamedPlace, Place, PlaceLookup, PlaceSettings,
    Role, ShopState,
};

fn house() -> [Place; 10] {
    [
        place("house", None),
        place("shelf", Some("house")),
        place("workshop", Some("house")),
        place("bench", Some("workshop")),
        place("couplers", Some("bench")),
        place("paint", Some("bench")),
        place("wheels", Some("workshop")),
        place("tray", Some("wheels")),
        place("tests", Some("workshop")),
        place("rack", Some("tests")),
    ]
}

fn named(key: &str) -> NamedPlace {
    NamedPlace {
        key: key.to_owned(),
        name: format!("The {key}"),
    }
}

fn item_place(key: &str, inside: &[&str]) -> ItemPlace {
    ItemPlace {
        place: named(key),
        inside: inside.iter().map(|key| named(key)).collect(),
    }
}

fn shop_state(places: &[Place], roles: &[(&str, Role)], key: &str) -> Option<ShopState> {
    let roles = roles.iter().map(|&(key, role)| {
        let settings = PlaceSettings {
            role: Some(role),
            label_codes: None,
        };
        (key.to_owned(), settings)
    });
    let settings = LayoutSettings {
        label_codes: LabelCodes::Unused,
        copy_form: CopyForm::Plain,
        places: roles.collect(),
    };
    settings.shop_state(key, &PlaceLookup::new(places))
}

#[test]
fn an_item_is_in_a_place_and_every_place_around_it() {
    let house = house();
    let places = PlaceLookup::new(&house);
    let couplers = item_place("couplers", &["bench", "workshop", "house"]);
    assert_eq!(ItemPlace::find("couplers", &places), Some(couplers));
    assert_eq!(
        ItemPlace::find("house", &places),
        Some(item_place("house", &[]))
    );
    assert_eq!(ItemPlace::find("attic", &places), None);
}

#[test]
fn a_place_names_a_fault_only_if_it_is_marked_and_contains_nothing() {
    let roles = [
        ("house", Role::Storage),
        ("workshop", Role::Shop),
        ("couplers", Role::Fault),
        ("paint", Role::Stage),
        ("wheels", Role::Fault),
        ("tests", Role::Stage),
        ("attic", Role::Fault),
    ];
    let cases = [
        ("shelf", None),
        ("attic", None),
        ("couplers", Some(ShopState::Fault(named("couplers")))),
        ("paint", Some(ShopState::Stage(named("paint")))),
        (
            "bench",
            Some(ShopState::Other(item_place(
                "bench",
                &["workshop", "house"],
            ))),
        ),
        (
            "wheels",
            Some(ShopState::Other(item_place(
                "wheels",
                &["workshop", "house"],
            ))),
        ),
        (
            "tray",
            Some(ShopState::Other(item_place(
                "tray",
                &["wheels", "workshop", "house"],
            ))),
        ),
        (
            "rack",
            Some(ShopState::Other(item_place(
                "rack",
                &["tests", "workshop", "house"],
            ))),
        ),
    ];

    for (key, expected) in cases {
        assert_eq!(shop_state(&house(), &roles, key), expected, "{key}");
    }
}

#[test]
fn a_place_at_the_top_can_name_a_fault() {
    let couplers = [place("couplers", None)];
    let expected = ShopState::Fault(named("couplers"));
    let found = shop_state(&couplers, &[("couplers", Role::Fault)], "couplers");
    assert_eq!(found, Some(expected));
    assert_eq!(shop_state(&couplers, &[], "couplers"), None);
}
