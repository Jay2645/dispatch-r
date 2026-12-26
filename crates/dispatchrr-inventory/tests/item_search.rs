//! These tests search made-up cars and locomotives. See UI-19 and UI-38 in
//! `docs/requirements/screens.md` for the rules of a search.

use std::collections::HashMap;

use dispatchrr_equipment::{
    CommonDetails, CommonType, InventoryItem, ItemKeys, ItemPlace, ModelDetails, NamedPlace,
    RecordKeys, RoadNumber, ShopState,
};
use dispatchrr_inventory::{ITEMS_PER_PAGE, ItemSearch};

fn item(road: &str, number: &str) -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Car(RecordKeys::Equipment(String::new())),
        dcc_unreadable: false,
        road_number: RoadNumber::with_base(number),
        label_code: None,
        needs_label_code: false,
        place: None,
        role: None,
        shop: None,
        details: ModelDetails {
            common: CommonDetails {
                road_name: road.to_owned(),
                full_road_number: number.to_owned(),
                ..CommonDetails::default()
            },
            ..ModelDetails::default()
        },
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
    ItemSearch::new(numbered(ITEMS_PER_PAGE + 3, "PHW"), &[])
}

fn numbers(search: &ItemSearch, query: &str) -> Vec<String> {
    let found = search.find(query, false, 1);
    let numbers = found.items.iter();
    numbers
        .map(|item| item.details.common.full_road_number.clone())
        .collect()
}

fn cars_of(roads: &[&str], layout_railroads: &[Vec<String>]) -> ItemSearch {
    let numbered = roads.iter().zip(1..);
    let cars = numbered.map(|(road, number): (_, u32)| item(road, &number.to_string()));
    ItemSearch::new(cars.collect(), layout_railroads)
}

fn railroad(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn a_railroad_is_found_by_its_other_names() {
    let search = cars_of(&["ATSF", "SP", "PRR"], &[]);
    let found_by = [
        ("santa fe", "1"),
        ("santa fe 1", "1"),
        ("espee", "2"),
        ("Espee2", "2"),
        ("pennsy", "3"),
        ("Pennsy-3", "3"),
    ];

    for (query, number) in found_by {
        assert_eq!(numbers(&search, query), [number], "{query}");
    }
}

// `names.txt` lists `RBOX` and `TBOX` on one line, as marks of TTX Company. A
// TBOX car and an RBOX car are still two cars.
#[test]
fn a_reporting_mark_finds_only_the_cars_that_carry_it() {
    let search = cars_of(&["TBOX", "RBOX", "CNW"], &[]);
    let found_by = [("tbox", "1"), ("rbox", "2"), ("C&NW", "3")];

    for (query, number) in found_by {
        assert_eq!(numbers(&search, query), [number], "{query}");
    }
}

#[test]
fn a_mark_typed_in_small_letters_in_a_record_is_still_a_mark() {
    let search = cars_of(&["tbox", "RBOX"], &[]);

    assert_eq!(numbers(&search, "rbox"), ["2"]);
}

#[test]
fn a_company_name_finds_the_cars_of_all_its_marks() {
    let search = cars_of(&["TBOX", "RBOX", "CNW"], &[]);

    assert_eq!(numbers(&search, "TTX Company"), ["1", "2"]);
}

#[test]
fn a_mark_finds_a_car_whose_road_is_written_as_a_name() {
    let search = cars_of(&["Santa Fe", "Espee"], &[]);

    assert_eq!(numbers(&search, "ATSF"), ["1"]);
    assert_eq!(numbers(&search, "SP2"), ["2"]);
}

// `names.txt` gives the Bay of Quinte Railway the nickname `BoQ`. The nickname
// is as short as a reporting mark.
#[test]
fn a_short_nickname_is_not_taken_for_a_reporting_mark() {
    assert_eq!(numbers(&cars_of(&["BQ"], &[]), "BoQ"), ["1"]);
}

// `names.txt` gives the line `NICD` two long names, and neither name has the
// words of the other.
#[test]
fn each_long_name_of_a_railroad_is_searched() {
    let search = cars_of(&["NICD"], &[]);

    for query in ["South Shore", "Northern Indiana"] {
        assert_eq!(numbers(&search, query), ["1"], "{query}");
    }
}

#[test]
fn a_long_name_is_found_when_its_words_are_joined() {
    let search = cars_of(&["NH", "NW"], &[]);
    let found_by = [
        ("newhaven", "1"),
        ("New-Haven", "1"),
        ("Norfolk&Western", "2"),
    ];

    for (query, number) in found_by {
        assert_eq!(numbers(&search, query), [number], "{query}");
    }
}

// `names.txt` gives the Canadian National the mark `CN`. A layout can add one
// more.
#[test]
fn a_mark_that_a_layout_adds_is_searched() {
    let third_mark = [railroad(&["CN", "XYZ"])];

    assert_eq!(numbers(&cars_of(&["CN"], &third_mark), "XYZ"), ["1"]);
}

// `names.txt` lists each of these short names after the railroad's main name,
// so none of them is a reporting mark.
#[test]
fn a_short_other_name_finds_the_car_that_carries_the_mark() {
    let search = cars_of(&["LI", "CN", "CP", "WE"], &[]);
    let found_by = [("LIRR1", "1"), ("CNR2", "2"), ("CPR3", "3"), ("W&LE4", "4")];

    for (query, number) in found_by {
        assert_eq!(numbers(&search, query), [number], "{query}");
    }
}

#[test]
fn a_nickname_that_a_layout_adds_keeps_the_marks_apart() {
    let nickname = [railroad(&["RBOX", "Railbox"])];
    let search = cars_of(&["TBOX", "RBOX"], &nickname);

    assert_eq!(numbers(&search, "rbox"), ["2"]);
}

#[test]
fn marks_that_a_layout_lists_together_find_the_same_cars() {
    let together = [railroad(&["TBOX", "RBOX"])];
    let search = cars_of(&["TBOX", "RBOX"], &together);

    assert_eq!(numbers(&search, "rbox"), ["1", "2"]);
}

#[test]
fn a_layout_can_add_its_own_railroad() {
    let spsf = [railroad(&["SPSF", "Southern Pacific Santa Fe"])];
    let query = "southern pacific santa fe";

    assert_eq!(numbers(&cars_of(&["SPSF"], &spsf), query), ["1"]);
    assert_eq!(numbers(&cars_of(&["SPSF"], &[]), query).len(), 0);
}

#[test]
fn a_name_that_a_layout_adds_also_finds_the_listed_mark() {
    let nickname = [railroad(&["Santa Fe", "Warbonnet"])];

    assert_eq!(numbers(&cars_of(&["ATSF"], &nickname), "warbonnet"), ["1"]);
    assert_eq!(numbers(&cars_of(&["ATSF"], &[]), "warbonnet").len(), 0);
}

#[test]
fn an_ampersand_and_the_word_and_find_each_other() {
    let disneyland = [railroad(&["SF&D", "Santa Fe and Disneyland"])];
    let search = cars_of(&["SF&D", "SF and D"], &disneyland);
    let queries = [
        "SF&D",
        "SF and D",
        "santa fe and disneyland",
        "santa fe & disneyland",
    ];

    for query in queries {
        assert_eq!(numbers(&search, query), ["1", "2"], "{query}");
    }

    assert_eq!(numbers(&search, "SF&D-2"), ["2"]);
    assert_eq!(numbers(&cars_of(&["SF&D"], &[]), "SF and D"), ["1"]);
}

#[test]
fn road_and_number_are_found_however_they_are_typed() {
    let search = ItemSearch::new(vec![item("PHW", "100"), item("UP", "4014")], &[]);

    for query in ["UP 4014", "UP4014", "UP-4014", "4014 up"] {
        assert_eq!(numbers(&search, query), ["4014"], "{query}");
    }
}

#[test]
fn each_detail_of_an_item_is_searched() {
    let mut boxcar = item("PHW", "100");
    boxcar.details.type_name = String::from("Boxcar");
    boxcar.details.common.owner = String::from("Sam");
    boxcar.details.color = String::from("Red");
    boxcar.details.common.comment = String::from("Runs well");
    boxcar.place = Some(track("Team track", "Pine Hollow"));
    let search = ItemSearch::new(vec![boxcar, item("UP", "4014")], &[]);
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

#[test]
fn a_car_is_found_by_the_readable_name_and_the_short_name_of_its_type() {
    let mut hopper = item("PHW", "100");
    hopper.details.type_name = String::from("HopCoal");
    hopper.details.common_type = Some(CommonType::CoalHopper);
    let names = HashMap::from([(CommonType::CoalHopper, "Coal Hopper".to_owned())]);
    let search = ItemSearch::new(vec![hopper, item("UP", "4014")], &[]).with_type_names(names);

    for query in ["coal hopper", "coal", "HopCoal"] {
        assert_eq!(numbers(&search, query), ["100"], "{query}");
    }
}

#[test]
fn a_locomotive_is_found_by_its_model_and_its_type() {
    let mut diesel = item("PHW", "10");
    diesel.details.type_name = String::from("Diesel");
    diesel.details.common.model = String::from("GP38-2");
    let search = ItemSearch::new(vec![diesel, item("UP", "4014")], &[]);

    for query in ["GP38-2", "gp38", "diesel"] {
        assert_eq!(numbers(&search, query), ["10"], "{query}");
    }
}

// The key of the DCC record is the name of the locomotive, `Old Smoky`.
#[test]
fn a_locomotive_with_only_a_dcc_record_is_found_by_road_or_name() {
    let locomotive = InventoryItem {
        keys: ItemKeys::Locomotive(RecordKeys::Dcc("Old Smoky".to_owned())),
        ..item("D&RGW", "473")
    };
    let search = ItemSearch::new(vec![item("UP", "4014"), locomotive], &[]);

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
    let search = ItemSearch::new(vec![item("PHW", "8"), labeled], &[]);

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
    ItemSearch::new(
        vec![
            in_shop("301", ShopState::Fault(coupler)),
            in_shop("302", ShopState::Stage(paint)),
            in_shop("303", ShopState::Other(bench)),
        ],
        &[],
    )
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
    assert_eq!(
        second.items[0].details.common.full_road_number,
        ITEMS_PER_PAGE.to_string()
    );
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
    assert_eq!(found.items[0].details.common.full_road_number, "0");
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
    assert_eq!(search.find(" - ", false, 1).total, ITEMS_PER_PAGE + 3);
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
    let search = ItemSearch::new(items, &[]);

    let found = search.find("phw", true, 1);

    let numbers = found
        .items
        .iter()
        .map(|item| &item.details.common.full_road_number);
    assert_eq!(numbers.collect::<Vec<_>>(), ["999"]);
    assert_eq!(found.total, 1);
}

#[test]
fn every_item_that_needs_a_label_code_is_counted() {
    let mut items = numbered(ITEMS_PER_PAGE * 2, "PHW");

    for item in items.iter_mut().skip(1) {
        item.needs_label_code = true;
    }

    let search = ItemSearch::new(items, &[]);
    assert_eq!(search.still_to_label(), ITEMS_PER_PAGE * 2 - 1);
}

#[test]
fn only_a_list_without_items_is_empty() {
    assert!(ItemSearch::new(Vec::new(), &[]).is_empty());
    assert!(!a_page_and_three_more().is_empty());
}

// See ARCH-8 in `docs/REQUIREMENTS.md` for the size of the largest layout.
#[test]
fn the_largest_layout_is_searched_and_paged() {
    let (cars, locomotives) = (13_000, 5_000);
    let mut items = numbered(cars, "PHW");
    items.extend(numbered(locomotives, "UP"));
    let search = ItemSearch::new(items, &[]);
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
