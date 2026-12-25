//! These tests search the cars and locomotives of a made-up layout. See UI-19
//! and UI-38 in `docs/requirements/screens.md` for the rules of a search.

mod common;

use std::collections::BTreeMap;
use std::num::NonZeroU8;

use common::{dcc, equipment};
use dispatchrr_equipment::{
    CopyForm, DccRecord, EquipmentRecord, InventoryItem, LabelCodes, LayoutSettings, Place,
    PlaceSettings, Role,
};
use dispatchrr_equipment_server::{ITEMS_PER_PAGE, InventoryRecords, ItemSearch};

fn place(key: &str, name: &str, inside: Option<&str>) -> Place {
    Place {
        key: key.to_owned(),
        name: name.to_owned(),
        inside: inside.map(str::to_owned),
        track_type: None,
    }
}

fn items(cars: Vec<EquipmentRecord>, locomotives: Vec<EquipmentRecord>) -> Vec<InventoryItem> {
    let records = InventoryRecords {
        places: vec![
            place("1", "Pine Hollow", None),
            place("1s1", "Team track", Some("1")),
        ],
        cars,
        locomotives,
        dcc: Some(vec![dcc("Old Smoky", "D&RGW", "473")]),
        dcc_was_read: true,
    };
    records.items(None)
}

fn made_up() -> ItemSearch {
    let boxcar = EquipmentRecord {
        type_name: "Boxcar".to_owned(),
        color: "Red".to_owned(),
        owner: "Sam".to_owned(),
        comment: "Runs well".to_owned(),
        place: Some("1s1".to_owned()),
        ..equipment("car", "PHW", "100-0042")
    };
    let locomotive = EquipmentRecord {
        type_name: "Diesel".to_owned(),
        ..equipment("locomotive", "UP", "4014")
    };
    ItemSearch::new(items(vec![boxcar], vec![locomotive]))
}

fn codes_in_comments() -> LayoutSettings {
    LayoutSettings {
        label_codes: LabelCodes::InComment(NonZeroU8::MIN.saturating_add(3)),
        copy_form: CopyForm::Plain,
        places: BTreeMap::new(),
    }
}

fn a_page_and_three_more() -> ItemSearch {
    let cars = (0..ITEMS_PER_PAGE + 3)
        .map(|number| equipment(&number.to_string(), "PHW", &number.to_string()))
        .collect();
    ItemSearch::new(items(cars, Vec::new()))
}

fn numbers(search: &ItemSearch, query: &str) -> Vec<String> {
    let found = search.find(query, false, 1);
    let numbers = found.items.iter();
    numbers.map(|item| item.full_road_number.clone()).collect()
}

#[test]
fn road_and_number_are_found_however_they_are_typed() {
    let search = made_up();

    for query in ["UP 4014", "UP4014", "UP-4014", "4014 up"] {
        assert_eq!(numbers(&search, query), ["4014"], "{query}");
    }
}

#[test]
fn each_detail_of_an_item_is_searched() {
    let search = made_up();
    let queries = [
        "boxcar",
        "red",
        "sam",
        "runs well",
        "team track",
        "pine hollow",
    ];

    for query in queries {
        assert_eq!(numbers(&search, query), ["100-0042"], "{query}");
    }
}

// The key of the DCC record is the name of the locomotive, `Old Smoky`.
#[test]
fn a_locomotive_with_only_a_dcc_record_is_found_by_road_or_name() {
    let search = made_up();

    for query in ["d&rgw 473", "old smoky"] {
        assert_eq!(numbers(&search, query), ["473"], "{query}");
    }
}

#[test]
fn a_label_code_from_the_dcc_record_is_searched() {
    let locomotive = EquipmentRecord {
        dcc_key: Some("Loco 7".to_owned()),
        ..equipment("locomotive", "PHW", "7")
    };
    let decoder = DccRecord {
        comment: "0042".to_owned(),
        ..dcc("Loco 7", "PHW", "7")
    };
    let records = InventoryRecords {
        places: Vec::new(),
        cars: Vec::new(),
        locomotives: vec![locomotive],
        dcc: Some(vec![decoder]),
        dcc_was_read: true,
    };
    let search = ItemSearch::new(records.items(Some(&codes_in_comments())));

    assert_eq!(numbers(&search, "0042"), ["7"]);
}

fn workshop() -> ItemSearch {
    let on = |track: &str, number: &str| EquipmentRecord {
        place: Some(track.to_owned()),
        ..equipment(number, "PHW", number)
    };
    let records = InventoryRecords {
        places: vec![
            place("3", "Workshop", None),
            place("3s1", "Broken coupler", Some("3")),
            place("3s2", "Needs paint", Some("3")),
            place("3s3", "Bench", Some("3")),
        ],
        cars: vec![on("3s1", "301"), on("3s2", "302"), on("3s3", "303")],
        locomotives: Vec::new(),
        dcc: Some(Vec::new()),
        dcc_was_read: true,
    };
    let roles = [
        ("3", Role::Shop),
        ("3s1", Role::Fault),
        ("3s2", Role::Stage),
    ];
    let settings = LayoutSettings {
        label_codes: LabelCodes::Unused,
        copy_form: CopyForm::Plain,
        places: roles
            .into_iter()
            .map(|(key, role)| {
                let settings = PlaceSettings {
                    role: Some(role),
                    label_codes: None,
                };
                (key.to_owned(), settings)
            })
            .collect(),
    };
    ItemSearch::new(records.items(Some(&settings)))
}

#[test]
fn an_item_in_the_shop_is_found_by_its_shop_place() {
    let search = workshop();
    let found_by = [
        ("broken coupler", "301"),
        ("needs paint", "302"),
        ("bench", "303"),
        ("workshop bench", "303"),
    ];

    for (query, number) in found_by {
        assert_eq!(numbers(&search, query), [number], "{query}");
    }
}

#[test]
fn the_name_of_the_shop_finds_every_item_in_it() {
    assert_eq!(numbers(&workshop(), "workshop"), ["301", "302", "303"]);
}

#[test]
fn a_long_list_comes_one_page_at_a_time() {
    let search = a_page_and_three_more();

    let first = search.find("phw", false, 1);
    let second = search.find("phw", false, 2);

    assert_eq!(first.items.len(), ITEMS_PER_PAGE);
    assert_eq!(second.items.len(), 3);
    assert_eq!(second.items[0].full_road_number, ITEMS_PER_PAGE.to_string());
    assert_eq!([first.page, second.page], [1, 2]);
    assert_eq!([first.total, second.total], [ITEMS_PER_PAGE + 3; 2]);
}

#[test]
fn a_page_past_the_end_gives_the_last_page() {
    let search = a_page_and_three_more();

    let found = search.find("phw", false, 3);

    assert_eq!(found.page, 2);
    assert_eq!(found.items.len(), 3);
}

#[test]
fn page_zero_gives_the_first_page() {
    let search = a_page_and_three_more();

    let found = search.find("phw", false, 0);

    assert_eq!(found.page, 1);
    assert_eq!(found.items[0].full_road_number, "0");
}

#[test]
fn a_search_with_no_matches_has_one_empty_page() {
    let search = made_up();
    let found = search.find("caboose", false, 4);

    assert_eq!(found.page, 1);
    assert_eq!(found.items.len(), 0);
    assert_eq!(found.total, 0);
}

#[test]
fn an_empty_query_finds_every_item() {
    assert_eq!(made_up().find("", false, 1).total, 3);
}

// Without `still_to_label`, the first page holds only items that already have a
// label code. The one item without a code is on the second page.
#[test]
fn still_to_label_lists_only_the_items_without_a_label_code() {
    let mut cars: Vec<_> = (0..ITEMS_PER_PAGE)
        .map(|number| EquipmentRecord {
            comment: "0042".to_owned(),
            ..equipment(&number.to_string(), "PHW", &number.to_string())
        })
        .collect();
    cars.push(equipment("unlabeled", "PHW", "999"));
    let records = InventoryRecords {
        places: Vec::new(),
        cars,
        locomotives: Vec::new(),
        dcc: Some(Vec::new()),
        dcc_was_read: true,
    };
    let search = ItemSearch::new(records.items(Some(&codes_in_comments())));

    let found = search.find("phw", true, 1);

    let numbers = found.items.iter().map(|item| &item.full_road_number);
    assert_eq!(numbers.collect::<Vec<_>>(), ["999"]);
    assert_eq!(found.total, 1);
}

// This test uses 13,000 cars and 5,000 locomotives. ARCH-8 in
// `docs/REQUIREMENTS.md` gives those numbers.
#[test]
fn the_largest_layout_is_searched_and_paged() {
    let numbered = |count: usize, road: &str| {
        (0..count)
            .map(|number| equipment(&format!("{road}{number}"), road, &number.to_string()))
            .collect()
    };
    let search = ItemSearch::new(items(numbered(13_000, "PHW"), numbered(5_000, "UP")));

    assert_eq!(search.find("", false, 1).total, 18_001);
    assert_eq!(numbers(&search, "UP4999"), ["4999"]);
    let last_page = search.find("phw", false, 13_000 / ITEMS_PER_PAGE);
    assert_eq!(last_page.items.len(), ITEMS_PER_PAGE);
    assert_eq!(last_page.total, 13_000);
}
