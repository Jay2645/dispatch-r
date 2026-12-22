//! Reads the sample railroad in `tests/layouts/sample_train.jmri`. To make it,
//! we ran `build_train.py` in [JMRI](https://www.jmri.org/) on the railroad
//! from `tests/layouts/sample.jmri`. The script moves one boxcar and builds a
//! train. The train has not left yet. The tests for `sample.jmri` itself are in
//! `tests/sample_railroad.rs`.

use model_railroad_records::{read_cars, read_locomotives};

const CARS: &[u8] = include_bytes!("layouts/sample_train.jmri/operations/OperationsCarRoster.xml");
const LOCOMOTIVES: &[u8] =
    include_bytes!("layouts/sample_train.jmri/operations/OperationsEngineRoster.xml");
const CARS_BEFORE: &[u8] = include_bytes!("layouts/sample.jmri/operations/OperationsCarRoster.xml");
const LOCOMOTIVES_BEFORE: &[u8] =
    include_bytes!("layouts/sample.jmri/operations/OperationsEngineRoster.xml");

#[test]
fn every_car_is_where_it_stands_with_the_load_it_has_now() {
    let mut expected = read_cars(CARS_BEFORE).unwrap();
    let boxcar = &mut expected.entries[3].common;
    assert_eq!(boxcar.key(), "PHW200");
    boxcar.location_id = Some("1".to_owned());
    boxcar.track_id = Some("1s2".to_owned());

    assert_eq!(read_cars(CARS).unwrap(), expected);
}

#[test]
fn every_locomotive_is_where_it_stands() {
    let expected = read_locomotives(LOCOMOTIVES_BEFORE).unwrap();
    assert_eq!(read_locomotives(LOCOMOTIVES).unwrap(), expected);
}
