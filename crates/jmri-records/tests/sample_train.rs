//! Reads the sample railroad in `tests/layouts/sample_train.jmri`. To make it,
//! we ran `build_train.py` in [JMRI](https://www.jmri.org/) on the railroad
//! from `tests/layouts/sample.jmri`. The script moves one boxcar and builds a
//! train. The train has not left yet. The tests for `sample.jmri` itself are in
//! `tests/sample_railroad.rs`.

use jmri_records::{Place, RollingStock, TrainStatus, read_cars, read_locomotives};

const CARS: &[u8] = include_bytes!("layouts/sample_train.jmri/operations/OperationsCarRoster.xml");
const LOCOMOTIVES: &[u8] =
    include_bytes!("layouts/sample_train.jmri/operations/OperationsEngineRoster.xml");
const CARS_BEFORE: &[u8] = include_bytes!("layouts/sample.jmri/operations/OperationsCarRoster.xml");
const LOCOMOTIVES_BEFORE: &[u8] =
    include_bytes!("layouts/sample.jmri/operations/OperationsEngineRoster.xml");

fn set_train(common: &RollingStock, train: &mut TrainStatus, on_mill_job: &[&str]) {
    let on_train = on_mill_job.contains(&common.key().as_str());
    let train_name = if on_train { "Mill job" } else { "" };
    train.train_id = on_train.then(|| "1".to_owned());
    train.train_name = String::from(train_name);
    train.destination_id = on_train.then(|| "2".to_owned());
    train.destination_track_id = on_train.then(|| "2s1".to_owned());
}

#[test]
fn every_car_is_where_it_stands_with_its_load_and_train() {
    let mut expected = read_cars(CARS_BEFORE).unwrap();
    let boxcar = &mut expected.entries[3].common;
    assert_eq!(boxcar.key(), "PHW200");
    boxcar.place = Some(Place {
        location_id: "1".to_owned(),
        track_id: Some("1s2".to_owned()),
    });

    for car in &mut expected.entries {
        set_train(&car.common, &mut car.train, &["C&E101", "C&E102", "PHW200"]);
    }

    assert_eq!(read_cars(CARS).unwrap(), expected);
}

#[test]
fn every_locomotive_is_where_it_stands_with_its_train() {
    let mut expected = read_locomotives(LOCOMOTIVES_BEFORE).unwrap();

    for locomotive in &mut expected.entries {
        set_train(
            &locomotive.common,
            &mut locomotive.train,
            &["PHW10", "PHW10B"],
        );
    }

    assert_eq!(read_locomotives(LOCOMOTIVES).unwrap(), expected);
}
