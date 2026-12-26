//! Tests for the files in `records/`.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::Path;

use dispatchrr_core::PermanentId;
use dispatchrr_server_shell::extras::record_file::{
    KeptRecord, RecordFileError, read_records, record_file, write_records,
};
use serde_json::{Map, Value, json};

const BOXCAR: &str = "3m2vhcx4n7k2e";
const SHELF: &str = "3m2vhcz6r2s2e";

fn facts(value: Value) -> Map<String, Value> {
    serde_json::from_value(value).unwrap()
}

/// The home program has the car. Only Dispatch-R has the shelf.
fn records() -> BTreeMap<PermanentId, KeptRecord> {
    let boxcar = KeptRecord {
        key: Some("SP1234".to_owned()),
        last_known: facts(json!({ "road": "SP", "comment": null })),
        own: facts(json!({ "price": { "amount": "24.95", "currency": "USD" } })),
    };
    let shelf = KeptRecord {
        own: facts(json!({ "name": "Étagère" })),
        ..KeptRecord::default()
    };

    BTreeMap::from([
        (BOXCAR.parse().unwrap(), boxcar),
        (SHELF.parse().unwrap(), shelf),
    ])
}

fn written() -> Value {
    json!([
        {
            "id": BOXCAR,
            "record": {
                "key": "SP1234",
                "last_known": { "road": "SP", "comment": null },
                "own": { "price": { "amount": "24.95", "currency": "USD" } },
            },
        },
        {
            "id": SHELF,
            "record": { "last_known": {}, "own": { "name": "Étagère" } },
        },
    ])
}

#[test]
fn every_fact_of_a_record_is_written_and_read_back() {
    let json = write_records(&records()).unwrap();
    assert_eq!(serde_json::from_slice::<Value>(&json).unwrap(), written());
    assert!(json.ends_with(b"]\n"));
    assert_eq!(read_records(&json).unwrap(), records());
}

#[test]
fn each_type_of_record_has_its_own_file() {
    let people = Path::new("dispatch-r/records/people.json");
    assert_eq!(record_file("people"), people);
}

#[test]
fn a_second_record_with_the_same_id_is_reported() {
    let mut twice = written();
    twice[1]["id"] = json!(BOXCAR);

    let error = read_records(twice.to_string().as_bytes()).unwrap_err();
    assert!(matches!(error, RecordFileError::RepeatedId(id) if id == BOXCAR.parse().unwrap()));
    assert!(error.source().is_none());
    let message = error.to_string();
    assert!(message.contains(BOXCAR), "{message}");
}

#[test]
fn two_records_never_share_a_key() {
    let mut in_a_file = written();
    in_a_file[1]["record"]["key"] = json!("SP1234");
    let mut in_memory = records();
    let shelf: PermanentId = SHELF.parse().unwrap();
    in_memory.get_mut(&shelf).unwrap().key = Some("SP1234".to_owned());

    let refused_file = read_records(in_a_file.to_string().as_bytes()).unwrap_err();
    let refused_records = write_records(&in_memory).unwrap_err();

    for error in [refused_file, refused_records] {
        assert!(matches!(&error, RecordFileError::RepeatedKey(key) if key == "SP1234"));
        assert!(error.source().is_none());
        let message = error.to_string();
        assert!(message.contains("SP1234"), "{message}");
    }
}

#[test]
fn several_records_can_have_no_key() {
    let mut no_keys = records();

    for record in no_keys.values_mut() {
        record.key = None;
    }

    let json = write_records(&no_keys).unwrap();
    assert_eq!(read_records(&json).unwrap(), no_keys);
}

#[test]
fn a_file_that_could_lose_something_is_refused() {
    let mut beside_the_record = written();
    beside_the_record[0]["color"] = json!("red");
    let mut in_the_record = written();
    in_the_record[0]["record"]["color"] = json!("red");
    let mut no_own_facts = written();
    no_own_facts[0]["record"]["own"] = json!(null);
    let whole = written().to_string();
    let half = &whole[..whole.len() / 2];

    let unknown = [beside_the_record, in_the_record, no_own_facts].map(|file| file.to_string());
    let broken = ["", half, "{}"].map(str::to_owned);

    for contents in unknown.into_iter().chain(broken) {
        let error = read_records(contents.as_bytes()).unwrap_err();
        assert!(matches!(error, RecordFileError::Json(_)), "{contents}");
        assert!(error.source().is_some(), "{contents}");
    }
}
