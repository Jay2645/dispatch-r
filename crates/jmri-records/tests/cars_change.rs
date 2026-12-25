//! These tests change cars in a car file. The expected text comes from "Lists
//! of names" and "A changed car or locomotive" in
//! `docs/reference/jmri-inventory-files.md`.

mod car_file;

use car_file::{FILE, car_ids, line};
use jmri_records::{CarChange, CarEditError, CarValue, EditError, Place, change_cars};

fn changed(key: &str, values: &[CarValue<'_>]) -> Result<String, CarEditError> {
    change_cars(FILE.as_bytes(), &[CarChange { key, values }])
}

#[test]
fn a_new_road_number_changes_the_id() {
    let text = changed("UP7", &[CarValue::RoadNumber("7-A")]).unwrap();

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
    let text = changed(
        "ATSF2",
        &[CarValue::Place(Some(&Place {
            location_id: "2".to_owned(),
            track_id: None,
        }))],
    )
    .unwrap();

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
    let changes = [
        CarChange {
            key: "ATSF2",
            values: &[CarValue::Place(None), CarValue::Comment("")],
        },
        CarChange {
            key: "UP7",
            values: &[CarValue::OutOfService(false)],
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
    let text = changed(
        "UP7",
        &[
            CarValue::RoadName("CN"),
            CarValue::Type("Hopper"),
            CarValue::Length(55),
            CarValue::Color("Red"),
            CarValue::Weight("3"),
            CarValue::Built("1970"),
            CarValue::Owner("Kim"),
            CarValue::Comment("New"),
            CarValue::OutOfService(true),
        ],
    )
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
    let change = CarChange {
        key: "UP9",
        values: &[],
    };
    let result = change_cars(FILE.as_bytes(), &[change]);

    assert!(matches!(result, Err(CarEditError::NoSuchCar(key)) if key == "UP9"));
}

#[test]
fn setting_one_value_twice_is_refused() {
    let change = CarChange {
        key: "UP7",
        values: &[CarValue::Built("1"), CarValue::Built("2")],
    };
    let result = change_cars(FILE.as_bytes(), &[change]);

    assert!(matches!(
        result,
        Err(CarEditError::Edit(EditError::Overlap))
    ));
}

#[test]
fn a_new_id_that_is_taken_is_refused() {
    let change = CarChange {
        key: "UP7",
        values: &[CarValue::RoadName("ATSF"), CarValue::RoadNumber("1")],
    };
    let result = change_cars(FILE.as_bytes(), &[change]);

    assert!(matches!(result, Err(CarEditError::IdInUse(id)) if id == "ATSF1"));
}

#[test]
fn an_id_is_free_again_after_its_car_is_renamed() {
    let changes = [
        CarChange {
            key: "ATSF2",
            values: &[CarValue::RoadNumber("9")],
        },
        CarChange {
            key: "UP7",
            values: &[CarValue::RoadName("ATSF"), CarValue::RoadNumber("2")],
        },
    ];
    let text = change_cars(FILE.as_bytes(), &changes).unwrap();

    assert_eq!(car_ids(&text), ["ATSF1", "ATSF2", "ATSF9"]);
}

#[test]
fn a_new_weight_that_is_not_a_number_is_refused() {
    let change = CarChange {
        key: "UP7",
        values: &[CarValue::Weight("-2")],
    };
    let result = change_cars(FILE.as_bytes(), &[change]);

    assert!(matches!(result, Err(CarEditError::BadWeight(_))));
}

#[test]
fn no_owner_and_no_color_are_taken_off_the_car() {
    let text = changed("UP7", &[CarValue::Owner(""), CarValue::Color("")]).unwrap();

    assert!(!line(&text, "UP7").unwrap().contains("owner"));
    assert!(text.contains("<owner name=\"\" />\n    <owner name=\"Sam\" />"));
    assert!(text.contains("<colors />"));
}

#[test]
fn a_new_road_number_moves_the_car_to_its_place_in_the_order() {
    let text = changed("ATSF1", &[CarValue::RoadNumber("3")]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF2", "ATSF3", "UP7"]);
}

#[test]
fn a_value_that_a_car_did_not_have_goes_where_jmri_writes_it() {
    let values = [CarValue::Color("Red"), CarValue::Built("1950")];
    let text = changed("ATSF2", &values).unwrap();

    assert_eq!(
        line(&text, "ATSF2").unwrap().trim(),
        r#"<car id="ATSF2" roadName="ATSF" roadNumber="2" type="Boxcar" length="40" color="Red" built="1950" locationId="1" secLocationId="1s1" locUnknown="true" comment="Old" kernel="Pair" load="MT" />"#
    );
}

#[test]
fn the_mark_of_an_unknown_location_is_changed_only_when_asked() {
    let text = changed("ATSF2", &[CarValue::LocationUnknown(false)]).unwrap();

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
    let change = CarChange {
        key: "UP7",
        values: &[CarValue::Built("1950")],
    };
    let text = change_cars(file.as_bytes(), &[change]).unwrap();

    assert!(line(&text, "UP7").unwrap().contains("First"));
}

#[test]
fn a_car_with_something_inside_it_is_refused() {
    for inside in ["<extra />", "<!-- note -->"] {
        let car = format!(r#"<car id="UP8" roadName="UP" roadNumber="8">{inside}</car>"#);
        let file = FILE.replace(r#"<car id="UP7""#, &format!("{car}\n    <car id=\"UP7\""));
        let change = CarChange {
            key: "UP8",
            values: &[CarValue::Built("1")],
        };
        let result = change_cars(file.as_bytes(), &[change]);

        assert!(matches!(result, Err(CarEditError::HasChildren(key)) if key == "UP8"));
    }
}

// The expected number comes from "How JMRI lays out the Operations files".
#[test]
fn an_emoji_in_a_value_that_was_not_changed_stays_a_number() {
    let file = FILE.replace(r#"comment="Old""#, r#"comment="&#x1f682;""#);
    let change = CarChange {
        key: "ATSF2",
        values: &[CarValue::Built("1950")],
    };
    let text = change_cars(file.as_bytes(), &[change]).unwrap();

    assert!(
        line(&text, "ATSF2")
            .unwrap()
            .contains(r#"comment="&#x1f682;""#)
    );
}

#[test]
fn a_new_weight_in_tons_is_written() {
    let text = changed("UP7", &[CarValue::WeightTons(75)]).unwrap();

    assert!(line(&text, "UP7").unwrap().contains(r#"weightTons="75""#));
}

#[test]
fn a_clone_is_not_changed() {
    let file = FILE.replace(
        r#"<car id="UP7""#,
        r#"<car id="UP7" roadName="UP" roadNumber="7" clone="true" />
    <car id="UP7""#,
    );
    let change = CarChange {
        key: "UP7",
        values: &[CarValue::Built("1950")],
    };
    let text = change_cars(file.as_bytes(), &[change]).unwrap();

    assert!(text.contains(r#"<car id="UP7" roadName="UP" roadNumber="7" clone="true" />"#));
}
