//! These tests search made-up cars and locomotives. See UI-19 and UI-38 in
//! `docs/requirements/screens.md` for the rules of a search.

use dispatchrr_equipment::{
    InventoryItem, ItemKeys, ItemPlace, NamedPlace, RecordKeys, RoadNumber, ShopState,
};
use dispatchrr_inventory::ITEMS_PER_PAGE;
use dispatchrr_inventory_server::ItemSearch;

fn item(road: &str, number: &str) -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Car(RecordKeys::Equipment(String::new())),
        dcc_unreadable: false,
        road_name: road.to_owned(),
        full_road_number: number.to_owned(),
        type_name: String::new(),
        road_number: RoadNumber::with_base(number),
        label_code: None,
        needs_label_code: false,
        place: None,
        location_unknown: false,
        role: None,
        shop: None,
        out_of_service: false,
        owner: String::new(),
        color: String::new(),
        comment: String::new(),
    }
}

fn track(name: &str, location: &str) -> ItemPlace {
    let named = |name: &str| NamedPlace {
        key: String::new(),
        name: name.to_owned(),
    };
    ItemPlace {
        place: named(name),
        inside: vec![named(location)],
    }
}

fn numbered(count: usize, road: &str) -> Vec<InventoryItem> {
    (0..count)
        .map(|number| item(road, &number.to_string()))
        .collect()
}

fn a_page_and_three_more() -> ItemSearch {
    ItemSearch::new(numbered(ITEMS_PER_PAGE + 3, "PHW"))
}

fn numbers(search: &ItemSearch, query: &str) -> Vec<String> {
    let found = search.find(query, false, 1);
    let numbers = found.items.iter();
    numbers.map(|item| item.full_road_number.clone()).collect()
}

#[test]
fn road_and_number_are_found_however_they_are_typed() {
    let search = ItemSearch::new(vec![item("PHW", "100"), item("UP", "4014")]);

    for query in ["UP 4014", "UP4014", "UP-4014", "4014 up"] {
        assert_eq!(numbers(&search, query), ["4014"], "{query}");
    }
}

#[test]
fn each_detail_of_an_item_is_searched() {
    let boxcar = InventoryItem {
        type_name: "Boxcar".to_owned(),
        place: Some(track("Team track", "Pine Hollow")),
        owner: "Sam".to_owned(),
        color: "Red".to_owned(),
        comment: "Runs well".to_owned(),
        ..item("PHW", "100")
    };
    let search = ItemSearch::new(vec![boxcar, item("UP", "4014")]);
    let queries = [
        "boxcar",
        "red",
        "sam",
        "runs well",
        "team track",
        "pine hollow",
    ];

    for query in queries {
        assert_eq!(numbers(&search, query), ["100"], "{query}");
    }
}

// The key of the DCC record is the name of the locomotive, `Old Smoky`.
#[test]
fn a_locomotive_with_only_a_dcc_record_is_found_by_road_or_name() {
    let locomotive = InventoryItem {
        keys: ItemKeys::Locomotive(RecordKeys::Dcc("Old Smoky".to_owned())),
        ..item("D&RGW", "473")
    };
    let search = ItemSearch::new(vec![item("UP", "4014"), locomotive]);

    for query in ["d&rgw 473", "old smoky"] {
        assert_eq!(numbers(&search, query), ["473"], "{query}");
    }
}

#[test]
fn a_label_code_is_searched() {
    let labeled = InventoryItem {
        label_code: Some("0042".to_owned()),
        ..item("PHW", "7")
    };
    let search = ItemSearch::new(vec![item("PHW", "8"), labeled]);

    assert_eq!(numbers(&search, "0042"), ["7"]);
}

fn workshop() -> ItemSearch {
    let in_shop = |number: &str, shop: ShopState| InventoryItem {
        shop: Some(shop),
        ..item("PHW", number)
    };
    let coupler = track("Broken coupler", "Workshop");
    let paint = track("Needs paint", "Workshop");
    let bench = track("Bench", "Workshop");
    ItemSearch::new(vec![
        in_shop("301", ShopState::Fault(coupler)),
        in_shop("302", ShopState::Stage(paint)),
        in_shop("303", ShopState::Other(bench)),
    ])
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
    let search = a_page_and_three_more();
    let found = search.find("caboose", false, 4);

    assert_eq!(found.page, 1);
    assert_eq!(found.items.len(), 0);
    assert_eq!(found.total, 0);
}

#[test]
fn an_empty_query_finds_every_item() {
    let search = a_page_and_three_more();
    assert_eq!(search.find("", false, 1).total, ITEMS_PER_PAGE + 3);
}

// Only one item needs a label code. If the search ignored `still_to_label`,
// that item would be on the second page.
#[test]
fn still_to_label_lists_only_the_items_that_need_a_label_code() {
    let mut items = numbered(ITEMS_PER_PAGE, "PHW");
    items.push(InventoryItem {
        needs_label_code: true,
        ..item("PHW", "999")
    });
    let search = ItemSearch::new(items);

    let found = search.find("phw", true, 1);

    let numbers = found.items.iter().map(|item| &item.full_road_number);
    assert_eq!(numbers.collect::<Vec<_>>(), ["999"]);
    assert_eq!(found.total, 1);
}

// See ARCH-8 in `docs/REQUIREMENTS.md` for the size of the largest layout.
#[test]
fn the_largest_layout_is_searched_and_paged() {
    let (cars, locomotives) = (13_000, 5_000);
    let mut items = numbered(cars, "PHW");
    items.extend(numbered(locomotives, "UP"));
    let search = ItemSearch::new(items);
    let last_locomotive = (locomotives - 1).to_string();

    assert_eq!(search.find("", false, 1).total, cars + locomotives);
    assert_eq!(
        numbers(&search, &format!("UP{last_locomotive}")),
        [last_locomotive]
    );
    let last_full_page = search.find("phw", false, cars / ITEMS_PER_PAGE);
    assert_eq!(last_full_page.items.len(), ITEMS_PER_PAGE);
    assert_eq!(last_full_page.total, cars);
}
