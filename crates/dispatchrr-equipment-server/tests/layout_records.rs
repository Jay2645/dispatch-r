//! These tests turn a made-up layout into records for `dispatchrr-equipment`.

use std::num::NonZeroU8;

use dispatchrr_equipment::{ItemEntry, LabelCodes, Place, TrackType};
use dispatchrr_equipment_server::LayoutRecords;
use jmri_records::{
    Car, Location, Locomotive, RecordFileError, read_cars, read_locations, read_locomotives,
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
fn cars_come_before_locomotives() {
    let records = LayoutRecords {
        locations: &locations().unwrap(),
        cars: &cars(
            r#"<car roadName="PHW" roadNumber="300" locationId="1" secLocationId="1s2"/>
            <car roadName="PHW" roadNumber="200" locationId="2" secLocationId="2s1"
                comment="Label 0042"/>"#,
        )
        .unwrap(),
        locomotives: &locomotives(
            r#"<engine roadName="PHW" roadNumber="10" locationId="1" secLocationId="1s1"
                comment="Runs well"/>"#,
        )
        .unwrap(),
        roster: &[],
    };

    let entry = |location, track, road_number, comment| ItemEntry {
        location: Some(location),
        track: Some(track),
        road_number,
        comment,
    };
    let expected = [
        entry("1", "1s2", "300", ""),
        entry("2", "2s1", "200", "Label 0042"),
        entry("1", "1s1", "10", "Runs well"),
    ];
    assert_eq!(records.item_entries(), expected);
}

#[test]
fn an_item_keeps_only_a_location_and_track_that_exist_together() {
    let cases = [
        ("no location or track", "", "", (None, None)),
        ("no track", "1", "", (Some("1"), None)),
        ("track at another location", "1", "2s1", (Some("1"), None)),
        ("unknown track", "1", "1s9", (Some("1"), None)),
        ("unknown location", "9", "1s1", (None, None)),
        ("track without a location", "", "1s1", (None, None)),
    ];
    let locations = locations().unwrap();

    for (name, location, track, expected) in cases {
        let car = format!(r#"<car locationId="{location}" secLocationId="{track}"/>"#);
        let records = LayoutRecords {
            locations: &locations,
            cars: &cars(&car).unwrap(),
            locomotives: &[],
            roster: &[],
        };
        let items = records.item_entries();
        assert_eq!((items[0].location, items[0].track), expected, "{name}");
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
    let records = LayoutRecords {
        locations: &read_locations(file).unwrap(),
        cars: &[],
        locomotives: &[],
        roster: &[],
    };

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
    assert_eq!(records.places(), expected);
}

// We need at least ten cars and locomotives to suggest where the label codes
// are. This layout has exactly ten: five cars and five locomotives.
#[test]
fn cars_and_locomotives_count_together() {
    let items = |element, numbers: [u8; 5]| {
        let place = r#"roadName="PHW" locationId="1""#;
        numbers
            .map(|number| format!(r#"<{element} {place} roadNumber="{number}-00{number}"/>"#))
            .concat()
    };
    let locations = locations().unwrap();
    let cars = cars(&items("car", [20, 21, 22, 23, 24])).unwrap();
    let locomotives = locomotives(&items("engine", [30, 31, 32, 33, 34])).unwrap();
    let both = LayoutRecords {
        locations: &locations,
        cars: &cars,
        locomotives: &locomotives,
        roster: &[],
    };
    let only_cars = LayoutRecords {
        locomotives: &[],
        ..both
    };

    let four = NonZeroU8::new(4).unwrap();
    let after_number = Some(LabelCodes::AfterRoadNumber(four));
    assert_eq!(both.suggest_codes().label_codes, after_number);
    assert_eq!(only_cars.suggest_codes().label_codes, None);
}
