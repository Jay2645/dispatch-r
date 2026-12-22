//! Each test checks either a rule from "Cars" in
//! `docs/reference/jmri-inventory-files.md` or how a value that cannot be read
//! is handled.

use model_railroad_records::{Car, OperationsFileError, RollingStock, RollingStockList, read_cars};

fn read(cars: &str) -> Result<RollingStockList<Car>, OperationsFileError> {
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

#[test]
fn a_car_has_its_rolling_stock_values_weight_load_and_kernel() {
    let list = read(
        r#"<car id="stale" roadName="ATSF" roadNumber="12345-7" type="Boxcar" length="40"
                color="Red" weight="1.4" weightTons="40" built="5-58" owner="Owner A"
                comment="Box &lt;b&gt;C&lt;/b&gt;" locationId="7" secLocationId="7s1"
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
            location_id: Some("7".to_owned()),
            track_id: Some("7s1".to_owned()),
            location_unknown: false,
            out_of_service: true,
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
    assert_eq!(common.location_id.as_deref(), Some("7"));
    assert_eq!(common.track_id, None);
}

#[test]
fn an_empty_location_or_track_id_is_none() {
    let list =
        read(r#"<car roadName="XYZ" roadNumber="2" locationId="" secLocationId="" />"#).unwrap();
    let common = &list.entries[0].common;
    assert_eq!(common.location_id, None);
    assert_eq!(common.track_id, None);
}

#[test]
fn a_stored_track_id_is_returned_even_if_it_belongs_to_another_location() {
    let list = read(r#"<car roadName="XYZ" roadNumber="2" locationId="7" secLocationId="8s1" />"#)
        .unwrap();
    let common = &list.entries[0].common;
    assert_eq!(common.location_id.as_deref(), Some("7"));
    assert_eq!(common.track_id.as_deref(), Some("8s1"));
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
    assert_eq!(unknown.location_id, None);
    let nowhere = &list.entries[1].common;
    assert!(!nowhere.location_unknown);
    assert_eq!(nowhere.location_id, None);
}

#[test]
fn a_file_with_no_cars_element_is_an_error() {
    let error = read_cars(b"<operations-config><locations /></operations-config>").unwrap_err();
    assert_eq!(
        error.to_string(),
        "the file given as OperationsCarRoster.xml has no cars element, \
         so it is some other Operations file"
    );
}
