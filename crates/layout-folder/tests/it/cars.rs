//! Cars: the fields, where a car is, the joined id, clones and planned moves.
//!
//! Expected values are the sentences of "Cars" in `docs/reference/jmri-inventory-files.md`.

use layout_folder::{Cars, Error, Whereabouts};

use crate::support::{CARS, cars_doc, doc};

fn cars() -> Cars {
    Cars::from_document(&doc(CARS)).expect("cars are read")
}

fn at(location: &str, track: &str) -> Whereabouts {
    Whereabouts::Track {
        location: location.into(),
        track: track.into(),
    }
}

/// A cars file holding the given `<car .../>` elements.
fn read(cars: &[&str]) -> Cars {
    Cars::from_document(&cars_doc(&cars.join("\r\n"))).expect("cars are read")
}

#[test]
fn a_car_has_the_fields_the_description_lists() {
    let cars = cars();
    let car = cars.get("ATSF12345-7").expect("car");
    assert_eq!(car.stock.road_name.as_deref(), Some("ATSF"));
    assert_eq!(car.stock.road_number.as_deref(), Some("12345-7"));
    assert_eq!(car.car_type.as_deref(), Some("Boxcar"));
    assert_eq!(car.length.as_deref(), Some("40"));
    assert_eq!(car.color.as_deref(), Some("Red"));
    assert_eq!(car.weight.as_deref(), Some("4.5"));
    assert_eq!(car.weight_tons.as_deref(), Some("30"));
    assert_eq!(car.built.as_deref(), Some("6-1952"));
    assert_eq!(car.stock.owner.as_deref(), Some("Me"));
    assert_eq!(
        car.stock.comment.as_deref(),
        Some("Needs <b>new</b> trucks & paint")
    );
    assert_eq!(car.stock.whereabouts, at("1", "1s1"));
    assert!(!car.stock.out_of_service);
    assert_eq!(car.stock.planned_move.len(), 0);
}

#[test]
fn a_car_has_the_operating_state_inventory_reads() {
    let cars = cars();
    let car = cars.get("ATSF12345-7").expect("car");
    assert_eq!(car.load.as_deref(), Some("Tools"));
    assert_eq!(car.kernel.as_deref(), Some("Pair"));
    assert_eq!(car.lead_kernel.as_deref(), Some("ATSF12345-7"));
}

#[test]
fn a_car_with_nothing_set_has_none_for_each_field() {
    let cars = read(&["<car roadName=\"X\" roadNumber=\"1\" color=\"\" comment=\"\" />"]);
    let car = cars.get("X1").expect("car");
    assert_eq!(car.color, None);
    assert_eq!(car.stock.comment, None);
    assert_eq!(car.stock.owner, None);
    assert_eq!(car.car_type, None);
}

#[test]
fn the_cars_are_the_real_ones_in_file_order_and_the_clone_is_not_one() {
    let cars = cars();
    let ids: Vec<&str> = cars.items().iter().map(|c| c.stock.id.as_str()).collect();
    assert_eq!(ids, ["ATSF12345-7", "CN55", "CN56", "CN57", "CN58", "CN59"]);
    assert_eq!(cars.stand_ins().len(), 1);
    assert!(cars.get("CN59-(Clone)0001").is_none());
}

#[test]
fn where_a_car_is_covers_a_track_a_location_alone_unknown_and_nowhere() {
    let cars = cars();
    let whereabouts = |id: &str| cars.get(id).expect("car").stock.whereabouts.clone();
    assert_eq!(whereabouts("ATSF12345-7"), at("1", "1s1"));
    assert_eq!(
        whereabouts("CN55"),
        Whereabouts::Location {
            location: "1".into()
        }
    );
    assert_eq!(whereabouts("CN56"), Whereabouts::Unknown);
    assert_eq!(whereabouts("CN57"), Whereabouts::Nowhere);
}

#[test]
fn a_stored_location_with_an_empty_track_is_a_location_with_no_track() {
    let cars =
        read(&["<car roadName=\"A\" roadNumber=\"1\" locationId=\"3\" secLocationId=\"\" />"]);
    assert_eq!(
        cars.get("A1").expect("car").stock.whereabouts,
        Whereabouts::Location {
            location: "3".into()
        }
    );
}

#[test]
fn out_of_service_is_read_from_true_and_false() {
    let cars = cars();
    assert!(cars.get("CN55").expect("car").stock.out_of_service);
    assert!(!cars.get("CN57").expect("car").stock.out_of_service);

    let false_one = read(&["<car roadName=\"A\" roadNumber=\"1\" outOfService=\"false\" />"]);
    assert!(!false_one.get("A1").expect("car").stock.out_of_service);
}

#[test]
fn a_value_that_is_not_true_or_false_is_listed_and_the_rest_of_the_file_is_read() {
    // `True` is not `true`; the file stays readable, the car is listed with the flag unset,
    // and the problem names the car's element, the attribute and the value (record 0004, 15).
    let cars = read(&[
        "<car roadName=\"A\" roadNumber=\"1\" />",
        "<car roadName=\"A\" roadNumber=\"2\" outOfService=\"True\" color=\"Red\" />",
        "<car roadName=\"A\" roadNumber=\"3\" />",
    ]);
    assert_eq!(cars.items().len(), 3);
    let bad = cars
        .get("A2")
        .expect("the car with the bad value is still listed");
    assert!(!bad.stock.out_of_service);
    assert_eq!(bad.color.as_deref(), Some("Red"));
    let [problem] = cars.problems.as_slice() else {
        panic!("one problem expected: {:?}", cars.problems);
    };
    assert_eq!(problem.element, bad.stock.element);
    assert!(
        matches!(&problem.error, Error::BadValue { attribute, value, .. }
            if attribute == "outOfService" && value == "True"),
        "{problem:?}"
    );
}

#[test]
fn a_file_with_no_bad_values_has_no_problems() {
    let cars = cars();
    assert_eq!(cars.problems.len(), 0, "{:?}", cars.problems);
}

#[test]
fn the_key_is_the_road_name_and_number_joined_and_a_stale_stored_id_is_ignored() {
    let cars = read(&["<car id=\"OLD-ID\" roadName=\"CN\" roadNumber=\"60\" />"]);
    assert!(cars.get("CN60").is_some());
    assert!(cars.get("OLD-ID").is_none());
    assert_eq!(cars.items().first().expect("car").stock.id, "CN60");
}

#[test]
fn an_empty_road_name_joins_as_just_the_number() {
    let cars = read(&["<car roadName=\"\" roadNumber=\"77\" />"]);
    assert!(cars.get("77").is_some());
}

#[test]
fn two_pairs_that_join_to_the_same_id_keep_the_first_and_report_the_clash() {
    let cars = read(&[
        "<car roadName=\"CN\" roadNumber=\"W1\" color=\"First\" />",
        "<car roadName=\"CNW\" roadNumber=\"1\" color=\"Second\" />",
        "<car roadName=\"CN\" roadNumber=\"W1\" color=\"Third\" />",
    ]);
    assert_eq!(cars.items().len(), 1);
    assert_eq!(
        cars.get("CNW1").expect("kept").color.as_deref(),
        Some("First")
    );
    assert_eq!(cars.clashes.len(), 2);
    let clash = cars.clashes.first().expect("clash");
    assert_eq!(clash.id, "CNW1");
    assert_eq!(clash.kept, cars.items().first().expect("car").stock.element);
    assert_ne!(clash.dropped, clash.kept);
    let dropped: Vec<_> = cars.clashes.iter().map(|c| c.dropped).collect();
    assert_ne!(dropped.first(), dropped.last());
}

#[test]
fn a_car_in_a_planned_move_says_which_attributes_make_it_one() {
    let attributes = [
        "destinationId",
        "secDestinationId",
        "nextDestId",
        "nextDestTrackId",
        "routeLocationId",
        "routeDestinationId",
        "routePath",
        "scheduleId",
        "wait",
        "pickupId",
        "nextLoad",
        "rweDestId",
        "rwlDestId",
        "train",
    ];
    for attribute in attributes {
        let cars = read(&[&format!(
            "<car roadName=\"A\" roadNumber=\"1\" {attribute}=\"x\" />"
        )]);
        let car = cars.get("A1").expect("car");
        assert_eq!(car.stock.planned_move, [attribute], "{attribute}");
    }
}

#[test]
fn the_rwe_and_rwl_track_and_load_attributes_count_too() {
    for attribute in ["rweDestTrackId", "rwlDestTrackId", "rweLoad", "rwlLoad"] {
        let cars = read(&[&format!(
            "<car roadName=\"A\" roadNumber=\"1\" {attribute}=\"x\" />"
        )]);
        let car = cars.get("A1").expect("car");
        assert_eq!(car.stock.planned_move, [attribute], "{attribute}");
    }
}

#[test]
fn several_attributes_are_listed_in_the_order_written_and_empty_ones_do_not_count() {
    let cars = read(&[
        "<car roadName=\"A\" roadNumber=\"1\" train=\"Local\" destinationId=\"\" routePath=\"p\" />",
    ]);
    let car = cars.get("A1").expect("car");
    assert_eq!(car.stock.planned_move, ["train", "routePath"]);
}

#[test]
fn where_a_car_has_been_and_its_operating_state_do_not_make_a_planned_move() {
    let cars = read(&[
        "<car roadName=\"A\" roadNumber=\"1\" lastLocationId=\"1\" lastTrackId=\"1s1\" \
lastTrainId=\"t\" lastRouteId=\"r\" previousLocationId=\"1\" divisionId=\"d\" pickupTime=\"p\" \
setoutTime=\"s\" load=\"L\" trainId=\"t1\" kernel=\"K\" leadKernel=\"true\" blocking=\"1\" \
passenger=\"false\" caboose=\"false\" fred=\"false\" moves=\"3\" date=\"d\" selected=\"false\" \
value=\"1\" rfid=\"r\" />",
    ]);
    assert_eq!(cars.get("A1").expect("car").stock.planned_move.len(), 0);
}

#[test]
fn the_original_of_a_clone_is_in_a_planned_move() {
    let cars = cars();
    let original = cars.get("CN59").expect("car");
    assert_eq!(original.stock.planned_move, ["clone"]);
    assert_eq!(cars.get("CN58").expect("car").stock.planned_move, ["train"]);
}

#[test]
fn a_clone_is_a_stand_in_found_by_the_road_and_the_number_before_its_suffix() {
    let cars = cars();
    let stand_in = cars.stand_ins().first().expect("stand-in");
    assert_eq!(stand_in.road_name.as_deref(), Some("CN"));
    assert_eq!(stand_in.road_number.as_deref(), Some("59-(Clone)0001"));
    assert_eq!(stand_in.original_id.as_deref(), Some("CN59"));
    assert_eq!(stand_in.whereabouts, at("1", "1s3"));
    let original = cars.original_of(stand_in).expect("original");
    assert_eq!(original.stock.id, "CN59");
}

#[test]
fn the_original_is_shown_at_the_place_of_its_clone() {
    let cars = cars();
    let original = cars.get("CN59").expect("car");
    // Its own entry says where a train is taking it; the clone says where it is.
    assert_eq!(original.stock.whereabouts, at("2", "2s2"));
    assert_eq!(cars.effective_whereabouts(original), at("1", "1s3"));
    let plain = cars.get("ATSF12345-7").expect("car");
    assert_eq!(cars.effective_whereabouts(plain), at("1", "1s1"));
}

#[test]
fn a_clone_number_has_a_hyphen_a_clone_marker_and_at_least_four_digits() {
    let cars = read(&[
        "<car roadName=\"ATSF\" roadNumber=\"12345-7\" />",
        "<car roadName=\"ATSF\" roadNumber=\"12345-7-(Clone)0002\" clone=\"true\" locationId=\"5\" />",
        "<car roadName=\"ATSF\" roadNumber=\"9-(Clone)000\" clone=\"true\" />",
        "<car roadName=\"ATSF\" roadNumber=\"9-(Clone)123456\" clone=\"true\" />",
        "<car roadName=\"ATSF\" roadNumber=\"9\" clone=\"true\" />",
    ]);
    let originals: Vec<Option<&str>> = cars
        .stand_ins()
        .iter()
        .map(|s| s.original_id.as_deref())
        .collect();
    // Three digits is not a clone suffix, so the original is not found.
    assert_eq!(originals, [Some("ATSF12345-7"), None, Some("ATSF9"), None]);
    let first = cars.stand_ins().first().expect("stand-in");
    assert_eq!(
        cars.original_of(first).expect("original").stock.id,
        "ATSF12345-7"
    );
    let none = cars.stand_ins().get(1).expect("stand-in");
    assert!(cars.original_of(none).is_none());
    // A clone whose original is not in the file still is not an item.
    assert_eq!(cars.items().len(), 1);
}

#[test]
fn a_file_of_the_wrong_kind_is_refused() {
    let result = Cars::from_document(&doc("<roster-config><cars/></roster-config>"));
    assert!(matches!(result, Err(Error::WrongRoot { .. })), "{result:?}");
    let result = Cars::from_document(&doc(&crate::support::ops("  <roads/>")));
    assert!(matches!(
        result,
        Err(Error::MissingElement { name: "cars", .. })
    ));
}
