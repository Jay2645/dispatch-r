//! These tests link and count made-up cars and locomotives. In some tests, an
//! equipment entry names a DCC record.

use dispatchrr_equipment::{LinkEntry, RoadNumber, count_locomotives, link_records};

// A road name, a road number, and the key of the DCC record.
type Entry<'a> = (&'a str, &'a str, Option<&'a str>);

struct Found {
    // Each pair holds the index of an equipment entry and the index of its DCC
    // entry.
    pairs: Vec<(usize, usize)>,
    unread: Vec<usize>,
    count: usize,
}

fn link(locomotives: &[Entry<'_>], dcc: &[Entry<'_>], dcc_was_read: bool) -> Found {
    link_with_cars(&[], locomotives, dcc, dcc_was_read)
}

// Puts the cars first in the list of equipment entries, and then adds the
// locomotives.
fn link_with_cars(
    cars: &[Entry<'_>],
    locomotives: &[Entry<'_>],
    dcc: &[Entry<'_>],
    dcc_was_read: bool,
) -> Found {
    let numbers = |entries: &[Entry<'_>]| -> Vec<_> {
        let numbers = entries.iter().map(|(_, number, _)| *number);
        numbers.map(RoadNumber::with_base).collect()
    };
    let (car_numbers, locomotive_numbers) = (numbers(cars), numbers(locomotives));
    let dcc_numbers = numbers(dcc);
    let mut equipment = entries(cars, &car_numbers, true);
    equipment.extend(entries(locomotives, &locomotive_numbers, false));
    let dcc = entries(dcc, &dcc_numbers, false);
    let mut links = link_records(&equipment, &dcc, dcc_was_read);
    links.unread.sort_unstable();
    let pairs = links.pairs.iter().map(|link| (link.equipment, link.dcc));
    let mut pairs: Vec<_> = pairs.collect();
    pairs.sort_unstable();

    Found {
        pairs,
        unread: links.unread,
        count: count_locomotives(&equipment, &dcc, dcc_was_read),
    }
}

fn entries<'a>(
    entries: &[Entry<'a>],
    numbers: &'a [RoadNumber],
    is_car: bool,
) -> Vec<LinkEntry<'a>> {
    let entries = entries.iter().zip(numbers);
    entries
        .map(|(&(road, number, dcc_key), parts)| LinkEntry {
            road,
            number,
            parts,
            dcc_key,
            is_car,
        })
        .collect()
}

#[test]
fn a_key_links_two_entries_with_nothing_else_in_common() {
    for (road, number) in [("", "10"), ("", ""), ("SP", "2650")] {
        let equipment = [(road, number, Some("Old 10"))];
        let dcc = [("PHW", "7", Some("Old 7")), ("PHW", "11", Some("Old 10"))];
        let found = link(&equipment, &dcc, true);
        assert_eq!(found.pairs, [(0, 1)]);
        assert_eq!(found.count, 2);
    }
}

#[test]
fn entries_linked_by_key_are_not_linked_again_by_road_number() {
    // The first equipment entry is linked by its key, and the second equipment
    // entry is linked by its road number.
    let equipment = [("PHW", "10", Some("Old 11")), ("PHW", "10", None)];
    let dcc = [("PHW", "11", Some("Old 11")), ("PHW", "10", Some("Old 10"))];
    let found = link(&equipment, &dcc, true);
    assert_eq!(found.pairs, [(0, 0), (1, 1)]);
    assert_eq!(found.count, 2);

    let equipment = [("PHW", "12", Some("Old 10")), ("PHW", "10", None)];
    let found = link(&equipment, &dcc, true);
    assert_eq!(found.pairs, [(0, 1)]);
    assert_eq!(found.count, 3);
}

#[test]
fn entries_are_linked_by_road_number_if_no_dcc_record_has_the_key() {
    let equipment = [("PHW", "10", Some("Gone")), ("PHW", "12", Some("Gone"))];
    let dcc = [("PHW", "10", Some("Old 10"))];
    let found = link(&equipment, &dcc, true);
    assert_eq!(found.pairs, [(0, 0)]);
    assert_eq!(found.unread, [0; 0]);
    assert_eq!(found.count, 2);
}

#[test]
fn a_key_can_belong_to_a_record_that_could_not_be_read() {
    let equipment = [
        ("PHW", "10", Some("Old 10")),
        ("PHW", "11", Some("New 11")),
        ("PHW", "12", None),
    ];
    let found = link(&equipment, &[], false);
    assert_eq!(found.pairs, []);
    assert_eq!(found.unread, [0, 1]);
    assert_eq!(found.count, 3);

    // These DCC records are from an earlier read. Someone added `New 11` after
    // that.
    let copy = [("PHW", "10", Some("Old 10")), ("PHW", "11", Some("Old 11"))];
    let found = link(&equipment, &copy, false);
    assert_eq!(found.pairs, [(0, 0)]);
    assert_eq!(found.unread, [1]);
    assert_eq!(found.count, 4);
}

#[test]
fn two_locomotives_with_the_same_key_are_not_linked() {
    let equipment = [
        ("PHW", "10", Some("Old 10")),
        ("PHW", "11", Some("Old 10")),
        ("PHW", "12", None),
    ];
    let dcc = [
        ("PHW", "10", Some("Old 10")),
        ("PHW", "11", Some("Old 11")),
        ("PHW", "12", Some("Old 12")),
    ];
    let found = link(&equipment, &dcc, true);
    assert_eq!(found.pairs, [(2, 2)]);
    assert_eq!(found.unread, [0; 0]);
    assert_eq!(found.count, 3);

    let found = link(&equipment, &[], false);
    assert_eq!(found.pairs, []);
    assert_eq!(found.unread, [0, 1]);
}

#[test]
fn a_shared_key_gives_the_lowest_possible_count() {
    let equipment = [("PHW", "10", Some("Old 10")), ("PHW", "11", Some("Old 10"))];
    let dcc = [("PHW", "10", Some("Old 10")), ("PHW", "11", Some("Old 11"))];
    let found = link(&equipment, &dcc, true);
    assert_eq!(found.pairs, []);
    assert_eq!(found.count, 2);
}

#[test]
fn locomotives_with_the_same_key_can_match_without_road_numbers() {
    let equipment = [("X", "1", Some("K")), ("Y", "2", Some("K"))];
    let dcc = [("Z", "3", Some("K"))];
    let found = link(&equipment, &dcc, true);
    assert_eq!(found.pairs, []);
    assert_eq!(found.count, 2);

    let equipment = [("", "", Some("K")), ("", "", Some("K"))];
    let dcc = [("", "", Some("K"))];
    assert_eq!(link(&equipment, &dcc, true).count, 2);
}

#[test]
fn a_dcc_entry_named_by_several_entries_is_not_linked_by_road_number() {
    let equipment = [
        ("PHW", "11", Some("Old 10")),
        ("PHW", "12", Some("Old 10")),
        ("PHW", "10", None),
    ];
    let dcc = [("PHW", "10", Some("Old 10"))];
    let found = link(&equipment, &dcc, true);
    assert_eq!(found.pairs, []);
    assert_eq!(found.count, 3);
}

#[test]
fn a_car_is_linked_by_key() {
    let cars = [("PHW", "300", Some("Caboose")), ("PHW", "301", Some("New"))];
    let dcc = [("", "", Some("Caboose")), ("PHW", "10", Some("Old 10"))];
    let found = link_with_cars(&cars, &[("PHW", "10", None)], &dcc, true);
    assert_eq!(found.pairs, [(0, 0), (2, 1)]);
    assert_eq!(found.unread, [0; 0]);

    let found = link_with_cars(&cars, &[], &dcc, false);
    assert_eq!(found.pairs, [(0, 0)]);
    assert_eq!(found.unread, [1]);
}

#[test]
fn the_road_number_of_a_car_does_not_matter() {
    let dcc = [("PHW", "10", Some("Old 10")), ("PHW", "11", Some("Old 11"))];
    let cars = [("PHW", "10", None), ("PHW", "11", Some("Gone"))];
    let found = link_with_cars(&cars, &[], &dcc, true);
    assert_eq!(found.pairs, []);
    assert_eq!(found.count, 2);

    let locomotives = [("PHW", "10", None), ("", "11", None)];
    let found = link_with_cars(&cars, &locomotives, &dcc, true);
    assert_eq!(found.pairs, [(2, 0)]);
    assert_eq!(found.count, 2);
}

#[test]
fn cars_and_locomotives_with_the_same_key_are_not_linked() {
    let car = ("PHW", "300", Some("Old 10"));
    let locomotive = ("PHW", "10", Some("Old 10"));
    let dcc = [("PHW", "10", Some("Old 10"))];
    let cases = [
        (vec![car, car], vec![]),
        (vec![car], vec![locomotive]),
        (vec![car], vec![locomotive, locomotive]),
    ];

    for (cars, locomotives) in cases {
        let found = link_with_cars(&cars, &locomotives, &dcc, true);
        assert_eq!(found.pairs, []);
        assert_eq!(found.unread, [0; 0]);

        let found = link_with_cars(&cars, &locomotives, &[], false);
        assert_eq!(found.pairs, []);
        assert_eq!(
            found.unread,
            (0..cars.len() + locomotives.len()).collect::<Vec<_>>()
        );
    }
}

#[test]
fn a_dcc_entry_that_a_car_names_does_not_count_as_a_locomotive() {
    let dcc = [
        ("PHW", "10", Some("Caboose")),
        ("PHW", "11", Some("Old 11")),
    ];
    let cars = [("PHW", "300", Some("Caboose"))];
    let found = link_with_cars(&cars, &[], &dcc, true);
    assert_eq!(found.count, 1);

    let found = link_with_cars(&cars, &[("PHW", "10", None)], &dcc, true);
    assert_eq!(found.pairs, [(0, 0)]);
    assert_eq!(found.count, 2);
}

#[test]
fn a_locomotive_counts_when_it_names_the_dcc_entry_of_a_car() {
    let car = ("PHW", "300", Some("Old 10"));
    let locomotive = ("PHW", "10", Some("Old 10"));
    let dcc = [("PHW", "10", Some("Old 10"))];
    let cases = [
        (vec![car, car], vec![], 0),
        (vec![car], vec![locomotive], 1),
        (vec![car], vec![locomotive, locomotive], 2),
    ];

    for (cars, locomotives, count) in cases {
        for (dcc, dcc_was_read) in [(dcc.as_slice(), true), (&[], false)] {
            let found = link_with_cars(&cars, &locomotives, dcc, dcc_was_read);
            assert_eq!(found.count, count);
        }
    }
}

#[test]
fn a_locomotive_that_names_the_dcc_entry_of_a_car_can_match_another_entry() {
    let cars = [("PHW", "300", Some("Old 10"))];
    let locomotives = [("PHW", "11", Some("Old 10"))];
    let dcc = [("PHW", "10", Some("Old 10")), ("PHW", "11", Some("Old 11"))];
    let found = link_with_cars(&cars, &locomotives, &dcc, true);
    assert_eq!(found.pairs, []);
    assert_eq!(found.count, 1);
}
