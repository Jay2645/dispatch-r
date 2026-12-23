//! These tests look up places in a house with a layout. The layout's program
//! can save bad data, so some tests use a list of places with mistakes in it.

use dispatchrr_equipment::{Place, PlaceLookup};

fn place(key: &str, inside: Option<&str>) -> Place {
    Place {
        key: key.to_owned(),
        name: format!("The {key}"),
        inside: inside.map(str::to_owned),
        track_type: None,
    }
}

fn house() -> Vec<Place> {
    vec![
        place("tote", Some("shelf")),
        place("house", None),
        place("shelf", Some("basement")),
        place("basement", Some("house")),
        place("bench", Some("basement")),
    ]
}

fn keys<'a>(places: &[&'a Place]) -> Vec<&'a str> {
    places.iter().map(|place| place.key.as_str()).collect()
}

#[test]
fn a_place_is_found_by_its_key() {
    let house = house();
    let places = PlaceLookup::new(&house);
    assert_eq!(places.get("shelf"), Some(&place("shelf", Some("basement"))));
    assert_eq!(places.get("The shelf"), None);
}

#[test]
fn a_path_starts_with_the_innermost_place() {
    let house = house();
    let places = PlaceLookup::new(&house);
    let path = keys(&places.path("tote"));
    assert_eq!(path, ["tote", "shelf", "basement", "house"]);
    assert_eq!(keys(&places.path("house")), ["house"]);
    assert_eq!(keys(&places.path("attic")), [""; 0]);
}

#[test]
fn contents_are_only_the_places_directly_inside() {
    let house = house();
    let places = PlaceLookup::new(&house);
    assert_eq!(keys(places.contents("basement")), ["shelf", "bench"]);
    assert_eq!(keys(places.contents("house")), ["basement"]);
    assert_eq!(keys(places.contents("tote")), [""; 0]);
}

#[test]
fn a_path_ends_where_places_are_inside_each_other() {
    let list = [
        place("tote", Some("shelf")),
        place("shelf", Some("closet")),
        place("closet", Some("shelf")),
        place("box", Some("box")),
    ];
    let places = PlaceLookup::new(&list);
    assert_eq!(keys(&places.path("tote")), ["tote", "shelf", "closet"]);
    assert_eq!(keys(&places.path("closet")), ["closet", "shelf"]);
    assert_eq!(keys(&places.path("box")), ["box"]);
}

#[test]
fn a_place_inside_a_missing_place_is_at_the_top() {
    let list = [place("shelf", Some("closet"))];
    let places = PlaceLookup::new(&list);
    assert_eq!(keys(&places.path("shelf")), ["shelf"]);
    assert_eq!(places.get("closet"), None);
}

#[test]
fn the_first_of_two_places_with_the_same_key_counts() {
    let list = [
        place("shelf", Some("closet")),
        place("closet", None),
        place("attic", None),
        place("shelf", Some("attic")),
    ];
    let places = PlaceLookup::new(&list);
    assert_eq!(keys(&places.path("shelf")), ["shelf", "closet"]);
    assert_eq!(keys(places.contents("closet")), ["shelf"]);
    assert_eq!(keys(places.contents("attic")), [""; 0]);
}
