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

fn settings(roles: &[(&str, Role)]) -> LayoutSettings {
    let roles = roles.iter().map(|&(key, role)| {
        let settings = PlaceSettings {
            role: Some(role),
            label_codes: None,
        };
        (key.to_owned(), settings)
    });

    LayoutSettings {
        label_codes: LabelCodes::Unused,
        copy_form: CopyForm::Plain,
        places: roles.collect(),
    }
}

fn shop_state(places: &[Place], roles: &[(&str, Role)], key: &str) -> Option<ShopState> {
    settings(roles).shop_state(key, &PlaceLookup::new(places))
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
    let on_bench = |key| item_place(key, &["bench", "workshop", "house"]);
    let in_workshop = |key| item_place(key, &["workshop", "house"]);
    let tray = item_place("tray", &["wheels", "workshop", "house"]);
    let rack = item_place("rack", &["tests", "workshop", "house"]);
    let cases = [
        ("shelf", None),
        ("attic", None),
        ("couplers", Some(ShopState::Fault(on_bench("couplers")))),
        ("paint", Some(ShopState::Stage(on_bench("paint")))),
        ("bench", Some(ShopState::Other(in_workshop("bench")))),
        ("wheels", Some(ShopState::Other(in_workshop("wheels")))),
        ("tray", Some(ShopState::Other(tray))),
        ("rack", Some(ShopState::Other(rack))),
    ];

    for (key, expected) in cases {
        assert_eq!(shop_state(&house(), &roles, key), expected, "{key}");
    }
}

#[test]
fn a_place_at_the_top_can_name_a_fault() {
    let couplers = [place("couplers", None)];
    let expected = ShopState::Fault(item_place("couplers", &[]));
    let found = shop_state(&couplers, &[("couplers", Role::Fault)], "couplers");
    assert_eq!(found, Some(expected));
    assert_eq!(shop_state(&couplers, &[], "couplers"), None);
}

// The tracks `repairs` and `drawer` are real places. The tracks `couplers` and
// `paint` are only names for the work that an item needs. The attic has no
// role.
#[test]
fn an_item_in_the_shop_is_at_the_place_around_the_shop_or_at_the_shop() {
    let places = [
        place("town", None),
        place("repairs", Some("town")),
        place("basement", None),
        place("cabinet", Some("basement")),
        place("drawer", Some("cabinet")),
        place("workshop", Some("basement")),
        place("paint", Some("workshop")),
        place("workbench", None),
        place("couplers", Some("workbench")),
        place("attic", None),
        place("crate", Some("attic")),
        place("barn", None),
        place("repair room", Some("barn")),
        place("wheel work", Some("repair room")),
    ];
    let settings = settings(&[
        ("town", Role::Layout),
        ("repairs", Role::Fault),
        ("basement", Role::Storage),
        ("drawer", Role::Fault),
        ("workshop", Role::Shop),
        ("paint", Role::Stage),
        ("workbench", Role::Shop),
        ("couplers", Role::Fault),
        ("crate", Role::Fault),
        ("repair room", Role::Shop),
        ("wheel work", Role::Fault),
    ]);
    let cabinet = || Some(item_place("cabinet", &["basement"]));
    let cases = [
        ("repairs", Some(item_place("town", &[]))),
        ("drawer", cabinet()),
        ("paint", Some(item_place("basement", &[]))),
        ("workshop", Some(item_place("basement", &[]))),
        // If no layout or storage place surrounds one of these tracks, an item
        // on the track is at the repair shop. If a place marked as a shop is
        // inside a place with no role, the marked place is still the repair
        // shop. If no place is marked as a shop, the outermost place is the
        // repair shop.
        ("couplers", Some(item_place("workbench", &[]))),
        ("workbench", Some(item_place("workbench", &[]))),
        ("wheel work", Some(item_place("repair room", &["barn"]))),
        ("crate", Some(item_place("attic", &[]))),
        // The cabinet and the attic are not in the shop.
        ("cabinet", cabinet()),
        ("attic", Some(item_place("attic", &[]))),
    ];
    let places = PlaceLookup::new(&places);

    for (key, expected) in cases {
        assert_eq!(settings.item_place(key, &places), expected, "{key}");
    }
}
