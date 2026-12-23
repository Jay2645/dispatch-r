//! These tests list the cars and locomotives in a made-up layout. The rules for
//! the list are in `docs/architecture/0005-inventory.md`.

use std::num::NonZeroU8;

use dispatchrr_equipment::{
    CopyForm, InventoryItem, ItemKeys, ItemPlace, LabelCodes, LayoutSettings, NamedPlace,
    PlaceSettings, RoadNumber, Role, ShopState, Sides,
};
use dispatchrr_equipment_server::LayoutRecords;
use jmri_records::{RecordFileError, read_cars, read_locations, read_locomotives, read_roster};

const LOCATIONS: &[u8] = br#"<operations-config><locations>
    <location id="1" name="Pine Hollow"><track id="1s1" name="Main yard"/></location>
    <location id="2" name="Cabinet"><track id="2s1" name="Drawer 3"/></location>
    <location id="3" name="Workshop">
        <track id="3s1" name="Broken coupler"/>
        <track id="3s2" name="Needs paint"/>
        <track id="3s3" name="Bench"/>
    </location>
</locations></operations-config>"#;

const CARS: &[u8] = br#"<operations-config><cars>
    <car roadName="PHW" roadNumber="100-0042-1" type="Boxcar" color="Red" owner="Sam"
        comment="Runs well" locationId="1" secLocationId="1s1"/>
    <car roadNumber="200" locationId="2" secLocationId="2s1" outOfService="true"/>
    <car roadNumber="301" locationId="3" secLocationId="3s1"/>
    <car roadNumber="302" locationId="3" secLocationId="3s2"/>
    <car roadNumber="303" locationId="3" secLocationId="3s3"/>
    <car roadNumber="304" locationId="3"/>
    <car roadNumber="400"/>
</cars></operations-config>"#;

const LOCOMOTIVES: &[u8] = br#"<operations-config><engines>
    <engine roadName="C&amp;E" roadNumber="10-1" type="Diesel" locationId="1" locUnknown="true"/>
</engines></operations-config>"#;

const NO_ROSTER: &[u8] = b"<roster-config><roster/></roster-config>";
const MADE_UP: [&[u8]; 4] = [LOCATIONS, CARS, LOCOMOTIVES, NO_ROSTER];

const ONE_CAR: &[u8] = br#"<operations-config><cars>
    <car roadName="PHW" roadNumber="13"/>
</cars></operations-config>"#;

const FOUR_ENGINES: &[u8] = br#"<operations-config><engines>
    <engine roadName="PHW" roadNumber="10" type="Diesel" owner="Sam" locationId="1"/>
    <engine roadName="PHW" roadNumber="11-0042"/>
    <engine roadName="PHW" roadNumber="12"/>
    <engine roadName="PHW" roadNumber="14"/>
</engines></operations-config>"#;

const ROSTER: &[u8] = br#"<roster-config><roster>
    <locomotive id="Old 13" roadName="PHW" roadNumber="13-0043" owner="Club" comment="Runs warm"/>
    <locomotive id="Old 11" roadName="PHW" roadNumber="11" comment="0099"/>
    <locomotive id="Old 14" roadName="PHW" roadNumber="14-0044"/>
    <locomotive id="Old 10" roadName="PHW" roadNumber="10" owner="Club"/>
    <locomotive id="Display model" roadName="PHW" roadNumber=""/>
</roster></roster-config>"#;

const PAIRS: [&[u8]; 4] = [LOCATIONS, ONE_CAR, FOUR_ENGINES, ROSTER];

fn read(
    [locations, cars, locomotives, roster]: [&[u8]; 4],
    settings: Option<&LayoutSettings>,
) -> Result<Vec<InventoryItem>, RecordFileError> {
    let records = LayoutRecords {
        locations: &read_locations(locations)?,
        cars: &read_cars(cars)?.entries,
        locomotives: &read_locomotives(locomotives)?.entries,
        roster: &read_roster(roster)?,
    };
    Ok(records.inventory_items(settings))
}

fn settings(label_codes: LabelCodes, roles: &[(&str, Role)]) -> LayoutSettings {
    let places = roles.iter().map(|&(id, role)| {
        let (role, label_codes) = (Some(role), None);
        (id.to_owned(), PlaceSettings { role, label_codes })
    });

    LayoutSettings {
        label_codes,
        copy_form: CopyForm::Plain,
        places: places.collect(),
    }
}

fn confirmed() -> LayoutSettings {
    let four_digits = NonZeroU8::MIN.saturating_add(3);
    let roles = [
        ("1", Role::Layout),
        ("2", Role::Storage),
        ("3", Role::Shop),
        ("3s1", Role::Fault),
        ("3s2", Role::Stage),
    ];
    settings(LabelCodes::AfterRoadNumber(four_digits), &roles)
}

fn named(key: &str, name: &str) -> NamedPlace {
    NamedPlace {
        key: key.to_owned(),
        name: name.to_owned(),
    }
}

fn place(location: (&str, &str), track: Option<(&str, &str)>) -> ItemPlace {
    let location = named(location.0, location.1);
    let track = track.map(|(key, name)| named(key, name));

    match track {
        Some(place) => ItemPlace {
            place,
            inside: vec![location],
        },
        None => ItemPlace {
            place: location,
            inside: vec![],
        },
    }
}

fn boxcar() -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Car("PHW100-0042-1".to_owned()),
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
        shop: None,
        out_of_service: false,
        owner: "Sam".to_owned(),
        color: "Red".to_owned(),
        comment: "Runs well".to_owned(),
    }
}

#[test]
fn an_item_has_the_values_from_jmri_and_the_parts_of_its_road_number() {
    let items = read(MADE_UP, Some(&confirmed())).unwrap();
    assert_eq!(items.len(), 8);
    assert_eq!(items[0], boxcar());

    let locomotive = items.last().unwrap();
    let sides = Sides::Equipment("C&E10-1".to_owned());
    assert_eq!(locomotive.keys, ItemKeys::Locomotive(sides));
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
    assert!(items.iter().all(|item| item.shop.is_none()));
}

#[test]
fn an_item_in_the_shop_has_a_fault_or_a_stage_instead_of_a_place() {
    let items = read(MADE_UP, Some(&confirmed())).unwrap();
    let coupler = named("3s1", "Broken coupler");
    let paint = named("3s2", "Needs paint");
    let bench = place(("3", "Workshop"), Some(("3s3", "Bench")));
    let workshop = place(("3", "Workshop"), None);
    let expected = [
        (Role::Fault, ShopState::Fault(coupler)),
        (Role::Stage, ShopState::Stage(paint)),
        (Role::Shop, ShopState::Other(bench)),
        (Role::Shop, ShopState::Other(workshop)),
    ];

    for (item, (role, shop)) in items[2..6].iter().zip(expected) {
        assert_eq!(item.place, None, "{}", item.full_road_number);
        assert_eq!(item.role, Some(role));
        assert_eq!(item.shop, Some(shop));
    }
}

#[test]
fn a_location_with_tracks_does_not_name_a_fault() {
    let settings = settings(LabelCodes::Unused, &[("3", Role::Fault)]);
    let items = read(MADE_UP, Some(&settings)).unwrap();
    let workshop = place(("3", "Workshop"), None);
    let bench = place(("3", "Workshop"), Some(("3s3", "Bench")));
    assert_eq!(items[4].shop, Some(ShopState::Other(bench)));
    assert_eq!(items[5].shop, Some(ShopState::Other(workshop)));
}

#[test]
fn a_place_is_a_track_or_a_location() {
    let items = read(MADE_UP, Some(&confirmed())).unwrap();
    let drawer = place(("2", "Cabinet"), Some(("2s1", "Drawer 3")));
    let locomotive = items.last().unwrap();

    assert_eq!(items[1].place, Some(drawer));
    assert_eq!(items[1].role, Some(Role::Storage));
    assert!(items[1].out_of_service);
    assert_eq!(items[6].place, None);
    assert_eq!(items[6].role, None);
    assert_eq!(locomotive.place, Some(place(("1", "Pine Hollow"), None)));
    assert!(locomotive.location_unknown);
}

// Returns three values for each item. The first two are the road number and the
// DCC key. The third is true for a locomotive with only an equipment record or
// only a DCC record.
fn pairs(items: &[InventoryItem]) -> Vec<(&str, Option<&str>, bool)> {
    let items = items.iter();
    items
        .map(|item| {
            (
                item.full_road_number.as_str(),
                item.dcc_key(),
                item.is_unpaired(),
            )
        })
        .collect()
}

#[test]
fn locomotives_are_linked_and_the_rest_of_the_roster_comes_last() {
    let items = read(PAIRS, Some(&confirmed())).unwrap();
    let expected = [
        ("13", None, false),
        ("10", Some("Old 10"), false),
        ("11-0042", Some("Old 11"), false),
        ("12", None, true),
        ("14", Some("Old 14"), false),
        ("13-0043", Some("Old 13"), true),
        ("", Some("Display model"), true),
    ];
    assert_eq!(pairs(&items), expected);

    let linked = &items[1];
    let sides = Sides::Both {
        equipment: "PHW10".to_owned(),
        dcc: "Old 10".to_owned(),
    };
    assert_eq!(linked.keys, ItemKeys::Locomotive(sides));
    assert_eq!(linked.type_name, "Diesel");
    assert_eq!(linked.owner, "Sam");
    assert_eq!(linked.place, Some(place(("1", "Pine Hollow"), None)));
}

#[test]
fn a_locomotive_only_in_the_roster_has_the_values_from_the_roster() {
    let items = read(PAIRS, Some(&confirmed())).unwrap();
    let expected = InventoryItem {
        keys: ItemKeys::Locomotive(Sides::Dcc("Old 13".to_owned())),
        full_road_number: "13-0043".to_owned(),
        type_name: String::new(),
        road_number: RoadNumber {
            code: Some("0043".to_owned()),
            ..RoadNumber::with_base("13")
        },
        label_code: Some("0043".to_owned()),
        place: None,
        role: None,
        owner: "Club".to_owned(),
        color: String::new(),
        comment: "Runs warm".to_owned(),
        ..boxcar()
    };
    assert_eq!(items[5], expected);
}

// PHW 11 has two different label codes in this test. The code in Operations is
// 0042. The code in the roster comment is 0099. We keep the one from
// Operations.
#[test]
fn a_linked_locomotive_gets_the_code_from_the_roster_if_it_has_none() {
    let mut settings = confirmed();
    let in_comment = PlaceSettings {
        role: None,
        label_codes: Some(LabelCodes::InComment(NonZeroU8::MIN.saturating_add(3))),
    };
    settings.places.insert("9".to_owned(), in_comment);
    let items = read(PAIRS, Some(&settings)).unwrap();

    let codes = items[1..5].iter();
    let codes: Vec<_> = codes
        .map(|item| (item.label_code.as_deref(), item.needs_label_code))
        .collect();
    let expected = [
        (None, true),
        (Some("0042"), false),
        (None, true),
        (Some("0044"), false),
    ];
    assert_eq!(codes, expected);
    assert_eq!(items[4].road_number, RoadNumber::with_base("14"));
}

#[test]
fn a_display_model_only_in_the_roster_needs_a_label_code() {
    let items = read(PAIRS, Some(&confirmed())).unwrap();
    let display_model = items.last().unwrap();
    assert_eq!(display_model.dcc_key(), Some("Display model"));
    assert!(display_model.needs_label_code);
}

#[test]
fn without_settings_only_the_same_full_road_number_is_linked() {
    let items = read(PAIRS, None).unwrap();
    let expected = [
        ("13", None, false),
        ("10", Some("Old 10"), false),
        ("11-0042", None, true),
        ("12", None, true),
        ("14", None, true),
        ("13-0043", Some("Old 13"), true),
        ("11", Some("Old 11"), true),
        ("14-0044", Some("Old 14"), true),
        ("", Some("Display model"), true),
    ];
    assert_eq!(pairs(&items), expected);
}
