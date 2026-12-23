//! These tests list the cars and locomotives of a made-up layout and of our
//! largest sample layout. The rules are in
//! `docs/architecture/0005-inventory.md`.

mod common;

use std::num::NonZeroU8;

use common::sample_file;
use dispatchrr_equipment::{
    CopyForm, EquipmentType, InventoryItem, ItemPlace, LabelCodes, LayoutSettings, NamedPlace,
    PlaceSettings, RoadNumber, Role,
};
use dispatchrr_equipment_server::LayoutRecords;
use model_railroad_records::{RecordFileError, read_cars, read_locations, read_locomotives};

const LOCATIONS: &[u8] = br#"<operations-config><locations>
    <location id="1" name="Pine Hollow"><track id="1s1" name="Main yard"/></location>
    <location id="2" name="Cabinet"><track id="2s1" name="Drawer 3"/></location>
    <location id="3" name="Workshop"><track id="3s1" name="Broken coupler"/></location>
</locations></operations-config>"#;

const CARS: &[u8] = br#"<operations-config><cars>
    <car roadName="PHW" roadNumber="100-0042-1" type="Boxcar" color="Red" owner="Sam"
        comment="Runs well" locationId="1" secLocationId="1s1"/>
    <car roadNumber="200" locationId="2" secLocationId="2s1" outOfService="true"/>
    <car roadNumber="301" locationId="3" secLocationId="3s1"/>
    <car roadNumber="400"/>
</cars></operations-config>"#;

const LOCOMOTIVES: &[u8] = br#"<operations-config><engines>
    <engine roadName="C&amp;E" roadNumber="10-1" type="Diesel" locationId="1" locUnknown="true"/>
</engines></operations-config>"#;

const MADE_UP: [&[u8]; 3] = [LOCATIONS, CARS, LOCOMOTIVES];

fn read(
    [locations, cars, locomotives]: [&[u8]; 3],
    settings: Option<&LayoutSettings>,
) -> Result<Vec<InventoryItem>, RecordFileError> {
    let records = LayoutRecords {
        locations: &read_locations(locations)?,
        cars: &read_cars(cars)?.entries,
        locomotives: &read_locomotives(locomotives)?.entries,
    };
    Ok(records.inventory_items(settings))
}

fn settings(label_codes: LabelCodes, roles: &[(&str, Role)]) -> LayoutSettings {
    let places = roles.iter().map(|&(id, role)| {
        let (role, label_codes) = (Some(role), None);
        (id.to_owned(), PlaceSettings { role, label_codes })
    });
    let (tracks, locations) = places.partition(|(id, _)| id.contains('s'));

    LayoutSettings {
        label_codes,
        copy_form: CopyForm::Plain,
        locations,
        tracks,
    }
}

fn confirmed() -> LayoutSettings {
    let four_digits = NonZeroU8::MIN.saturating_add(3);
    let roles = [
        ("1", Role::Layout),
        ("2", Role::Storage),
        ("3", Role::Shop),
        ("3s1", Role::Fault),
    ];
    settings(LabelCodes::AfterRoadNumber(four_digits), &roles)
}

fn named(id: &str, name: &str) -> NamedPlace {
    NamedPlace {
        id: id.to_owned(),
        name: name.to_owned(),
    }
}

fn place(location: (&str, &str), track: Option<(&str, &str)>) -> ItemPlace {
    ItemPlace {
        location: named(location.0, location.1),
        track: track.map(|(id, name)| named(id, name)),
    }
}

fn boxcar() -> InventoryItem {
    InventoryItem {
        equipment: EquipmentType::Car,
        road_name: "PHW".to_owned(),
        full_road_number: "100-0042-1".to_owned(),
        type_name: "Boxcar".to_owned(),
        road_number: RoadNumber {
            code: Some("0042".to_owned()),
            item_number: Some("1".to_owned()),
            ..RoadNumber::with_base("100")
        },
        label_code: Some("0042".to_owned()),
        needs_label_code: false,
        place: Some(place(("1", "Pine Hollow"), Some(("1s1", "Main yard")))),
        location_unknown: false,
        role: Some(Role::Layout),
        out_of_service: false,
        owner: "Sam".to_owned(),
        color: "Red".to_owned(),
        comment: "Runs well".to_owned(),
    }
}

#[test]
fn an_item_has_the_values_from_jmri_and_the_parts_of_its_road_number() {
    let items = read(MADE_UP, Some(&confirmed())).unwrap();
    assert_eq!(items.len(), 5);
    assert_eq!(items[0], boxcar());

    let locomotive = items.last().unwrap();
    assert_eq!(locomotive.equipment, EquipmentType::Locomotive);
    assert_eq!(locomotive.type_name, "Diesel");
    assert!(locomotive.needs_label_code);
    assert_eq!(locomotive.road_number.copy_number.as_deref(), Some("1"));
}

#[test]
fn without_settings_everything_is_as_jmri_has_it() {
    let items = read(MADE_UP, None).unwrap();
    let expected = InventoryItem {
        road_number: RoadNumber::with_base("100-0042-1"),
        label_code: None,
        role: None,
        ..boxcar()
    };
    assert_eq!(items[0], expected);

    let broken = place(("3", "Workshop"), Some(("3s1", "Broken coupler")));
    assert_eq!(items[2].place, Some(broken));
    assert_eq!(
        items.last().unwrap().road_number,
        RoadNumber::with_base("10-1")
    );
    assert!(items.iter().all(|item| !item.needs_label_code));
    assert!(items.iter().all(|item| item.role.is_none()));
}

#[test]
fn a_place_is_a_track_or_a_location() {
    let items = read(MADE_UP, Some(&confirmed())).unwrap();
    let drawer = place(("2", "Cabinet"), Some(("2s1", "Drawer 3")));
    let locomotive = items.last().unwrap();

    assert_eq!(items[1].place, Some(drawer));
    assert_eq!(items[1].role, Some(Role::Storage));
    assert!(items[1].out_of_service);
    assert_eq!(items[2].role, Some(Role::Fault));
    assert!(items[2].place.is_some());
    assert_eq!(items[3].place, None);
    assert_eq!(items[3].role, None);
    assert_eq!(locomotive.place, Some(place(("1", "Pine Hollow"), None)));
    assert!(locomotive.location_unknown);
}

#[test]
fn every_item_of_the_large_railroad_is_listed() {
    let files = ["Location", "Car", "Engine"].map(|list| sample_file("mega", list).unwrap());
    let items = read(files.each_ref().map(Vec::as_slice), Some(&confirmed())).unwrap();
    let (cars, locomotives): (Vec<_>, Vec<_>) = items
        .iter()
        .partition(|item| item.equipment == EquipmentType::Car);
    assert_eq!(cars.len(), 13_000);
    assert_eq!(locomotives.len(), 5_000);
}
