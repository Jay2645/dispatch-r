//! These tests turn a made-up layout into records for `dispatchrr-equipment`.

use dispatchrr_equipment::{DccRecord, EquipmentRecord, ModelDetails, Place, TrackType};
use dispatchrr_jmri_storage::{car_records, dcc_records, locomotive_records, places};
use jmri_records::{
    Car, Location, Locomotive, RecordFileError, read_cars, read_locations, read_locomotives,
    read_roster,
};

const LOCATIONS: &[u8] = br#"<operations-config><locations>
    <location id="1" name="Pine Hollow">
        <track id="1s1" name="Main yard"/>
        <track id="1s2" name="Mill"/>
    </location>
    <location id="2" name="Storage cabinet">
        <track id="2s1" name="Shelf"/>
    </location>
</locations></operations-config>"#;

fn cars(elements: &str) -> Result<Vec<Car>, RecordFileError> {
    let file = format!("<operations-config><cars>{elements}</cars></operations-config>");
    Ok(read_cars(file.as_bytes())?.entries)
}

fn locomotives(elements: &str) -> Result<Vec<Locomotive>, RecordFileError> {
    let file = format!("<operations-config><engines>{elements}</engines></operations-config>");
    Ok(read_locomotives(file.as_bytes())?.entries)
}

fn locations() -> Result<Vec<Location>, RecordFileError> {
    read_locations(LOCATIONS)
}

#[test]
fn every_car_and_locomotive_becomes_a_record() {
    let roster = br#"<roster-config><roster>
        <locomotive id="Old 10" roadName="PHW" roadNumber="10" owner="Club" comment="Runs warm"/>
    </roster></roster-config>"#;
    let locations = locations().unwrap();
    let cars = cars(
        r#"<car roadName="PHW" roadNumber="300-0042" type="Boxcar" color="Red" owner="Sam"
            comment="Runs well" locationId="1" secLocationId="1s2" outOfService="true"/>"#,
    )
    .unwrap();
    let locomotives =
        locomotives(r#"<engine roadName="PHW" roadNumber="10" locationId="2" locUnknown="true"/>"#)
            .unwrap();
    let roster = read_roster(roster).unwrap();

    let car = EquipmentRecord {
        key: "PHW300-0042".to_owned(),
        dcc_key: None,
        place: Some("1s2".to_owned()),
        details: ModelDetails {
            road_name: "PHW".to_owned(),
            full_road_number: "300-0042".to_owned(),
            type_name: "Boxcar".to_owned(),
            location_unknown: false,
            out_of_service: true,
            owner: "Sam".to_owned(),
            color: "Red".to_owned(),
            comment: "Runs well".to_owned(),
        },
    };
    let locomotive = EquipmentRecord {
        key: "PHW10".to_owned(),
        dcc_key: None,
        place: Some("2".to_owned()),
        details: ModelDetails {
            road_name: "PHW".to_owned(),
            full_road_number: "10".to_owned(),
            type_name: String::new(),
            location_unknown: true,
            out_of_service: false,
            owner: String::new(),
            color: String::new(),
            comment: String::new(),
        },
    };
    let dcc = DccRecord {
        key: "Old 10".to_owned(),
        road_name: "PHW".to_owned(),
        road_number: "10".to_owned(),
        owner: "Club".to_owned(),
        comment: "Runs warm".to_owned(),
    };
    assert_eq!(car_records(&cars, Some(&locations)), [car]);
    let records = locomotive_records(&locomotives, Some(&locations));
    assert_eq!(records, [locomotive]);
    assert_eq!(dcc_records(&roster), [dcc]);
}

#[test]
fn an_item_is_on_its_track_only_if_its_location_has_the_track() {
    let cases = [
        ("no location or track", "", "", None),
        ("no track", "1", "", Some("1")),
        ("track at another location", "1", "2s1", Some("1")),
        ("unknown track", "1", "1s9", Some("1")),
        ("unknown location", "9", "1s1", None),
        ("track without a location", "", "1s1", None),
    ];
    let locations = locations().unwrap();

    for (name, location, track, expected) in cases {
        let car = format!(r#"<car locationId="{location}" secLocationId="{track}"/>"#);
        let records = car_records(&cars(&car).unwrap(), Some(&locations));
        assert_eq!(records[0].place.as_deref(), expected, "{name}");
    }
}

// This test passes `None` for the locations. We do that if the locations file
// cannot be read. In [JMRI](https://www.jmri.org/), track `12s1` is at location
// `12`. If a car's location ID is `1` and its track ID is `12s1`, we ignore the
// track. If someone deleted a car's location, the car still keeps it.
#[test]
fn an_item_keeps_its_saved_place_if_the_locations_cannot_be_read() {
    let cases = [
        ("no location or track", "", "", None),
        ("no track", "1", "", Some("1")),
        ("track at another location", "1", "2s1", Some("1")),
        (
            "track at a location with a longer ID",
            "1",
            "12s1",
            Some("1"),
        ),
        ("track of the location", "1", "1s9", Some("1s9")),
        ("deleted location", "9", "9s1", Some("9s1")),
        ("track without a location", "", "1s1", None),
    ];

    for (name, location, track, expected) in cases {
        let car = format!(r#"<car locationId="{location}" secLocationId="{track}"/>"#);
        let records = car_records(&cars(&car).unwrap(), None);
        assert_eq!(records[0].place.as_deref(), expected, "{name}");
    }
}

#[test]
fn a_track_becomes_a_place_inside_its_location() {
    let file = br#"<operations-config><locations>
        <location id="1" name="Pine Hollow">
            <track id="1s1" name="Mill" trackType="Spur"/>
            <track id="1s2" name="Main yard" trackType="Yard"/>
            <track id="1s3" name="Junction" trackType="Interchange"/>
            <track id="1s4" name="Tunnel" trackType="Staging"/>
            <track id="1s5" name="Shelf"/>
        </location>
        <location id="2" name="Cabinet"/>
    </locations></operations-config>"#;
    let locations = read_locations(file).unwrap();

    let place = |key: &str, name: &str, inside: Option<&str>, track_type| Place {
        key: key.to_owned(),
        name: name.to_owned(),
        inside: inside.map(str::to_owned),
        track_type,
    };
    let expected = [
        place("1", "Pine Hollow", None, None),
        place("1s1", "Mill", Some("1"), Some(TrackType::Spur)),
        place("1s2", "Main yard", Some("1"), Some(TrackType::Yard)),
        place("1s3", "Junction", Some("1"), Some(TrackType::Interchange)),
        place("1s4", "Tunnel", Some("1"), Some(TrackType::Staging)),
        place("1s5", "Shelf", Some("1"), None),
        place("2", "Cabinet", None, None),
    ];
    assert_eq!(places(&locations), expected);
}
