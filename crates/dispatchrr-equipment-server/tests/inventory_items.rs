//! These tests list the cars and locomotives in a made-up layout. The rules for
//! the list are in `docs/architecture/0005-inventory.md`.

mod common;

use std::num::NonZeroU8;

use common::{dcc, equipment};
use dispatchrr_equipment::{
    CommonDetails, CopyForm, DccRecord, EquipmentRecord, InventoryItem, ItemKeys, ItemPlace,
    LabelCodes, LayoutSettings, ModelDetails, NamedPlace, Place, PlaceSettings, RecordKeys,
    RoadNumber, Role, ShopState,
};
use dispatchrr_equipment_server::InventoryRecords;

fn places() -> Vec<Place> {
    let places = [
        ("1", "Pine Hollow", None),
        ("1s1", "Main yard", Some("1")),
        ("2", "Cabinet", None),
        ("2s1", "Drawer 3", Some("2")),
        ("3", "Workshop", None),
        ("3s1", "Broken coupler", Some("3")),
        ("3s2", "Needs paint", Some("3")),
        ("3s3", "Bench", Some("3")),
    ];
    let places = places.map(|(key, name, inside)| Place {
        key: key.to_owned(),
        name: name.to_owned(),
        inside: inside.map(str::to_owned),
        track_type: None,
    });
    places.into()
}

fn records(
    cars: Vec<EquipmentRecord>,
    locomotives: Vec<EquipmentRecord>,
    dcc: Vec<DccRecord>,
) -> InventoryRecords {
    InventoryRecords {
        places: places(),
        cars,
        locomotives,
        dcc: Some(dcc),
        dcc_was_read: true,
    }
}

fn at(place: &str, record: EquipmentRecord) -> EquipmentRecord {
    EquipmentRecord {
        place: Some(place.to_owned()),
        ..record
    }
}

fn made_up() -> InventoryRecords {
    let mut boxcar = at("1s1", equipment("PHW100-0042-1", "PHW", "100-0042-1"));
    boxcar.details.type_name = String::from("Boxcar");
    boxcar.details.color = String::from("Red");
    boxcar.details.common.owner = String::from("Sam");
    boxcar.details.common.comment = String::from("Runs well");
    let mut stored = at("2s1", equipment("200", "", "200"));
    stored.details.out_of_service = true;
    let cars = vec![
        boxcar,
        stored,
        at("3s1", equipment("301", "", "301")),
        at("3s2", equipment("302", "", "302")),
        at("3s3", equipment("303", "", "303")),
        at("3", equipment("304", "", "304")),
        equipment("400", "", "400"),
    ];
    let mut locomotive = at("1", equipment("C&E10-1", "C&E", "10-1"));
    locomotive.details.type_name = String::from("Diesel");
    locomotive.details.location_unknown = true;
    records(cars, vec![locomotive], vec![])
}

// PHW 12 has no DCC record. The locomotives with the DCC keys `Old 13` and
// `Display model` have no equipment record. The other locomotives have both
// records.
fn with_dcc() -> InventoryRecords {
    let mut diesel = at("1", equipment("PHW10", "PHW", "10"));
    diesel.details.type_name = String::from("Diesel");
    diesel.details.common.owner = String::from("Sam");
    let locomotives = vec![
        diesel,
        equipment("PHW11-0042", "PHW", "11-0042"),
        equipment("PHW12", "PHW", "12"),
        equipment("PHW14", "PHW", "14"),
    ];
    let mut old_13 = dcc("Old 13", "PHW", "13-0043");
    old_13.common.owner = String::from("Club");
    old_13.common.comment = String::from("Runs warm");
    let mut old_11 = dcc("Old 11", "PHW", "11");
    old_11.common.comment = String::from("0099");
    let mut old_10 = dcc("Old 10", "PHW", "10");
    old_10.common.owner = String::from("Club");
    let dcc = vec![
        old_13,
        old_11,
        dcc("Old 14", "PHW", "14-0044"),
        old_10,
        dcc("Display model", "PHW", ""),
    ];
    records(vec![equipment("PHW13", "PHW", "13")], locomotives, dcc)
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
        keys: ItemKeys::Car(RecordKeys::Equipment("PHW100-0042-1".to_owned())),
        dcc_unreadable: false,
        road_number: RoadNumber {
            code: Some("0042".to_owned()),
            item_number: Some("1".to_owned()),
            ..RoadNumber::with_base("100")
        },
        label_code: Some("0042".to_owned()),
        needs_label_code: false,
        place: Some(place(("1", "Pine Hollow"), Some(("1s1", "Main yard")))),
        role: Some(Role::Layout),
        shop: None,
        details: ModelDetails {
            common: CommonDetails {
                road_name: "PHW".to_owned(),
                full_road_number: "100-0042-1".to_owned(),
                model: String::new(),
                owner: "Sam".to_owned(),
                comment: "Runs well".to_owned(),
            },
            type_name: "Boxcar".to_owned(),
            common_type: None,
            location_unknown: false,
            out_of_service: false,
            color: "Red".to_owned(),
        },
    }
}

#[test]
fn an_item_has_the_values_from_its_record_and_the_parts_of_its_road_number() {
    let items = made_up().items(Some(&confirmed()));
    assert_eq!(items.len(), 8);
    assert_eq!(items[0], boxcar());

    let locomotive = items.last().unwrap();
    let record_keys = RecordKeys::Equipment("C&E10-1".to_owned());
    assert_eq!(locomotive.keys, ItemKeys::Locomotive(record_keys));
    assert_eq!(locomotive.details.type_name, "Diesel");
    assert!(locomotive.needs_label_code);
    assert_eq!(locomotive.road_number.copy_number.as_deref(), Some("1"));
}

#[test]
fn without_settings_an_item_keeps_the_values_from_its_record() {
    let items = made_up().items(None);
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
fn an_item_in_the_shop_has_a_fault_or_a_stage() {
    let items = made_up().items(Some(&confirmed()));
    let coupler = place(("3", "Workshop"), Some(("3s1", "Broken coupler")));
    let paint = place(("3", "Workshop"), Some(("3s2", "Needs paint")));
    let bench = place(("3", "Workshop"), Some(("3s3", "Bench")));
    let workshop = place(("3", "Workshop"), None);
    let expected = [
        (Role::Fault, ShopState::Fault(coupler)),
        (Role::Stage, ShopState::Stage(paint)),
        (Role::Shop, ShopState::Other(bench)),
        (Role::Shop, ShopState::Other(workshop)),
    ];

    for (item, (role, shop)) in items[2..6].iter().zip(expected) {
        // If no layout or storage place surrounds the shop, the item is at the
        // shop.
        let shop_location = place(("3", "Workshop"), None);
        assert_eq!(
            item.place,
            Some(shop_location),
            "{}",
            item.details.common.full_road_number
        );
        assert_eq!(item.role, Some(role));
        assert_eq!(item.shop, Some(shop));
    }
}

#[test]
fn an_item_on_a_repair_track_in_a_town_has_the_town_as_its_place() {
    let roles = [("1", Role::Layout), ("1s1", Role::Fault)];
    let items = made_up().items(Some(&settings(LabelCodes::Unused, &roles)));
    let town = ("1", "Pine Hollow");
    let repair_track = place(town, Some(("1s1", "Main yard")));
    assert_eq!(items[0].place, Some(place(town, None)));
    assert_eq!(items[0].shop, Some(ShopState::Fault(repair_track)));
}

#[test]
fn a_location_with_tracks_does_not_name_a_fault() {
    let settings = settings(LabelCodes::Unused, &[("3", Role::Fault)]);
    let items = made_up().items(Some(&settings));
    let workshop = place(("3", "Workshop"), None);
    let bench = place(("3", "Workshop"), Some(("3s3", "Bench")));
    assert_eq!(items[4].shop, Some(ShopState::Other(bench)));
    assert_eq!(items[5].shop, Some(ShopState::Other(workshop)));
}

#[test]
fn a_place_is_a_track_or_a_location() {
    let items = made_up().items(Some(&confirmed()));
    let drawer = place(("2", "Cabinet"), Some(("2s1", "Drawer 3")));
    let locomotive = items.last().unwrap();

    assert_eq!(items[1].place, Some(drawer));
    assert_eq!(items[1].role, Some(Role::Storage));
    assert!(items[1].details.out_of_service);
    assert_eq!(items[6].place, None);
    assert_eq!(items[6].role, None);
    assert_eq!(locomotive.place, Some(place(("1", "Pine Hollow"), None)));
    assert!(locomotive.details.location_unknown);
}

// Returns three values for each item. The first two are the road number and the
// DCC key. The third is true for a locomotive with only an equipment record or
// only a DCC record.
fn pairs(items: &[InventoryItem]) -> Vec<(&str, Option<&str>, bool)> {
    let items = items.iter();
    items
        .map(|item| {
            (
                item.details.common.full_road_number.as_str(),
                item.dcc_key(),
                item.is_unpaired(),
            )
        })
        .collect()
}

#[test]
fn locomotives_with_only_a_dcc_record_come_last() {
    let items = with_dcc().items(Some(&confirmed()));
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
    let record_keys = RecordKeys::EquipmentAndDcc {
        equipment: "PHW10".to_owned(),
        dcc: "Old 10".to_owned(),
    };
    assert_eq!(linked.keys, ItemKeys::Locomotive(record_keys));
    assert!(!linked.dcc_unreadable);
    assert_eq!(linked.details.type_name, "Diesel");
    assert_eq!(linked.details.common.owner, "Sam");
    assert_eq!(linked.place, Some(place(("1", "Pine Hollow"), None)));
}

#[test]
fn a_locomotive_with_only_a_dcc_record_has_the_values_from_that_record() {
    let items = with_dcc().items(Some(&confirmed()));
    let mut expected = boxcar();
    expected.details.common.full_road_number = String::from("13-0043");
    expected.details.type_name = String::new();
    expected.details.common.owner = String::from("Club");
    expected.details.color = String::new();
    expected.details.common.comment = String::from("Runs warm");
    expected.keys = ItemKeys::Locomotive(RecordKeys::Dcc("Old 13".to_owned()));
    expected.road_number = RoadNumber {
        code: Some("0043".to_owned()),
        ..RoadNumber::with_base("13")
    };
    expected.label_code = Some("0043".to_owned());
    expected.place = None;
    expected.role = None;
    assert_eq!(items[5], expected);
}

#[test]
fn a_model_from_the_dcc_record_fills_in_only_a_missing_model() {
    let cases = [
        ("", "RS-1", "RS-1"),
        ("GP38-2", "", "GP38-2"),
        ("GP38-2", "RS-1", "GP38-2"),
    ];

    for (equipment_model, dcc_model, expected) in cases {
        let mut locomotive = equipment("PHW10", "PHW", "10");
        locomotive.details.common.model = String::from(equipment_model);
        let mut dcc = dcc("Old 10", "PHW", "10");
        dcc.common.model = String::from(dcc_model);
        let items = records(vec![], vec![locomotive], vec![dcc]).items(None);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].details.common.model, expected);
    }
}

#[test]
fn a_locomotive_with_only_a_dcc_record_has_the_model_from_that_record() {
    let mut dcc = dcc("Old 10", "PHW", "10");
    dcc.common.model = String::from("RS-1");
    let items = records(vec![], vec![], vec![dcc]).items(None);
    assert_eq!(items[0].details.common.model, "RS-1");
}

// PHW 11 has two different label codes in this test. The code in its equipment
// record is 0042, and the code in the comment of its DCC record is 0099. We
// keep 0042.
#[test]
fn a_locomotive_without_a_label_code_gets_the_one_from_its_dcc_record() {
    let mut settings = confirmed();
    let in_comment = PlaceSettings {
        role: None,
        label_codes: Some(LabelCodes::InComment(NonZeroU8::MIN.saturating_add(3))),
    };
    settings.places.insert("9".to_owned(), in_comment);
    let items = with_dcc().items(Some(&settings));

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
fn a_label_code_can_be_in_the_comment_of_an_equipment_or_dcc_record() {
    let four_digits = NonZeroU8::MIN.saturating_add(3);
    let settings = settings(LabelCodes::InComment(four_digits), &[]);
    let mut car = equipment("PHW20", "PHW", "20");
    car.details.common.comment = String::from("0042");
    let mut decoder = dcc("Old 10", "PHW", "10");
    decoder.common.comment = String::from("0043");
    let cars = vec![car, equipment("PHW21", "PHW", "21")];
    let locomotives = vec![equipment("PHW10", "PHW", "10")];
    let items = records(cars, locomotives, vec![decoder]).items(Some(&settings));

    let codes: Vec<_> = items
        .iter()
        .map(|item| (item.label_code.as_deref(), item.needs_label_code))
        .collect();
    let expected = [(Some("0042"), false), (None, true), (Some("0043"), false)];
    assert_eq!(codes, expected);
}

#[test]
fn a_display_model_with_only_a_dcc_record_needs_a_label_code() {
    let items = with_dcc().items(Some(&confirmed()));
    let display_model = items.last().unwrap();
    assert_eq!(display_model.dcc_key(), Some("Display model"));
    assert!(display_model.needs_label_code);
}

#[test]
fn without_settings_only_the_same_full_road_number_is_linked() {
    let items = with_dcc().items(None);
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

// We need at least ten cars and locomotives to suggest where the label codes
// are. This layout has exactly ten: five cars and five locomotives.
#[test]
fn cars_and_locomotives_count_together() {
    let items = |numbers: [u8; 5]| -> Vec<_> {
        let numbers = numbers.map(|number| format!("{number}-00{number}"));
        let items = numbers
            .iter()
            .map(|number| equipment(number, "PHW", number));
        items.collect()
    };
    let cars = items([20, 21, 22, 23, 24]);
    let both = records(cars.clone(), items([30, 31, 32, 33, 34]), vec![]);
    let only_cars = records(cars, vec![], vec![]);

    let four = NonZeroU8::new(4).unwrap();
    let after_number = Some(LabelCodes::AfterRoadNumber(four));
    assert_eq!(both.suggest_codes().label_codes, after_number);
    assert_eq!(only_cars.suggest_codes().label_codes, None);
}
