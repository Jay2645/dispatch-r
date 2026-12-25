//! These tests change cars in a car file. The expected text comes from "Lists
//! of names" and "A changed car or locomotive" in
//! `docs/reference/jmri-inventory-files.md`.

mod car_file;

use car_file::{FILE, car_ids, line};
use jmri_records::{CarChange, CarDetails, CarEditError, EditError, Place, change_cars, read_cars};

/// Reads a car's values from the file. If the file does not have the car, the
/// result is `None`.
fn read(file: &str, key: &str) -> Option<CarDetails> {
    let list = read_cars(file.as_bytes()).ok()?;
    let found = list.entries.iter().find(|car| car.common.key() == key);
    found.map(CarDetails::from)
}

/// Runs `edit` on a copy of `before`. Then changes the car from `before` to the
/// values that result.
fn changed_from(
    file: &str,
    before: &CarDetails,
    edit: impl FnOnce(&mut CarDetails),
) -> Result<String, CarEditError> {
    let mut after = before.clone();
    edit(&mut after);
    let change = CarChange {
        before,
        after: &after,
    };
    change_cars(file.as_bytes(), &[change])
}

fn changed_in(
    file: &str,
    key: &str,
    edit: impl FnOnce(&mut CarDetails),
) -> Result<String, CarEditError> {
    let missing = || CarEditError::NoSuchCar(key.to_owned());
    changed_from(file, &read(file, key).ok_or_else(missing)?, edit)
}

fn changed(key: &str, edit: impl FnOnce(&mut CarDetails)) -> Result<String, CarEditError> {
    changed_in(FILE, key, edit)
}

fn place(location: &str, track: Option<&str>) -> Place {
    Place {
        location_id: location.to_owned(),
        track_id: track.map(str::to_owned),
    }
}

#[test]
fn a_new_road_number_changes_the_id() {
    let text = changed("UP7", |car| car.common.road_number = String::from("7-A")).unwrap();

    assert_eq!(
        text,
        FILE.replace(
            r#"id="UP7" roadName="UP" roadNumber="7""#,
            r#"id="UP7-A" roadName="UP" roadNumber="7-A""#
        )
    );
}

#[test]
fn moving_a_car_changes_only_where_it_is() {
    let text = changed("ATSF2", |car| car.common.place = Some(place("2", None))).unwrap();

    assert_eq!(
        text,
        FILE.replace(
            r#"locationId="1" secLocationId="1s1" locUnknown="true""#,
            r#"locationId="2" locUnknown="true""#
        )
    );
}

#[test]
fn a_cleared_value_leaves_the_entry() {
    let atsf = read(FILE, "ATSF2").unwrap();
    let mut moved = atsf.clone();
    moved.common.place = None;
    moved.common.comment = String::new();
    let mut up = read(FILE, "UP7").unwrap();
    up.common.out_of_service = true;
    let mut back = up.clone();
    back.common.out_of_service = false;
    let changes = [
        CarChange {
            before: &atsf,
            after: &moved,
        },
        CarChange {
            before: &up,
            after: &back,
        },
    ];
    let text = change_cars(FILE.as_bytes(), &changes).unwrap();

    assert_eq!(
        line(&text, "ATSF2").unwrap(),
        r#"<car id="ATSF2" roadName="ATSF" roadNumber="2" type="Boxcar" length="40" locUnknown="true" kernel="Pair" load="MT" />"#
    );
    assert!(!line(&text, "UP7").unwrap().contains("outOfService"));
}

#[test]
fn each_changed_value_is_written_to_its_attribute() {
    let text = changed("UP7", |car| {
        car.common.road_name = String::from("CN");
        car.common.type_name = String::from("Hopper");
        car.common.length = Some(55);
        car.common.color = String::from("Red");
        car.weight = String::from("3");
        car.common.built = String::from("1970");
        car.common.owner = String::from("Kim");
        car.common.comment = String::from("New");
        car.common.out_of_service = true;
    })
    .unwrap();
    let car = line(&text, "CN7").unwrap();

    for written in [
        r#"roadName="CN""#,
        r#"type="Hopper""#,
        r#"length="55""#,
        r#"color="Red""#,
        r#"weight="3""#,
        r#"built="1970""#,
        r#"owner="Kim""#,
        r#"comment="New""#,
        r#"outOfService="true""#,
    ] {
        assert!(car.contains(written), "{written}");
    }

    for added in [
        r#"<road name="CN" />"#,
        r#"<type name="Hopper" />"#,
        r#"<length value="55" />"#,
        r#"<color name="Red" />"#,
        r#"<owner name="Kim" />"#,
    ] {
        assert!(text.contains(added), "{added}");
    }
}

#[test]
fn a_car_that_is_not_in_the_file_is_refused() {
    let mut before = CarDetails::default();
    before.common.road_name = String::from("UP");
    before.common.road_number = String::from("9");
    let result = changed_from(FILE, &before, |_| {});

    assert!(matches!(result, Err(CarEditError::NoSuchCar(key)) if key == "UP9"));
}

#[test]
fn two_changes_to_one_car_are_refused() {
    let details = read(FILE, "UP7").unwrap();
    let change = CarChange {
        before: &details,
        after: &details,
    };
    let result = change_cars(FILE.as_bytes(), &[change, change]);

    assert!(matches!(
        result,
        Err(CarEditError::Edit(EditError::Overlap))
    ));
}

#[test]
fn a_new_id_that_is_taken_is_refused() {
    let result = changed("UP7", |car| {
        car.common.road_name = String::from("ATSF");
        car.common.road_number = String::from("1");
    });

    assert!(matches!(result, Err(CarEditError::IdInUse(id)) if id == "ATSF1"));
}

#[test]
fn an_id_is_free_again_after_its_car_is_renamed() {
    let atsf = read(FILE, "ATSF2").unwrap();
    let mut renumbered = atsf.clone();
    renumbered.common.road_number = String::from("9");
    let up = read(FILE, "UP7").unwrap();
    let mut renamed = up.clone();
    renamed.common.road_name = String::from("ATSF");
    renamed.common.road_number = String::from("2");
    let changes = [
        CarChange {
            before: &atsf,
            after: &renumbered,
        },
        CarChange {
            before: &up,
            after: &renamed,
        },
    ];
    let text = change_cars(FILE.as_bytes(), &changes).unwrap();

    assert_eq!(car_ids(&text), ["ATSF1", "ATSF2", "ATSF9"]);
}

#[test]
fn a_new_weight_that_is_not_a_number_is_refused() {
    let result = changed("UP7", |car| car.weight = String::from("-2"));

    assert!(matches!(result, Err(CarEditError::BadWeight(_))));
}

#[test]
fn no_owner_and_no_color_are_taken_off_the_car() {
    let mut before = read(FILE, "UP7").unwrap();
    before.common.owner = String::from("Lee");
    before.common.color = String::from("Red");
    let text = changed_from(FILE, &before, |car| {
        car.common.owner = String::new();
        car.common.color = String::new();
    })
    .unwrap();

    assert!(!line(&text, "UP7").unwrap().contains("owner"));
    assert!(text.contains("<owner name=\"\" />\n    <owner name=\"Sam\" />"));
    assert!(text.contains("<colors />"));
}

#[test]
fn a_new_road_number_moves_the_car_to_its_place_in_the_order() {
    let text = changed("ATSF1", |car| car.common.road_number = String::from("3")).unwrap();

    assert_eq!(car_ids(&text), ["ATSF2", "ATSF3", "UP7"]);
}

#[test]
fn a_value_that_a_car_did_not_have_goes_where_jmri_writes_it() {
    let text = changed("ATSF2", |car| {
        car.common.color = String::from("Red");
        car.common.built = String::from("1950");
    })
    .unwrap();

    assert_eq!(
        line(&text, "ATSF2").unwrap().trim(),
        r#"<car id="ATSF2" roadName="ATSF" roadNumber="2" type="Boxcar" length="40" color="Red" built="1950" locationId="1" secLocationId="1s1" locUnknown="true" comment="Old" kernel="Pair" load="MT" />"#
    );
}

#[test]
fn the_mark_of_an_unknown_location_is_changed_only_when_asked() {
    let text = changed("ATSF2", |car| car.common.location_unknown = false).unwrap();

    assert!(!line(&text, "ATSF2").unwrap().contains("locUnknown"));
}

// [JMRI](https://www.jmri.org/) keeps the first of two entries with one ID, so
// that entry has to stay first.
#[test]
fn the_first_of_two_cars_with_one_id_stays_first() {
    let file = FILE.replace(
        r#"<car id="UP7""#,
        r#"<car id="UP7" roadName="UP" roadNumber="7" comment="First" />
    <car id="UP7""#,
    );
    let text = changed_in(&file, "UP7", |car| car.common.built = String::from("1950")).unwrap();

    assert!(line(&text, "UP7").unwrap().contains("First"));
}

#[test]
fn a_car_with_something_inside_it_is_refused() {
    for inside in ["<extra />", "<!-- note -->"] {
        let car = format!(r#"<car id="UP8" roadName="UP" roadNumber="8">{inside}</car>"#);
        let file = FILE.replace(r#"<car id="UP7""#, &format!("{car}\n    <car id=\"UP7\""));
        let result = changed_in(&file, "UP8", |car| car.common.built = String::from("1"));

        assert!(matches!(result, Err(CarEditError::HasChildren(key)) if key == "UP8"));
    }
}

// The expected number comes from "How JMRI lays out the Operations files".
#[test]
fn an_emoji_in_a_value_that_was_not_changed_stays_a_number() {
    let file = FILE.replace(r#"comment="Old""#, r#"comment="&#x1f682;""#);
    let text = changed_in(&file, "ATSF2", |car| {
        car.common.built = String::from("1950");
    })
    .unwrap();

    assert!(
        line(&text, "ATSF2")
            .unwrap()
            .contains(r#"comment="&#x1f682;""#)
    );
}

#[test]
fn a_new_weight_in_tons_is_written() {
    let text = changed("UP7", |car| car.weight_tons = Some(75)).unwrap();

    assert!(line(&text, "UP7").unwrap().contains(r#"weightTons="75""#));
}

#[test]
fn a_clone_is_not_changed() {
    let file = FILE.replace(
        r#"<car id="UP7""#,
        r#"<car id="UP7" roadName="UP" roadNumber="7" clone="true" />
    <car id="UP7""#,
    );
    let text = changed_in(&file, "UP7", |car| car.common.built = String::from("1950")).unwrap();

    assert!(text.contains(r#"<car id="UP7" roadName="UP" roadNumber="7" clone="true" />"#));
}

#[test]
fn a_value_that_the_person_did_not_change_keeps_what_the_file_has() {
    let mut before = read(FILE, "ATSF2").unwrap();
    before.common.comment = String::from("Seen earlier");
    let text = changed_from(FILE, &before, |car| {
        car.common.built = String::from("1950");
    })
    .unwrap();

    assert!(line(&text, "ATSF2").unwrap().contains(r#"comment="Old""#));
}

#[test]
fn a_move_writes_the_track_even_if_its_id_is_the_same() {
    let mut before = read(FILE, "ATSF2").unwrap();
    before.common.place = Some(place("3", Some("9s9")));
    let text = changed_from(FILE, &before, |car| {
        car.common.place = Some(place("2", Some("9s9")));
    })
    .unwrap();

    let car = line(&text, "ATSF2").unwrap();
    assert!(car.contains(r#"locationId="2" secLocationId="9s9""#));
}

#[test]
fn a_cleared_length_is_written_as_0() {
    let text = changed("ATSF2", |car| car.common.length = None).unwrap();

    assert!(line(&text, "ATSF2").unwrap().contains(r#"length="0""#));
}

#[test]
fn a_cleared_type_stays_on_the_car() {
    let text = changed("UP7", |car| car.common.type_name.clear()).unwrap();

    assert!(line(&text, "UP7").unwrap().contains(r#"type="""#));
}

#[test]
fn a_car_that_the_person_did_not_move_stays_where_the_file_has_it() {
    let mut before = read(FILE, "ATSF2").unwrap();
    before.common.place = Some(place("3", None));
    let text = changed_from(FILE, &before, |car| {
        car.common.built = String::from("1950");
    })
    .unwrap();

    let car = line(&text, "ATSF2").unwrap();
    assert!(car.contains(r#"locationId="1" secLocationId="1s1""#));
}
