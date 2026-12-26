//! Measures the work it takes to search 13,000 made-up cars and 5,000 made-up
//! locomotives. One benchmark measures `ItemSearch::prepare`, and the other
//! measures one search. ARCH-8 in `docs/REQUIREMENTS.md` gives the numbers of
//! cars and locomotives. [Gungraun](https://github.com/gungraun/gungraun)
//! counts the instructions that the processor runs.
#![expect(
    missing_docs,
    reason = "Gungraun's macros make public items without doc comments"
)]

use dispatchrr_equipment::{
    CommonDetails, InventoryItem, ItemKeys, ItemPlace, ModelDetails, NamedPlace, RecordKeys,
    RoadNumber,
};
use dispatchrr_inventory::ItemSearch;
use gungraun::prelude::*;
use gungraun::{Callgrind, EventKind};

const CARS: usize = 13_000;
const LOCOMOTIVES: usize = 5_000;
const TRACKS: usize = 300;
// The built-in list has many names for `BO`, so a `BO` car takes more work.
const ROADS: [&str; 7] = ["ATSF", "UP", "SP", "BN", "CNW", "PHW", "BO"];
const TYPES: [&str; 4] = ["Boxcar", "Flatcar", "Covered Hopper", "Tank Car"];
const COLORS: [&str; 3] = ["Red", "Black", "Green"];
// We misspelled one word of this query on purpose. If a word is misspelled, the
// search does more work. It compares that word with every word in the details
// of the cars and locomotives.
const QUERY: &str = "atsf boxcar weathred";

/// Fails a benchmark that runs more instructions than its limit. The limit is
/// in millions. A new compiler can change the number of instructions a little.
/// The limits below leave about 25% to spare.
fn at_most(million_instructions: u64) -> LibraryBenchmarkConfig {
    let mut callgrind = Callgrind::default();
    callgrind.hard_limits([(EventKind::Ir, million_instructions * 1_000_000)]);
    let mut config = LibraryBenchmarkConfig::default();
    config.tool(callgrind);
    config
}

fn pick<const N: usize>(words: [&str; N], number: usize) -> String {
    words
        .get(number % N)
        .copied()
        .unwrap_or_default()
        .to_owned()
}

fn made_up_item(number: usize, keys: fn(RecordKeys) -> ItemKeys) -> InventoryItem {
    let full_road_number = format!("{}-{:04}", 1000 + number, number % 10_000);
    InventoryItem {
        keys: keys(RecordKeys::Equipment(number.to_string())),
        dcc_unreadable: false,
        road_number: RoadNumber::with_base(&full_road_number),
        label_code: None,
        needs_label_code: false,
        place: Some(made_up_track(number % TRACKS)),
        role: None,
        shop: None,
        details: ModelDetails {
            common: CommonDetails {
                road_name: pick(ROADS, number),
                full_road_number,
                model: String::new(),
                owner: "Sam".to_owned(),
                comment: format!(
                    "Weathered, bought at show {} with metal wheels",
                    number % 500
                ),
            },
            type_name: pick(TYPES, number),
            common_type: None,
            location_unknown: false,
            out_of_service: false,
            color: pick(COLORS, number),
        },
    }
}

fn made_up_track(number: usize) -> ItemPlace {
    let place = NamedPlace {
        key: number.to_string(),
        name: format!("Track {number}"),
    };
    ItemPlace {
        place,
        inside: Vec::new(),
    }
}

fn made_up_items() -> Vec<InventoryItem> {
    let cars = (0..CARS).map(|number| made_up_item(number, ItemKeys::Car));
    let locomotives = CARS..CARS + LOCOMOTIVES;
    let locomotives = locomotives.map(|number| made_up_item(number, ItemKeys::Locomotive));
    cars.chain(locomotives).collect()
}

fn made_up_search() -> ItemSearch {
    let search = ItemSearch::new(made_up_items(), &[]);
    assert_ne!(search.find(QUERY, false, 1).total, 0);
    search
}

#[library_benchmark(config = at_most(3_990))]
#[bench::largest_layout(ItemSearch::new(made_up_items(), &[]))]
fn prepare_the_search(search: ItemSearch) -> ItemSearch {
    search.prepare();
    search
}

#[library_benchmark(config = at_most(140))]
#[bench::three_words_with_a_mistake(made_up_search())]
fn find_three_words_with_a_mistake(search: ItemSearch) -> (ItemSearch, usize) {
    let found = search.find(QUERY, false, 1).total;
    // If this function freed the `ItemSearch`, the benchmark would count that
    // work too. We return the `ItemSearch` to keep that work out of the count.
    (search, found)
}

library_benchmark_group!(
    name = items;
    benchmarks = prepare_the_search, find_three_words_with_a_mistake
);
main!(library_benchmark_groups = items);
