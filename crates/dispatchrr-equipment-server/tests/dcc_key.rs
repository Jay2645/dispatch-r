//! In these tests, the equipment record of a made-up locomotive names a DCC
//! record. The rules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`, section 1.

use std::num::NonZeroU8;

use dispatchrr_equipment::{
    CopyForm, DccRecord, EquipmentRecord, InventoryItem, ItemKeys, LabelCodes, LayoutSettings,
    LocomotiveRecord, Sides,
};
use dispatchrr_equipment_server::InventoryRecords;

fn locomotive(key: &str, road: &str, number: &str, dcc_key: Option<&str>) -> LocomotiveRecord {
    LocomotiveRecord {
        equipment: EquipmentRecord {
            key: key.to_owned(),
            road_name: road.to_owned(),
            road_number: number.to_owned(),
            type_name: "Diesel".to_owned(),
            place: None,
            location_unknown: false,
            out_of_service: false,
            owner: String::new(),
            color: String::new(),
            comment: String::new(),
        },
        dcc_key: dcc_key.map(str::to_owned),
    }
}

fn dcc(key: &str, road: &str, number: &str) -> DccRecord {
    DccRecord {
        key: key.to_owned(),
        road_name: road.to_owned(),
        road_number: number.to_owned(),
        owner: String::new(),
        comment: String::new(),
    }
}

fn read(locomotives: Vec<LocomotiveRecord>, dcc: Vec<DccRecord>) -> InventoryRecords {
    InventoryRecords {
        places: vec![],
        cars: vec![],
        locomotives,
        dcc,
        dcc_was_read: true,
    }
}

fn not_read(locomotives: Vec<LocomotiveRecord>, old_copy: Vec<DccRecord>) -> InventoryRecords {
    InventoryRecords {
        dcc_was_read: false,
        ..read(locomotives, old_copy)
    }
}

fn codes_after_road_number() -> LayoutSettings {
    let four_digits = NonZeroU8::MIN.saturating_add(3);
    LayoutSettings {
        label_codes: LabelCodes::AfterRoadNumber(four_digits),
        copy_form: CopyForm::Plain,
        places: [].into(),
    }
}

fn sides(records: InventoryRecords) -> Vec<ItemKeys> {
    let items = records.items(None).into_iter();
    items.map(|item| item.keys).collect()
}

fn label_codes(items: &[InventoryItem]) -> Vec<(Option<&str>, bool)> {
    let items = items.iter();
    items
        .map(|item| (item.label_code.as_deref(), item.needs_label_code))
        .collect()
}

fn only_equipment(key: &str) -> ItemKeys {
    ItemKeys::Locomotive(Sides::Equipment(key.to_owned()))
}

fn only_dcc(key: &str) -> ItemKeys {
    ItemKeys::Locomotive(Sides::Dcc(key.to_owned()))
}

fn both(equipment: &str, dcc: &str) -> ItemKeys {
    let (equipment, dcc) = (equipment.to_owned(), dcc.to_owned());
    ItemKeys::Locomotive(Sides::Both { equipment, dcc })
}

fn dcc_not_read(equipment: &str, dcc: &str) -> ItemKeys {
    let (equipment, dcc) = (equipment.to_owned(), dcc.to_owned());
    ItemKeys::Locomotive(Sides::DccNotRead { equipment, dcc })
}

#[test]
fn a_locomotive_with_no_road_name_is_paired_by_key() {
    let locomotives = vec![locomotive("A", "", "10", Some("Old 10"))];
    let records = read(locomotives, vec![dcc("Old 10", "PHW", "77-0042")]);
    let items = records.items(Some(&codes_after_road_number()));

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].keys, both("A", "Old 10"));
    assert_eq!(items[0].full_road_number, "10");
    assert_eq!(items[0].label_code.as_deref(), Some("0042"));
    assert!(!items[0].needs_label_code);
}

#[test]
fn the_key_is_tried_before_the_road_number() {
    let locomotives = vec![
        locomotive("A", "PHW", "10", None),
        locomotive("B", "PHW", "11", Some("Old 10")),
    ];
    let records = read(
        locomotives,
        vec![dcc("Old 10", "PHW", "10"), dcc("Old 11", "PHW", "11")],
    );
    let expected = [only_equipment("A"), both("B", "Old 10"), only_dcc("Old 11")];
    assert_eq!(sides(records), expected);
}

#[test]
fn a_locomotive_is_not_unpaired_while_its_dcc_record_cannot_be_read() {
    let locomotives = vec![
        locomotive("A", "PHW", "10", Some("Old 10")),
        locomotive("B", "PHW", "11", Some("New 11")),
        locomotive("C", "PHW", "12", None),
    ];
    let records = not_read(locomotives.clone(), vec![]);
    let unpaired: Vec<_> = records
        .items(None)
        .iter()
        .map(InventoryItem::is_unpaired)
        .collect();
    assert_eq!(unpaired, [false, false, true]);

    let expected = [
        both("A", "Old 10"),
        dcc_not_read("B", "New 11"),
        only_equipment("C"),
        only_dcc("Old 11"),
    ];
    let copy = vec![dcc("Old 10", "SP", "1"), dcc("Old 11", "PHW", "11")];
    assert_eq!(sides(not_read(locomotives, copy)), expected);
}

#[test]
fn nobody_has_to_label_a_locomotive_while_its_dcc_record_cannot_be_read() {
    let locomotives = vec![
        locomotive("A", "PHW", "10", Some("Old 10")),
        locomotive("B", "PHW", "11-0042", Some("Old 11")),
        locomotive("C", "PHW", "12", None),
    ];
    let items = not_read(locomotives, vec![]).items(Some(&codes_after_road_number()));
    let expected = [(None, false), (Some("0042"), false), (None, true)];
    assert_eq!(label_codes(&items), expected);
}

#[test]
fn an_earlier_copy_of_the_dcc_records_shows_which_locomotives_need_a_label_code() {
    let locomotives = vec![
        locomotive("A", "PHW", "10", Some("Old 10")),
        locomotive("B", "PHW", "11", Some("Old 11")),
    ];
    let copy = vec![dcc("Old 10", "PHW", "10-0042"), dcc("Old 11", "PHW", "11")];
    let items = not_read(locomotives, copy).items(Some(&codes_after_road_number()));
    assert_eq!(label_codes(&items), [(Some("0042"), false), (None, true)]);
}

#[test]
fn locomotives_are_paired_by_road_number_if_no_dcc_record_has_the_key() {
    let locomotives = vec![
        locomotive("A", "PHW", "10", Some("Gone")),
        locomotive("B", "PHW", "11", Some("Gone too")),
    ];
    let records = read(locomotives, vec![dcc("Old 10", "PHW", "10")]);
    assert_eq!(sides(records), [both("A", "Old 10"), only_equipment("B")]);
}

#[test]
fn two_locomotives_with_the_same_key_are_not_paired() {
    let locomotives = vec![
        locomotive("A", "PHW", "10", Some("Old 10")),
        locomotive("B", "PHW", "11", Some("Old 10")),
    ];
    let records = read(locomotives.clone(), vec![dcc("Old 10", "PHW", "10")]);
    let expected = [only_equipment("A"), only_equipment("B"), only_dcc("Old 10")];
    assert_eq!(sides(records), expected);

    let records = not_read(locomotives, vec![]);
    let expected = [dcc_not_read("A", "Old 10"), dcc_not_read("B", "Old 10")];
    assert_eq!(sides(records), expected);
}
