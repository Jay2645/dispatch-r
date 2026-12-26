//! In these tests, the equipment record of a made-up car or locomotive names a
//! DCC record. The rules are in
//! `docs/architecture/0006-reading-and-saving-a-layout.md`, section 1.

mod common;

use std::num::NonZeroU8;

use common::{dcc, equipment};
use dispatchrr_equipment::{
    CopyForm, DccRecord, EquipmentRecord, InventoryItem, ItemKeys, LabelCodes, LayoutSettings,
    RecordKeys,
};
use dispatchrr_equipment_server::InventoryRecords;

fn record(key: &str, road: &str, number: &str, dcc_key: Option<&str>) -> EquipmentRecord {
    EquipmentRecord {
        dcc_key: dcc_key.map(str::to_owned),
        ..equipment(key, road, number)
    }
}

fn read(locomotives: Vec<EquipmentRecord>, dcc: Vec<DccRecord>) -> InventoryRecords {
    InventoryRecords {
        places: vec![],
        cars: vec![],
        locomotives,
        dcc: Some(dcc),
        dcc_was_read: true,
    }
}

fn not_read(
    locomotives: Vec<EquipmentRecord>,
    old_copy: Option<Vec<DccRecord>>,
) -> InventoryRecords {
    InventoryRecords {
        dcc: old_copy,
        dcc_was_read: false,
        ..read(locomotives, vec![])
    }
}

fn with_cars(cars: Vec<EquipmentRecord>, records: InventoryRecords) -> InventoryRecords {
    InventoryRecords { cars, ..records }
}

fn codes_after_road_number() -> LayoutSettings {
    let four_digits = NonZeroU8::MIN.saturating_add(3);
    LayoutSettings {
        label_codes: LabelCodes::AfterRoadNumber(four_digits),
        copy_form: CopyForm::Plain,
        places: [].into(),
    }
}

// Returns two values for each item. The first has the keys of the item's
// records. The second is `dcc_unreadable`.
fn keys_and_unreadable(records: InventoryRecords) -> Vec<(ItemKeys, bool)> {
    let items = records.items(None).into_iter();
    items.map(|item| (item.keys, item.dcc_unreadable)).collect()
}

fn unpaired(records: InventoryRecords) -> Vec<bool> {
    let items = records.items(None).into_iter();
    items.map(|item| item.is_unpaired()).collect()
}

fn label_codes(items: &[InventoryItem]) -> Vec<(Option<&str>, bool)> {
    let items = items.iter();
    items
        .map(|item| (item.label_code.as_deref(), item.needs_label_code))
        .collect()
}

fn only_equipment(key: &str) -> (ItemKeys, bool) {
    let record_keys = RecordKeys::Equipment(key.to_owned());
    (ItemKeys::Locomotive(record_keys), false)
}

fn only_dcc(key: &str) -> (ItemKeys, bool) {
    let record_keys = RecordKeys::Dcc(key.to_owned());
    (ItemKeys::Locomotive(record_keys), false)
}

fn only_equipment_car(key: &str) -> (ItemKeys, bool) {
    let record_keys = RecordKeys::Equipment(key.to_owned());
    (ItemKeys::Car(record_keys), false)
}

fn equipment_and_dcc_keys(equipment: &str, dcc: &str) -> RecordKeys {
    let (equipment, dcc) = (equipment.to_owned(), dcc.to_owned());
    RecordKeys::EquipmentAndDcc { equipment, dcc }
}

fn equipment_and_dcc(equipment: &str, dcc: &str) -> (ItemKeys, bool) {
    let record_keys = equipment_and_dcc_keys(equipment, dcc);
    (ItemKeys::Locomotive(record_keys), false)
}

fn unreadable_dcc(equipment: &str, dcc: &str) -> (ItemKeys, bool) {
    let record_keys = equipment_and_dcc_keys(equipment, dcc);
    (ItemKeys::Locomotive(record_keys), true)
}

fn unreadable_dcc_car(equipment: &str, dcc: &str) -> (ItemKeys, bool) {
    let record_keys = equipment_and_dcc_keys(equipment, dcc);
    (ItemKeys::Car(record_keys), true)
}

#[test]
fn a_locomotive_with_no_road_name_is_paired_by_key() {
    let locomotives = vec![record("A", "", "10", Some("Old 10"))];
    let records = read(locomotives, vec![dcc("Old 10", "PHW", "77-0042")]);
    let items = records.items(Some(&codes_after_road_number()));
    let record_keys = equipment_and_dcc_keys("A", "Old 10");

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].keys, ItemKeys::Locomotive(record_keys));
    assert!(!items[0].dcc_unreadable);
    assert_eq!(items[0].details.common.full_road_number, "10");
    assert_eq!(items[0].label_code.as_deref(), Some("0042"));
    assert!(!items[0].needs_label_code);
}

#[test]
fn the_key_is_tried_before_the_road_number() {
    let locomotives = vec![
        record("A", "PHW", "10", None),
        record("B", "PHW", "11", Some("Old 10")),
    ];
    let records = read(
        locomotives,
        vec![dcc("Old 10", "PHW", "10"), dcc("Old 11", "PHW", "11")],
    );
    let expected = [
        only_equipment("A"),
        equipment_and_dcc("B", "Old 10"),
        only_dcc("Old 11"),
    ];
    assert_eq!(keys_and_unreadable(records), expected);
}

#[test]
fn a_locomotive_is_not_unpaired_while_its_dcc_record_cannot_be_read() {
    let locomotives = vec![
        record("A", "PHW", "10", Some("Old 10")),
        record("B", "PHW", "11", Some("New 11")),
        record("C", "PHW", "12", None),
    ];
    let copy = vec![dcc("Old 10", "SP", "1"), dcc("Old 11", "PHW", "11")];
    let records = not_read(locomotives, Some(copy));
    let expected = [
        equipment_and_dcc("A", "Old 10"),
        unreadable_dcc("B", "New 11"),
        only_equipment("C"),
        only_dcc("Old 11"),
    ];
    assert_eq!(unpaired(records.clone()), [false, false, true, true]);
    assert_eq!(keys_and_unreadable(records), expected);
}

#[test]
fn no_locomotive_is_unpaired_if_there_is_no_copy_of_the_dcc_records() {
    let cars = vec![record("A", "PHW", "300", None)];
    let locomotives = vec![
        record("B", "PHW", "10", Some("Old 10")),
        record("C", "PHW", "11", None),
    ];
    let only_equipment = ItemKeys::Locomotive(RecordKeys::Equipment("C".to_owned()));
    let expected = [
        only_equipment_car("A"),
        unreadable_dcc("B", "Old 10"),
        (only_equipment, true),
    ];

    for dcc_was_read in [true, false] {
        let records = InventoryRecords {
            dcc_was_read,
            ..with_cars(cars.clone(), not_read(locomotives.clone(), None))
        };
        assert_eq!(unpaired(records.clone()), [false; 3]);
        assert_eq!(keys_and_unreadable(records), expected);
    }
}

#[test]
fn a_locomotive_is_unpaired_if_the_layout_has_no_dcc_records() {
    let locomotives = vec![record("A", "PHW", "10", None)];
    let records = read(locomotives.clone(), vec![]);
    assert_eq!(keys_and_unreadable(records), [only_equipment("A")]);

    let records = not_read(locomotives, Some(vec![]));
    assert_eq!(keys_and_unreadable(records), [only_equipment("A")]);
}

#[test]
fn nobody_has_to_label_a_locomotive_while_its_dcc_record_cannot_be_read() {
    let locomotives = vec![
        record("A", "PHW", "10", Some("Old 10")),
        record("B", "PHW", "11-0042", Some("Old 11")),
        record("C", "PHW", "12", None),
    ];
    let items = not_read(locomotives, None).items(Some(&codes_after_road_number()));
    let expected = [(None, false), (Some("0042"), false), (None, false)];
    assert_eq!(label_codes(&items), expected);
}

#[test]
fn an_earlier_copy_of_the_dcc_records_shows_which_locomotives_need_a_label_code() {
    let locomotives = vec![
        record("A", "PHW", "10", Some("Old 10")),
        record("B", "PHW", "11", Some("Old 11")),
        record("C", "PHW", "12", None),
    ];
    let copy = vec![dcc("Old 10", "PHW", "10-0042"), dcc("Old 11", "PHW", "11")];
    let items = not_read(locomotives, Some(copy)).items(Some(&codes_after_road_number()));
    let expected = [(Some("0042"), false), (None, true), (None, true)];
    assert_eq!(label_codes(&items), expected);
}

#[test]
fn locomotives_are_paired_by_road_number_if_no_dcc_record_has_the_key() {
    let locomotives = vec![
        record("A", "PHW", "10", Some("Gone")),
        record("B", "PHW", "11", Some("Gone too")),
    ];
    let records = read(locomotives, vec![dcc("Old 10", "PHW", "10")]);
    assert_eq!(
        keys_and_unreadable(records),
        [equipment_and_dcc("A", "Old 10"), only_equipment("B")]
    );
}

#[test]
fn two_locomotives_with_the_same_key_are_not_paired() {
    let locomotives = vec![
        record("A", "PHW", "10", Some("Old 10")),
        record("B", "PHW", "11", Some("Old 10")),
    ];
    let records = read(locomotives.clone(), vec![dcc("Old 10", "PHW", "10")]);
    let expected = [only_equipment("A"), only_equipment("B"), only_dcc("Old 10")];
    assert_eq!(keys_and_unreadable(records), expected);

    let records = not_read(locomotives, None);
    let expected = [unreadable_dcc("A", "Old 10"), unreadable_dcc("B", "Old 10")];
    assert_eq!(keys_and_unreadable(records), expected);
}

#[test]
fn a_car_is_paired_by_key_only() {
    let cars = vec![
        record("A", "PHW", "300", Some("Caboose")),
        record("B", "PHW", "10", None),
        record("C", "PHW", "11", Some("Gone")),
    ];
    let locomotives = vec![record("D", "PHW", "10", None)];
    let dcc = vec![
        dcc("Old 11", "PHW", "11"),
        dcc("Old 10", "PHW", "10"),
        dcc("Caboose", "", ""),
    ];
    let expected = [
        (ItemKeys::Car(equipment_and_dcc_keys("A", "Caboose")), false),
        only_equipment_car("B"),
        only_equipment_car("C"),
        equipment_and_dcc("D", "Old 10"),
        only_dcc("Old 11"),
    ];
    assert_eq!(
        keys_and_unreadable(with_cars(cars, read(locomotives, dcc))),
        expected
    );
}

#[test]
fn a_car_and_a_locomotive_with_the_same_key_are_not_paired() {
    let cars = vec![record("A", "PHW", "300", Some("Old 10"))];
    let locomotives = vec![record("B", "PHW", "10", Some("Old 10"))];
    let records = read(locomotives.clone(), vec![dcc("Old 10", "PHW", "10")]);
    let expected = [
        only_equipment_car("A"),
        only_equipment("B"),
        only_dcc("Old 10"),
    ];
    assert_eq!(
        keys_and_unreadable(with_cars(cars.clone(), records)),
        expected
    );

    let records = not_read(locomotives, None);
    let expected = [
        unreadable_dcc_car("A", "Old 10"),
        unreadable_dcc("B", "Old 10"),
    ];
    assert_eq!(keys_and_unreadable(with_cars(cars, records)), expected);
}

#[test]
fn two_cars_with_the_same_key_are_not_paired() {
    let cars = vec![
        record("A", "PHW", "300", Some("Old 10")),
        record("B", "PHW", "301", Some("Old 10")),
    ];
    let records = with_cars(cars.clone(), read(vec![], vec![dcc("Old 10", "", "")]));
    let expected = [
        only_equipment_car("A"),
        only_equipment_car("B"),
        only_dcc("Old 10"),
    ];
    assert_eq!(keys_and_unreadable(records), expected);

    let expected = [
        unreadable_dcc_car("A", "Old 10"),
        unreadable_dcc_car("B", "Old 10"),
    ];
    assert_eq!(
        keys_and_unreadable(with_cars(cars, not_read(vec![], None))),
        expected
    );
}

#[test]
fn a_car_gets_no_model_from_its_dcc_record() {
    let cars = vec![record("A", "PHW", "300", Some("Caboose"))];
    let mut dcc = dcc("Caboose", "", "3");
    dcc.common.model = String::from("Lighted caboose");
    let items = with_cars(cars, read(vec![], vec![dcc])).items(None);
    assert_eq!(items.len(), 1);
    assert_eq!(items[0].dcc_key(), Some("Caboose"));
    assert_eq!(items[0].details.common.model, "");
}

#[test]
fn a_car_gets_the_label_code_of_its_dcc_record() {
    let cars = vec![
        record("A", "PHW", "300", Some("Caboose")),
        record("B", "PHW", "301-0043", Some("Boxcar")),
        record("C", "PHW", "302", None),
    ];
    let dcc = vec![dcc("Caboose", "", "3-0042"), dcc("Boxcar", "", "4-0044")];

    let records = with_cars(cars.clone(), read(vec![], dcc));
    let items = records.items(Some(&codes_after_road_number()));
    let expected = [(Some("0042"), false), (Some("0043"), false), (None, true)];
    assert_eq!(label_codes(&items), expected);

    let records = with_cars(cars, not_read(vec![], None));
    let items = records.items(Some(&codes_after_road_number()));
    let expected = [(None, false), (Some("0043"), false), (None, true)];
    assert_eq!(label_codes(&items), expected);
}
