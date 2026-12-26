//! This example opens the Find screen with made-up cars and a locomotive.
//!
//! ```sh
//! dx serve --web --package dispatchrr-inventory-screens --example find
//! ```

use dioxus::prelude::*;
use dispatchrr_equipment::{
    CommonDetails, CommonType, InventoryItem, ItemKeys, ItemPlace, ModelDetails, NamedPlace,
    RecordKeys, RoadNumber, ShopState,
};
use dispatchrr_inventory::ItemSearch;
use dispatchrr_inventory_screens::{Find, STYLE_SHEET, TEXT_FILES};
use dispatchrr_web_shell::browser::show_page;
use dispatchrr_web_shell::words;

const ROADS: [&str; 6] = ["ATSF", "SP", "CNW", "GN", "NP", "CH&W"];
const TYPES: [(&str, CommonType); 5] = [
    ("Boxcar", CommonType::Boxcar),
    ("HopCmnt", CommonType::CementHopper),
    ("FlatBHWood", CommonType::LumberBulkheadFlatcar),
    ("Caboose", CommonType::Caboose),
    ("MOWBox", CommonType::MaintenanceOfWayBoxcar),
];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    let files = [
        words::TEXT_FILES,
        dispatchrr_equipment::TEXT_FILES,
        TEXT_FILES,
    ]
    .concat();
    let style = [STYLE_SHEET, dispatchrr_look_friendly::STYLE_SHEET].concat();
    show_page(&files, &style, || rsx! { Example {} }, &[])
}

#[component]
fn Example() -> Element {
    let list = use_signal(|| ItemSearch::new(make_up_items(), &[]));
    let typed = use_signal(String::new);
    let is_newest = use_signal(|| true);

    rsx! { Find { list, typed, is_newest } }
}

fn make_up_items() -> Vec<InventoryItem> {
    let models = ROADS.into_iter().cycle().zip(TYPES.into_iter().cycle());
    let items = models.zip(1..=70);
    let mut items: Vec<_> = items
        .map(|((road, car_type), index)| make_up_item(road, car_type, index))
        .collect();

    if let [_, broken, in_shop, lost, lost_in_shop, unused, engine, ..] = items.as_mut_slice() {
        broken.shop = Some(ShopState::Fault(shop_track("Broken coupler")));
        broken.place = None;
        broken.details.out_of_service = true;
        in_shop.shop = Some(ShopState::Other(shop_track("Workbench")));
        lost.details.location_unknown = true;
        lost_in_shop.shop = Some(ShopState::Stage(shop_track("Needs paint")));
        lost_in_shop.place = None;
        lost_in_shop.details.location_unknown = true;
        unused.details.out_of_service = true;
        engine.keys = ItemKeys::Locomotive(RecordKeys::Equipment("engine".to_owned()));
        "Diesel".clone_into(&mut engine.details.type_name);
        engine.details.common_type = Some(CommonType::Diesel);
        "GP38-2".clone_into(&mut engine.details.common.model);
    }

    items
}

fn make_up_item(road: &str, car_type: (&str, CommonType), index: usize) -> InventoryItem {
    let (type_name, common_type) = car_type;
    let number = (12045 + 317 * index).to_string();
    let code = (index % 7 != 6).then(|| format!("{index:04}"));

    InventoryItem {
        keys: ItemKeys::Car(RecordKeys::Equipment(index.to_string())),
        dcc_unreadable: false,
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
        role: None,
        shop: None,
        details: ModelDetails {
            common: CommonDetails {
                road_name: road.to_owned(),
                full_road_number: number.clone(),
                ..CommonDetails::default()
            },
            type_name: type_name.to_owned(),
            common_type: Some(common_type),
            ..ModelDetails::default()
        },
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
