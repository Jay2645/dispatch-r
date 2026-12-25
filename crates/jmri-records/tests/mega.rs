//! Reads the made-up railroad in `tests/layouts/mega.jmri`, which is the size
//! of Miniatur Wunderland. [JMRI](https://www.jmri.org/) made the railroad by
//! running the script `make_railroad.py` in that folder. The expected values
//! come from the script.

use jmri_records::{
    RollingStock, RosterAddress, read_cars, read_locations, read_locomotives, read_roster,
};

const LOCATIONS: &[u8] =
    include_bytes!("layouts/mega.jmri/operations/OperationsLocationRoster.xml");
const CARS: &[u8] = include_bytes!("layouts/mega.jmri/operations/OperationsCarRoster.xml");
const LOCOMOTIVES: &[u8] =
    include_bytes!("layouts/mega.jmri/operations/OperationsEngineRoster.xml");
const ROSTER: &[u8] = include_bytes!("layouts/mega.jmri/roster.xml");

const ROADS: [&str; 5] = ["BVN", "C&E", "EAM", "LKR", "PHW"];
const TOWNS: usize = 250;

type Entry = (String, String, Option<String>, Option<String>);

/// Lists the cars or locomotives that the script added to the railroad, sorted
/// alphabetically. Each entry has the road, number, location ID, and track ID.
fn added_by_script(count: usize, first_number: usize) -> Vec<Entry> {
    let mut added: Vec<_> = (0..count)
        .zip(ROADS.iter().cycle())
        .map(|(index, road)| {
            let town = index % TOWNS + 1;
            let yard = index / TOWNS % 2 + 1;
            (
                (*road).to_owned(),
                (first_number + index).to_string(),
                Some(town.to_string()),
                Some(format!("{town}s{yard}")),
            )
        })
        .collect();
    added.sort();
    added
}

fn found(stock: impl Iterator<Item = RollingStock>) -> Vec<Entry> {
    let mut found: Vec<_> = stock
        .map(|item| {
            let (location_id, track_id) = match item.place {
                Some(place) => (Some(place.location_id), place.track_id),
                None => (None, None),
            };

            (item.road_name, item.road_number, location_id, track_id)
        })
        .collect();
    found.sort();
    found
}

#[test]
fn every_car_is_read_once_and_is_where_it_stands() {
    let cars = read_cars(CARS).unwrap();
    assert_eq!(cars.duplicates, []);
    let found = found(cars.entries.into_iter().map(|car| car.common));
    assert_eq!(found, added_by_script(13_000, 10_000));
}

#[test]
fn every_locomotive_is_read_once_and_is_where_it_stands() {
    let locomotives = read_locomotives(LOCOMOTIVES).unwrap();
    assert_eq!(locomotives.duplicates, []);
    let found = found(locomotives.entries.into_iter().map(|engine| engine.common));
    assert_eq!(found, added_by_script(5_000, 5_000));
}

#[test]
fn every_roster_entry_is_read_with_its_address() {
    let mut found: Vec<_> = read_roster(ROSTER)
        .unwrap()
        .into_iter()
        .map(|entry| (entry.road_number, entry.road_name, entry.address))
        .collect();
    found.sort_by(|left, right| left.0.cmp(&right.0));

    let expected: Vec<_> = (5000..10_000)
        .zip(ROADS.iter().cycle())
        .map(|(number, road)| {
            let address = match number {
                5000..5100 => RosterAddress::Short(number - 4999),
                _ => RosterAddress::Long(number),
            };

            (number.to_string(), (*road).to_owned(), Some(address))
        })
        .collect();
    assert_eq!(found, expected);
}

#[test]
fn every_town_is_read_with_its_tracks() {
    let mut locations = read_locations(LOCATIONS).unwrap();
    locations.sort_by_key(|location| location.id.parse::<usize>().unwrap());
    assert_eq!(locations.len(), TOWNS);

    for (location, number) in locations.iter().zip(1..) {
        assert_eq!(location.name, format!("Town {number}"));
        let tracks: Vec<_> = location.tracks.iter().map(|track| &*track.name).collect();
        assert_eq!(tracks, ["Yard 1", "Yard 2", "Interchange", "Dock", "Mill"]);
    }
}
