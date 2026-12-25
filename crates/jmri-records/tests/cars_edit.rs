//! These tests add cars to a car file. The expected text comes from "Lists of
//! names" and "A new car" in `docs/reference/jmri-inventory-files.md`.

mod car_file;

use car_file::{FILE, car_ids, line};
use jmri_records::{CarEditError, EditError, NewCar, Place, RollingStock, add_cars, read_cars};

/// [JMRI](https://www.jmri.org/) gives HO scale the number 6.
const HO: u32 = 6;

fn tank_car() -> NewCar<'static> {
    NewCar {
        common: RollingStock {
            road_name: "PHW".to_owned(),
            road_number: "9-0081".to_owned(),
            type_name: "Tank Car".to_owned(),
            length: Some(36),
            color: "Silver".to_owned(),
            built: "1957".to_owned(),
            owner: "Kim".to_owned(),
            comment: "Needs a coupler".to_owned(),
            place: Some(Place {
                location_id: "4".to_owned(),
                track_id: Some("4s1".to_owned()),
            }),
            out_of_service: true,
            ..RollingStock::default()
        },
        weight: "2.5",
        caboose: false,
        passenger: false,
    }
}

/// A car with only the values that JMRI always writes.
fn bare_car<'a>(road_name: &'a str, road_number: &'a str) -> NewCar<'a> {
    NewCar {
        common: RollingStock {
            road_name: road_name.to_owned(),
            road_number: road_number.to_owned(),
            type_name: "Boxcar".to_owned(),
            length: Some(40),
            ..RollingStock::default()
        },
        ..NewCar::default()
    }
}

fn added(file: &str, cars: &[NewCar<'_>]) -> Result<String, CarEditError> {
    add_cars(file.as_bytes(), HO, cars)
}

#[test]
fn a_new_car_is_written_as_jmri_writes_it() {
    let file = FILE.replace("empty=\"MT\"", "empty=\"E\"");
    let text = added(&file, &[tank_car()]).unwrap();

    assert_eq!(
        line(&text, "PHW9-0081").unwrap(),
        r#"<car id="PHW9-0081" roadName="PHW" roadNumber="9-0081" type="Tank Car" length="36" color="Silver" weight="2.5" weightTons="50" built="1957" locationId="4" secLocationId="4s1" moves="0" date="" selected="false" owner="Kim" outOfService="true" comment="Needs a coupler" load="E" />"#
    );
}

#[test]
fn a_new_car_with_few_values_gets_only_what_jmri_always_writes() {
    let text = added(FILE, &[bare_car("UP", "8")]).unwrap();

    assert_eq!(
        line(&text, "UP8").unwrap(),
        r#"<car id="UP8" roadName="UP" roadNumber="8" type="Boxcar" length="40" weightTons="0" moves="0" date="" selected="false" load="MT" />"#
    );
}

#[test]
fn a_caboose_or_passenger_car_weighs_nine_tenths_of_its_length() {
    let mut caboose = bare_car("UP", "8");
    caboose.caboose = true;
    caboose.common.length = Some(36);
    let mut coach = bare_car("UP", "9");
    coach.passenger = true;
    coach.weight = "4";

    let text = added(FILE, &[caboose, coach]).unwrap();

    assert!(line(&text, "UP8").unwrap().contains(r#"weightTons="32""#));
    assert!(
        line(&text, "UP8")
            .unwrap()
            .ends_with(r#"caboose="true" load="MT" />"#)
    );
    assert!(line(&text, "UP9").unwrap().contains(r#"weightTons="36""#));
    assert!(
        line(&text, "UP9")
            .unwrap()
            .ends_with(r#"passenger="true" load="MT" />"#)
    );
}

#[test]
fn the_weight_in_tons_follows_the_scale_and_drops_the_fraction() {
    let factors = [130, 80, 36, 20, 20, 20, 16, 14, 8, 5, 2, 2];

    for (scale, factor) in (1..).zip(factors) {
        let mut car = bare_car("UP", "8");
        car.weight = "1.3";
        let text = add_cars(FILE.as_bytes(), scale, &[car]).unwrap();
        let tons = format!("weightTons=\"{}\"", 13 * factor / 10);

        assert!(line(&text, "UP8").unwrap().contains(&tons), "scale {scale}");
    }
}

#[test]
fn an_unknown_scale_leaves_out_the_weight_in_tons() {
    for scale in [0, 13] {
        let mut car = bare_car("UP", "8");
        car.weight = "2";
        let text = add_cars(FILE.as_bytes(), scale, &[car]).unwrap();

        assert!(
            !line(&text, "UP8").unwrap().contains("weightTons"),
            "scale {scale}"
        );
    }
}

#[test]
fn new_cars_go_where_their_ids_sort() {
    let text = added(
        FILE,
        &[
            bare_car("ZZ", "1"),
            bare_car("UP", "10"),
            bare_car("CN", "5"),
            bare_car("ATSF", "3"),
            bare_car("YY", "1"),
        ],
    )
    .unwrap();

    assert_eq!(
        car_ids(&text),
        [
            "ATSF1", "ATSF2", "ATSF3", "CN5", "UP10", "UP7", "YY1", "ZZ1"
        ]
    );
}

#[test]
fn new_names_go_into_their_lists_in_order_and_only_once() {
    let mut first = tank_car();
    first.common.road_name = "CN".to_owned();
    first.common.length = Some(50);
    let mut second = tank_car();
    second.common.road_name = "CN".to_owned();
    second.common.road_number = "2".to_owned();
    second.common.length = Some(50);

    let text = added(FILE, &[first, second]).unwrap();

    assert!(text.contains(concat!(
        "    <road name=\"ATSF\" />\n",
        "    <road name=\"CN\" />\n",
        "    <road name=\"UP\" />\n  </roads>"
    )));
    assert!(text.contains("<type name=\"Boxcar\" />\n    <type name=\"Tank Car\" />\n  </types>"));
    assert!(text.contains("<colors>\n    <color name=\"Silver\" />\n  </colors>"));
    // Lengths sort as numbers. For example, 50 goes before 100.
    assert!(text.contains(concat!(
        "<length value=\"40\" />\n",
        "    <length value=\"50\" />\n",
        "    <length value=\"100\" />"
    )));
    assert!(text.contains("<owner name=\"Kim\" />\n    <owner name=\"Sam\" />"));
}

#[test]
fn a_file_without_a_list_is_refused() {
    for list in ["roads", "types", "colors", "lengths", "owners", "cars"] {
        let file = FILE
            .replace(&format!("<{list}"), "<other")
            .replace(&format!("</{list}>"), "</other>");
        let result = add_cars(file.as_bytes(), HO, &[tank_car()]);

        let Err(CarEditError::File(error)) = result else {
            panic!("{list} was not refused");
        };
        assert!(
            error.to_string().starts_with("OperationsCarRoster.xml"),
            "{list}"
        );
    }
}

#[test]
fn a_file_with_no_default_load_is_refused() {
    let file = FILE.replace("<defaults empty=\"MT\" load=\"L\" />", "");
    let result = added(&file, &[bare_car("UP", "8")]);

    assert!(matches!(result, Err(CarEditError::File(_))));
}

#[test]
fn a_car_with_no_owner_puts_the_empty_name_in_the_list_of_owners() {
    let text = added(FILE, &[bare_car("UP", "8")]).unwrap();

    assert!(text.contains("<owner name=\"\" />\n    <owner name=\"Sam\" />"));
}

#[test]
fn a_car_of_no_length_puts_zero_in_the_list_of_lengths() {
    let mut car = bare_car("UP", "8");
    car.common.length = Some(0);
    let text = added(FILE, &[car]).unwrap();

    assert!(text.contains("<length value=\"0\" />\n    <length value=\"40\" />"));
}

#[test]
fn an_id_already_in_use_is_refused() {
    // Road `ATS` with number `F1` gets the same `id` as road `ATSF` with number
    // `1`.
    let taken = [bare_car("ATS", "F1")];
    let twice = [bare_car("AT", "SF1"), bare_car("ATSF", "1")];

    for cars in [&taken[..], &twice[..]] {
        let result = add_cars(FILE.as_bytes(), HO, cars);

        assert!(matches!(result, Err(CarEditError::IdInUse(id)) if id == "ATSF1"));
    }
}

#[test]
fn a_character_that_xml_does_not_allow_is_refused() {
    let mut car = bare_car("UP", "8");
    car.common.comment = "\u{1}".to_owned();
    let result = add_cars(FILE.as_bytes(), HO, &[car]);

    assert!(matches!(
        result,
        Err(CarEditError::Edit(EditError::NotXml(_)))
    ));
}

#[test]
fn adding_no_cars_leaves_a_saved_file_as_it_was() {
    let file = include_bytes!("layouts/sample.jmri/operations/OperationsCarRoster.xml");

    assert_eq!(add_cars(file, HO, &[]).unwrap().as_bytes(), file);
}

#[test]
fn an_out_of_date_id_in_the_file_does_not_decide_where_a_car_goes() {
    let file = FILE.replace("car id=\"UP7\"", "car id=\"AA1\"");
    let text = added(&file, &[bare_car("CN", "5")]).unwrap();

    assert_eq!(car_ids(&text), ["ATSF1", "ATSF2", "CN5", "AA1"]);
}

#[test]
fn each_error_says_what_is_wrong() {
    let twice = added(FILE, &[bare_car("ATSF", "1")]).unwrap_err();
    let no_file = added("", &[]).unwrap_err();
    let mut car = bare_car("UP", "8");
    car.common.comment = "\u{1}".to_owned();
    let bad_text = added(FILE, &[car]).unwrap_err();

    assert_eq!(
        twice.to_string(),
        "another car already has the ID \"ATSF1\""
    );
    assert!(no_file.to_string().starts_with("OperationsCarRoster.xml"));
    assert!(bad_text.to_string().contains("not well-formed XML"));
    let mut car = bare_car("UP", "8");
    car.weight = "two";
    let bad_weight = added(FILE, &[car]).unwrap_err();
    assert_eq!(bad_weight.to_string(), "\"two\" is not a weight");
}

#[test]
fn a_weight_that_is_not_a_plain_number_is_refused() {
    for weight in ["two", "NaN", "inf", "-2", "1e3", "1.2.3", "."] {
        let mut car = bare_car("UP", "8");
        car.weight = weight;
        let result = added(FILE, &[car]);

        assert!(
            matches!(result, Err(CarEditError::BadWeight(refused)) if refused == weight),
            "{weight}"
        );
    }
}

#[test]
fn a_new_car_can_be_read_back_from_each_sample_file() {
    for file in [
        &include_bytes!("layouts/sample.jmri/operations/OperationsCarRoster.xml")[..],
        include_bytes!("layouts/sample_train.jmri/operations/OperationsCarRoster.xml"),
        include_bytes!("layouts/techline.jmri/operations/OperationsCarRoster.xml"),
        include_bytes!("layouts/mega.jmri/operations/OperationsCarRoster.xml"),
    ] {
        let text = add_cars(file, HO, &[tank_car()]).unwrap();
        let cars = read_cars(text.as_bytes()).unwrap();
        let car = cars
            .entries
            .iter()
            .find(|car| car.common.key() == "PHW9-0081")
            .unwrap();

        assert_eq!(car.common.type_name, "Tank Car");
        assert_eq!(car.common.owner, "Kim");
        assert_eq!(
            car.common
                .place
                .as_ref()
                .and_then(|place| place.track_id.as_deref()),
            Some("4s1")
        );
        assert_eq!(car.weight, "2.5");
    }
}

#[test]
fn a_new_car_with_an_unknown_location_is_marked() {
    let mut car = bare_car("UP", "8");
    car.common.location_unknown = true;

    let text = added(FILE, &[car]).unwrap();

    assert!(line(&text, "UP8").unwrap().contains(r#"locUnknown="true""#));
}

#[test]
fn a_new_car_with_no_length_is_saved_with_the_length_0() {
    let mut car = bare_car("UP", "8");
    car.common.length = None;

    let text = added(FILE, &[car]).unwrap();

    let read = read_cars(text.as_bytes()).unwrap();
    let saved = read.entries.iter().find(|car| car.common.key() == "UP8");
    assert_eq!(saved.unwrap().common.length, Some(0));
}
