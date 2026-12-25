//! Tests for reading the cars that [JMRI](https://www.jmri.org/) saves. See
//! `docs/reference/jmri-inventory-files.md` for the format of the car file.

use jmri_records::{
    Car, Place, RecordFileError, RollingStock, RollingStockList, TrainStatus, read_cars,
};

fn read(cars: &str) -> Result<RollingStockList<Car>, RecordFileError> {
    let file = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<?xml-stylesheet type="text/xsl" href="/xml/XSLT/operations-cars.xsl"?>
<!DOCTYPE operations-config SYSTEM "/xml/DTD/operations-cars.dtd">
<operations-config>
  <roads><road name="ATSF" /></roads>
  <types><type name="Boxcar" /></types>
  <lengths><length value="40" /></lengths>
  <cars>{cars}</cars>
</operations-config>
"#
    );
    read_cars(file.as_bytes())
}

fn keys(list: &[Car]) -> Vec<String> {
    list.iter().map(|car| car.common.key()).collect()
}

fn location_id(common: &RollingStock) -> Option<&str> {
    common
        .place
        .as_ref()
        .map(|place| place.location_id.as_str())
}

fn track_id(common: &RollingStock) -> Option<&str> {
    common.place.as_ref()?.track_id.as_deref()
}

#[test]
fn a_car_has_its_rolling_stock_values_weight_load_and_kernel() {
    let list = read(
        r#"<car id="stale" roadName="ATSF" roadNumber="12345-7" type="Boxcar" length="40"
                color="Red" weight="1.4" weightTons="40" built="5-58" owner="Owner A"
                comment="Box &lt;b&gt;C&lt;/b&gt;" locationId="7" secLocationId="7s1"
                trainId="4" train="Local" destinationId="8" secDestinationId="8s1"
                outOfService="true" load="E" kernel="Grain" moves="3" />"#,
    )
    .unwrap();
    let expected = Car {
        common: RollingStock {
            road_name: "ATSF".to_owned(),
            road_number: "12345-7".to_owned(),
            type_name: "Boxcar".to_owned(),
            length: Some(40),
            color: "Red".to_owned(),
            built: "5-58".to_owned(),
            owner: "Owner A".to_owned(),
            comment: "Box <b>C</b>".to_owned(),
            place: Some(Place {
                location_id: "7".to_owned(),
                track_id: Some("7s1".to_owned()),
            }),
            location_unknown: false,
            out_of_service: true,
        },
        train: TrainStatus {
            train_id: Some("4".to_owned()),
            train_name: "Local".to_owned(),
            destination_id: Some("8".to_owned()),
            destination_track_id: Some("8s1".to_owned()),
        },
        weight: "1.4".to_owned(),
        load: "E".to_owned(),
        kernel: "Grain".to_owned(),
    };
    assert_eq!(list.entries, [expected]);
    assert_eq!(list.duplicates, []);
}

#[test]
fn the_key_is_road_name_and_number_joined_not_the_stored_id() {
    let list = read(r#"<car id="ATSF1" roadName="ATSF" roadNumber="12345-7" />"#).unwrap();
    assert_eq!(keys(&list.entries), ["ATSF12345-7"]);
}

#[test]
fn the_first_of_two_cars_with_the_same_key_is_kept_and_the_other_reported() {
    let list = read(
        r#"<car roadName="CN" roadNumber="W1" color="Red" />
           <car roadName="XYZ" roadNumber="2" />
           <car roadName="CNW" roadNumber="1" color="Green" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["CNW1", "XYZ2"]);
    assert_eq!(list.entries[0].common.road_name, "CN");
    assert_eq!(list.duplicates.len(), 1);
    assert_eq!(list.duplicates[0].common.road_name, "CNW");
}

#[test]
fn a_car_at_a_location_with_no_track_has_no_track_id() {
    let list = read(r#"<car roadName="XYZ" roadNumber="2" locationId="7" />"#).unwrap();
    let common = &list.entries[0].common;
    assert_eq!(location_id(common), Some("7"));
    assert_eq!(track_id(common), None);
}

#[test]
fn an_empty_location_or_track_id_is_none() {
    let list =
        read(r#"<car roadName="XYZ" roadNumber="2" locationId="" secLocationId="" />"#).unwrap();
    let common = &list.entries[0].common;
    assert_eq!(common.place, None);
    assert_eq!(track_id(common), None);
}

#[test]
fn an_empty_train_or_destination_id_is_none() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" trainId="" train="" destinationId=""
                secDestinationId="" />"#,
    )
    .unwrap();
    let train = &list.entries[0].train;
    assert_eq!(train.train_id, None);
    assert_eq!(train.train_name, "");
    assert_eq!(train.destination_id, None);
    assert_eq!(train.destination_track_id, None);
}

#[test]
fn a_car_on_no_train_can_have_a_destination() {
    let list =
        read(r#"<car roadName="XYZ" roadNumber="2" destinationId="8" secDestinationId="8s1" />"#)
            .unwrap();
    let train = &list.entries[0].train;
    assert_eq!(train.train_id, None);
    assert_eq!(train.train_name, "");
    assert_eq!(train.destination_id.as_deref(), Some("8"));
    assert_eq!(train.destination_track_id.as_deref(), Some("8s1"));
}

#[test]
fn a_stored_track_id_is_returned_even_if_it_belongs_to_another_location() {
    let list = read(r#"<car roadName="XYZ" roadNumber="2" locationId="7" secLocationId="8s1" />"#)
        .unwrap();
    let common = &list.entries[0].common;
    assert_eq!(location_id(common), Some("7"));
    assert_eq!(track_id(common), Some("8s1"));
}

#[test]
fn a_missing_or_unreadable_length_is_none() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" />
           <car roadName="XYZ" roadNumber="3" length="forty" />"#,
    )
    .unwrap();
    assert_eq!(list.entries[0].common.length, None);
    assert_eq!(list.entries[1].common.length, None);
}

#[test]
fn loc_unknown_marks_a_car_whose_location_is_not_known() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" locUnknown="true" />
           <car roadName="XYZ" roadNumber="3" />"#,
    )
    .unwrap();
    let unknown = &list.entries[0].common;
    assert!(unknown.location_unknown);
    assert_eq!(unknown.place, None);
    let nowhere = &list.entries[1].common;
    assert!(!nowhere.location_unknown);
    assert_eq!(nowhere.place, None);
}

#[test]
fn a_car_has_the_place_and_load_of_its_lowest_clone() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" locationId="9" secLocationId="9s1" load="L" />
           <car roadName="XYZ" roadNumber="2-(Clone)10" clone="true"
                locationId="8" secLocationId="8s1" load="Coal" />
           <car roadName="XYZ" roadNumber="2-(Clone)9" clone="true"
                locationId="7" secLocationId="7s1" load="E" />
           <car roadName="XYZ" roadNumber="2-(Clone)11" clone="true"
                locationId="6" secLocationId="6s1" load="Sand" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["XYZ2"]);
    assert_eq!(list.duplicates, []);
    let car = &list.entries[0];
    assert_eq!(location_id(&car.common), Some("7"));
    assert_eq!(track_id(&car.common), Some("7s1"));
    assert_eq!(car.load, "E");
}

#[test]
fn a_car_has_the_train_and_destination_of_its_lowest_clone() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" trainId="5" train="Express" destinationId="6"
                secDestinationId="6s1" />
           <car roadName="XYZ" roadNumber="2-(Clone)0002" clone="true" trainId="3"
                train="Freight" destinationId="9" secDestinationId="9s1" />
           <car roadName="XYZ" roadNumber="2-(Clone)0001" clone="true" trainId="4"
                train="Local" destinationId="8" secDestinationId="8s1" />"#,
    )
    .unwrap();
    let train = &list.entries[0].train;
    assert_eq!(train.train_id.as_deref(), Some("4"));
    assert_eq!(train.train_name, "Local");
    assert_eq!(train.destination_id.as_deref(), Some("8"));
    assert_eq!(train.destination_track_id.as_deref(), Some("8s1"));
}

#[test]
fn a_car_whose_clone_has_no_train_or_destination_has_none() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" trainId="5" train="Express" destinationId="6"
                secDestinationId="6s1" />
           <car roadName="XYZ" roadNumber="2-(Clone)0001" clone="true" />"#,
    )
    .unwrap();
    let train = &list.entries[0].train;
    assert_eq!(train.train_id, None);
    assert_eq!(train.train_name, "");
    assert_eq!(train.destination_id, None);
    assert_eq!(train.destination_track_id, None);
}

#[test]
fn the_first_of_two_clones_with_the_same_key_gives_the_place() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" locationId="9" />
           <car roadName="XYZ" roadNumber="2-(Clone)0001" clone="true" locationId="7" />
           <car roadName="XYZ" roadNumber="2-(Clone)0001" clone="true" locationId="8" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["XYZ2"]);
    assert_eq!(list.duplicates, []);
    assert_eq!(location_id(&list.entries[0].common), Some("7"));
}

#[test]
fn a_clone_may_come_before_its_original() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2-(Clone)0001" clone="true" locationId="7" />
           <car roadName="XYZ" roadNumber="2" locationId="9" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["XYZ2"]);
    assert_eq!(location_id(&list.entries[0].common), Some("7"));
}

#[test]
fn a_car_whose_clone_is_between_stops_is_on_no_track() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" locationId="9" secLocationId="9s1" />
           <car roadName="XYZ" roadNumber="2-(Clone)0001" clone="true" locationId="7" />"#,
    )
    .unwrap();
    let common = &list.entries[0].common;
    assert_eq!(location_id(common), Some("7"));
    assert_eq!(track_id(common), None);
}

#[test]
fn a_location_is_unknown_if_the_car_or_its_clone_is_marked() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" locationId="9" locUnknown="true" />
           <car roadName="XYZ" roadNumber="2-(Clone)0001" clone="true" locationId="7" />
           <car roadName="XYZ" roadNumber="3" locationId="9" />
           <car roadName="XYZ" roadNumber="3-(Clone)0002" clone="true" locationId="7"
                locUnknown="true" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["XYZ2", "XYZ3"]);
    assert!(list.entries[0].common.location_unknown);
    assert!(list.entries[1].common.location_unknown);
}

#[test]
fn a_clone_whose_original_is_not_in_the_file_is_left_out() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="2" locationId="9" />
           <car roadName="XYZ" roadNumber="3-(Clone)0001" clone="true" locationId="7" />
           <car roadName="ABC" roadNumber="2-(Clone)0002" clone="true" locationId="7" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["XYZ2"]);
    assert_eq!(list.duplicates, []);
    assert_eq!(location_id(&list.entries[0].common), Some("9"));
}

#[test]
fn a_car_numbered_like_a_clone_is_a_car_unless_marked_as_a_clone() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="7" locationId="9" />
           <car roadName="XYZ" roadNumber="7-(Clone)0001" locationId="7" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["XYZ7", "XYZ7-(Clone)0001"]);
    assert_eq!(location_id(&list.entries[0].common), Some("9"));
}

#[test]
fn a_car_numbered_like_a_clone_can_have_a_clone() {
    let list = read(
        r#"<car roadName="XYZ" roadNumber="7" locationId="8" />
           <car roadName="XYZ" roadNumber="7-(Clone)0001" locationId="9" />
           <car roadName="XYZ" roadNumber="7-(Clone)0001-(Clone)0002" clone="true"
                locationId="7" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["XYZ7", "XYZ7-(Clone)0001"]);
    assert_eq!(location_id(&list.entries[0].common), Some("8"));
    assert_eq!(location_id(&list.entries[1].common), Some("7"));
}

#[test]
fn a_clone_does_not_move_a_car_with_the_same_key_but_another_road_name() {
    let list = read(
        r#"<car roadName="AB" roadNumber="12" locationId="9" />
           <car roadName="A" roadNumber="B12-(Clone)0001" clone="true" locationId="7" />"#,
    )
    .unwrap();
    assert_eq!(keys(&list.entries), ["AB12"]);
    assert_eq!(location_id(&list.entries[0].common), Some("9"));
}

#[test]
fn a_clone_without_a_whole_number_is_left_out() {
    for road_number in ["2-(Clone)", "2-(Clone)two", "2"] {
        let list = read(&format!(
            r#"<car roadName="XYZ" roadNumber="2" locationId="9" />
               <car roadName="XYZ" roadNumber="{road_number}" clone="true" locationId="7" />"#
        ))
        .unwrap();
        assert_eq!(keys(&list.entries), ["XYZ2"], "{road_number}");
        assert_eq!(list.duplicates, [], "{road_number}");
        assert_eq!(location_id(&list.entries[0].common), Some("9"));
    }
}

#[test]
fn a_file_with_no_cars_element_is_an_error() {
    let error = read_cars(b"<operations-config><locations /></operations-config>").unwrap_err();
    assert_eq!(
        error.to_string(),
        "OperationsCarRoster.xml has no cars element"
    );
}

#[test]
fn a_track_id_with_no_location_id_is_dropped() {
    let list = read(r#"<car roadName="XYZ" roadNumber="2" secLocationId="7s1" />"#).unwrap();
    assert_eq!(list.entries[0].common.place, None);
}
