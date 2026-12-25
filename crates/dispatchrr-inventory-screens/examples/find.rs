//! This example opens the Find screen with made-up cars and a locomotive.
//!
//! ```sh
//! dx serve --web --package dispatchrr-inventory-screens --example find
//! ```

use dioxus::prelude::*;
use dispatchrr_equipment::{
    InventoryItem, ItemKeys, ItemPlace, NamedPlace, RecordKeys, RoadNumber, ShopState,
};
use dispatchrr_inventory::{ITEMS_PER_PAGE, InventoryResults, InventorySearch};
use dispatchrr_inventory_screens::{Find, STYLE_SHEET, SearchRequest, TEXT_FILES};
use dispatchrr_web_shell::browser::show_page;
use dispatchrr_web_shell::words;

const ROADS: [&str; 6] = ["ATSF", "SP", "CNW", "GN", "NP", "CH&W"];
const TYPES: [&str; 5] = ["Boxcar", "Covered hopper", "Gondola", "Caboose", "Tank car"];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    let files = [words::TEXT_FILES, TEXT_FILES].concat();
    let style = [STYLE_SHEET, dispatchrr_look_friendly::STYLE_SHEET].concat();
    show_page(&files, &style, || rsx! { Example {} }, &[])
}

#[component]
fn Example() -> Element {
    let items = use_hook(make_up_items);
    let mut request = use_signal(SearchRequest::default);

    rsx! {
        Find {
            results: find(&items, request().search),
            number: request().number,
            on_search: move |next| request.set(next),
        }
    }
}

// This example has no server. This function searches the made-up items instead.
fn find(items: &[InventoryItem], mut search: InventorySearch) -> InventoryResults {
    let text = search.text.trim().to_lowercase();
    let matches = |item: &&InventoryItem| {
        let words = [&item.road_name, &item.full_road_number, &item.type_name];
        let mut words = words.into_iter().chain(&item.label_code);
        let has_text = words.any(|word| word.to_lowercase().contains(&text));
        has_text && (!search.still_to_label || item.needs_label_code)
    };
    let found: Vec<_> = items.iter().filter(matches).cloned().collect();
    let mut pages = found.chunks(ITEMS_PER_PAGE);
    search.page = search.page.clamp(1, pages.len().max(1));
    let page = pages.nth(search.page - 1).unwrap_or_default();

    InventoryResults {
        items: page.to_vec(),
        total: found.len(),
        still_to_label: items.iter().filter(|item| item.needs_label_code).count(),
        unreadable: Vec::new(),
        search,
    }
}

fn make_up_items() -> Vec<InventoryItem> {
    let models = ROADS.into_iter().cycle().zip(TYPES.into_iter().cycle());
    let items = models.zip(1..=70);
    let mut items: Vec<_> = items
        .map(|((road, type_name), index)| make_up_item(road, type_name, index))
        .collect();

    if let [_, broken, in_shop, lost, lost_in_shop, unused, engine, ..] = items.as_mut_slice() {
        broken.shop = Some(ShopState::Fault(shop_track("Broken coupler")));
        broken.place = None;
        broken.out_of_service = true;
        in_shop.shop = Some(ShopState::Other(shop_track("Workbench")));
        lost.location_unknown = true;
        lost_in_shop.shop = Some(ShopState::Stage(shop_track("Needs paint")));
        lost_in_shop.place = None;
        lost_in_shop.location_unknown = true;
        unused.out_of_service = true;
        engine.keys = ItemKeys::Locomotive(RecordKeys::Equipment("engine".to_owned()));
        "Diesel".clone_into(&mut engine.type_name);
    }

    items
}

fn make_up_item(road: &str, type_name: &str, index: usize) -> InventoryItem {
    let number = (12045 + 317 * index).to_string();
    let code = (index % 7 != 6).then(|| format!("{index:04}"));

    InventoryItem {
        keys: ItemKeys::Car(RecordKeys::Equipment(index.to_string())),
        dcc_unreadable: false,
        road_name: road.to_owned(),
        full_road_number: number.clone(),
        type_name: type_name.to_owned(),
        road_number: RoadNumber {
            code: code.clone(),
            item_number: (index % 9 == 0).then(|| "2".to_owned()),
            ..RoadNumber::with_base(&number)
        },
        needs_label_code: code.is_none(),
        label_code: code,
        place: Some(ItemPlace {
            place: named(&format!("Case A{}", index % 4 + 1)),
            inside: vec![named("Storage bin 1")],
        }),
        location_unknown: false,
        role: None,
        shop: None,
        out_of_service: false,
        owner: String::new(),
        color: String::new(),
        comment: String::new(),
    }
}

fn shop_track(name: &str) -> ItemPlace {
    ItemPlace {
        place: named(name),
        inside: vec![named("Shop")],
    }
}

fn named(name: &str) -> NamedPlace {
    NamedPlace {
        key: name.to_owned(),
        name: name.to_owned(),
    }
}
