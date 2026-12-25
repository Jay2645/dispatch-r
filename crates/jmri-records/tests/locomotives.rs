//! Tests for reading the locomotives that [JMRI](https://www.jmri.org/) saves.
//! See `docs/reference/jmri-inventory-files.md` for the format of the
//! locomotive file.

use jmri_records::{
    Locomotive, Place, RecordFileError, RollingStock, RollingStockList, TrainStatus,
    read_locomotives,
};

fn read(engines: &str) -> Result<RollingStockList<Locomotive>, RecordFileError> {
    let file = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<?xml-stylesheet type="text/xsl" href="/xml/XSLT/operations-engines.xsl"?>
<!DOCTYPE operations-config SYSTEM "/xml/DTD/operations-engines.dtd">
<operations-config>
  <models><model name="GP7" /></models>
  <types><type name="Diesel" /></types>
  <lengths><length value="56" /></lengths>
  <newConsists><consist name="Consist A" /></newConsists>
  <engines>{engines}</engines>
</operations-config>
"#
    );
    read_locomotives(file.as_bytes())
}

#[test]
fn a_locomotive_has_its_rolling_stock_values_model_values_and_consist() {
    let list = read(
        r#"<engine id="stale" roadName="ATSF" roadNumber="2650" model="GP7" type="Diesel"
                length="56" weightTons="125" hp="1500" bUnit="false" color="Blue"
                built="1953" owner="Owner A" comment="Engine &lt;i&gt;A&lt;/i&gt;"
                locationId="3" secLocationId="3s2" outOfService="true"
                trainId="6" train="Express" destinationId="5" secDestinationId="5s4"
                consist="Consist A" leadConsist="true" />"#,
    )
    .unwrap();
    let expected = Locomotive {
        common: RollingStock {
            road_name: "ATSF".to_owned(),
            road_number: "2650".to_owned(),
            type_name: "Diesel".to_owned(),
            length: Some(56),
            color: "Blue".to_owned(),
            built: "1953".to_owned(),
            owner: "Owner A".to_owned(),
            comment: "Engine <i>A</i>".to_owned(),
            place: Some(Place {
                location_id: "3".to_owned(),
                track_id: Some("3s2".to_owned()),
            }),
            location_unknown: false,
            out_of_service: true,
        },
        train: TrainStatus {
            train_id: Some("6".to_owned()),
            train_name: "Express".to_owned(),
            destination_id: Some("5".to_owned()),
            destination_track_id: Some("5s4".to_owned()),
        },
        model: "GP7".to_owned(),
        horsepower: Some("1500".to_owned()),
        weight_tons: Some("125".to_owned()),
        b_unit: false,
        consist: "Consist A".to_owned(),
        leads_consist: true,
    };
    assert_eq!(list.entries, [expected]);
    assert_eq!(list.duplicates, []);
}

#[test]
fn the_first_of_two_locomotives_with_the_same_key_is_kept_and_the_other_reported() {
    let list = read(
        r#"<engine roadName="CN" roadNumber="W1" color="Red" />
           <engine roadName="CNW" roadNumber="1" color="Green" />"#,
    )
    .unwrap();
    assert_eq!(list.entries.len(), 1);
    assert_eq!(list.entries[0].common.road_name, "CN");
    assert_eq!(list.duplicates.len(), 1);
    assert_eq!(list.duplicates[0].common.road_name, "CNW");
}

#[test]
fn the_last_value_the_file_gives_for_a_model_applies_to_all_its_locomotives() {
    let list = read(
        r#"<engine roadName="XYZ" roadNumber="1" model="GP7" type="Diesel" length="56"
                hp="1500" weightTons="125" bUnit="false" />
           <engine roadName="XYZ" roadNumber="2" model="F7" type="Diesel" length="50" />
           <engine roadName="XYZ" roadNumber="3" model="GP7" type="Steam" length="60"
                hp="1750" weightTons="130" bUnit="true" />
           <engine roadName="XYZ" roadNumber="4" model="GP7" type="" />"#,
    )
    .unwrap();

    for gp7 in [&list.entries[0], &list.entries[2], &list.entries[3]] {
        assert_eq!(gp7.common.type_name, "");
        assert_eq!(gp7.common.length, Some(60));
        assert_eq!(gp7.horsepower.as_deref(), Some("1750"));
        assert_eq!(gp7.weight_tons.as_deref(), Some("130"));
        assert!(gp7.b_unit);
    }

    assert_eq!(list.entries[1].common.length, Some(50));
}

#[test]
fn an_empty_value_replaces_the_models_value() {
    let list = read(
        r#"<engine roadName="XYZ" roadNumber="1" model="GP7" type="Diesel" length="56"
                hp="1500" weightTons="125" bUnit="true" />
           <engine roadName="XYZ" roadNumber="2" model="GP7" type="" length=""
                hp="" weightTons="" bUnit="" />"#,
    )
    .unwrap();
    assert_eq!(list.entries.len(), 2);

    for gp7 in &list.entries {
        assert_eq!(gp7.common.type_name, "");
        assert_eq!(gp7.common.length, None);
        assert_eq!(gp7.horsepower.as_deref(), Some(""));
        assert_eq!(gp7.weight_tons.as_deref(), Some(""));
        assert!(!gp7.b_unit);
    }
}

#[test]
fn a_value_left_out_does_not_replace_the_models_value() {
    let list = read(
        r#"<engine roadName="XYZ" roadNumber="1" model="GP7" type="Diesel" length="56"
                hp="1500" weightTons="125" bUnit="true" />
           <engine roadName="XYZ" roadNumber="2" model="GP7" />"#,
    )
    .unwrap();
    assert_eq!(list.entries.len(), 2);

    for gp7 in &list.entries {
        assert_eq!(gp7.common.type_name, "Diesel");
        assert_eq!(gp7.common.length, Some(56));
        assert_eq!(gp7.horsepower.as_deref(), Some("1500"));
        assert_eq!(gp7.weight_tons.as_deref(), Some("125"));
        assert!(gp7.b_unit);
    }
}

#[test]
fn a_locomotive_left_out_as_a_duplicate_still_gives_its_values_to_its_model() {
    let list = read(
        r#"<engine roadName="XYZ" roadNumber="1" model="GP7" hp="1500" />
           <engine roadName="XYZ" roadNumber="1" model="GP7" hp="1750" />"#,
    )
    .unwrap();
    assert_eq!(list.entries[0].horsepower.as_deref(), Some("1750"));
}

#[test]
fn a_clone_still_gives_its_values_to_its_model() {
    let list = read(
        r#"<engine roadName="XYZ" roadNumber="1" model="GP7" hp="1500" />
           <engine roadName="XYZ" roadNumber="1-(Clone)0001" clone="true" model="GP7"
                hp="1750" />"#,
    )
    .unwrap();
    assert_eq!(list.entries.len(), 1);
    assert_eq!(list.entries[0].horsepower.as_deref(), Some("1750"));
}

#[test]
fn a_locomotive_with_no_model_keeps_its_type_and_length_but_has_no_other_model_values() {
    let list = read(
        r#"<engine roadName="XYZ" roadNumber="1" model="" type="Steam" length="60"
                hp="1750" weightTons="130" bUnit="true" />
           <engine roadName="XYZ" roadNumber="2" type="Diesel" length="56" />"#,
    )
    .unwrap();
    let first = &list.entries[0];
    assert_eq!(first.common.type_name, "Steam");
    assert_eq!(first.common.length, Some(60));
    assert_eq!(first.horsepower, None);
    assert_eq!(first.weight_tons, None);
    assert!(!first.b_unit);
    assert_eq!(list.entries[1].common.type_name, "Diesel");
    assert_eq!(list.entries[1].common.length, Some(56));
}

#[test]
fn a_file_with_no_engines_element_is_an_error() {
    let error = read_locomotives(b"<operations-config><cars /></operations-config>").unwrap_err();
    assert_eq!(
        error.to_string(),
        "OperationsEngineRoster.xml has no engines element"
    );
}
