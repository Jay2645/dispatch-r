//! Checks the list of cars and locomotives. These tests run without a browser.

use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use dispatchrr_equipment::{
    InventoryItem, ItemKeys, ItemPlace, NamedPlace, RecordKeys, RoadNumber, Role, ShopState,
};
use dispatchrr_inventory_screens::{EquipmentList, TEXT_FILES};
use dispatchrr_web_shell::words::Words;
use gibberish::untranslated_text;

#[path = "../../dispatchrr-web-shell/tests/common/gibberish.rs"]
mod gibberish;

#[component]
fn Page(items: Vec<InventoryItem>, files: Vec<TextFile>) -> Element {
    let words = Words::new(&files, &[])?;
    use_context_provider(|| words);
    rsx! { EquipmentList { items } }
}

fn boxcar() -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Car(RecordKeys::Equipment("ATSF12345-0042".to_owned())),
        dcc_unreadable: false,
        road_name: "ATSF".to_owned(),
        full_road_number: "12345-0042".to_owned(),
        type_name: "Boxcar".to_owned(),
        road_number: RoadNumber {
            code: Some("0042".to_owned()),
            ..RoadNumber::with_base("12345")
        },
        label_code: Some("0042".to_owned()),
        needs_label_code: false,
        place: Some(in_a_case()),
        location_unknown: false,
        role: None,
        shop: None,
        out_of_service: false,
        owner: String::new(),
        color: String::new(),
        comment: String::new(),
    }
}

fn in_a_case() -> ItemPlace {
    ItemPlace {
        place: named("Case A1"),
        inside: vec![named("Shelf 2"), named("Bookcase")],
    }
}

fn named(name: &str) -> NamedPlace {
    NamedPlace {
        key: name.to_owned(),
        name: name.to_owned(),
    }
}

fn shop_track(name: &str) -> ItemPlace {
    ItemPlace {
        place: named(name),
        inside: vec![named("Shop")],
    }
}

fn locomotive(record_keys: RecordKeys) -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Locomotive(record_keys),
        ..boxcar()
    }
}

fn row(item: InventoryItem) -> Vec<String> {
    let page = draw(vec![item]);
    let row = page.split("</thead>").nth(1).unwrap_or_default();
    cells(row)
}

fn draw(items: Vec<InventoryItem>) -> String {
    let files = TEXT_FILES.to_vec();
    let page = dioxus_ssr::render_element(rsx! { Page { items, files } });
    // Fluent puts these two marks around a value. People cannot see them.
    page.replace(['\u{2068}', '\u{2069}'], "")
}

// Returns the text in each cell. If a cell has several paragraphs, there is a
// line break between them.
fn cells(rows: &str) -> Vec<String> {
    let rows = rows.replace("</th>", "</td>");
    let cells = rows.split_inclusive("</td>");
    let cells = cells.filter(|cell| cell.ends_with("</td>"));
    cells.map(|cell| visible_text(cell).join("\n")).collect()
}

fn visible_text(html: &str) -> Vec<&str> {
    let text = html.split(['<', '>']).step_by(2);
    text.filter(|text| !text.is_empty()).collect()
}

const PLACE: &str = "Bookcase › Shelf 2 › Case A1";

#[test]
fn a_row_shows_the_number_type_label_and_place_of_a_car() {
    let expected = ["ATSF 12345", "Boxcar", "0042", PLACE, ""];
    assert_eq!(row(boxcar()), expected);
}

#[test]
fn each_column_has_a_heading() {
    let page = draw(vec![boxcar()]);
    let (headings, _) = page.split_once("</thead>").unwrap();
    let expected = ["Road number", "Type", "Label", "Kept at", "Remarks"];
    let headings = headings.split_once("</caption>").unwrap().1;
    assert_eq!(cells(headings), expected);
}

#[test]
fn a_road_number_without_a_label_code_is_shown_in_full() {
    let copy = InventoryItem {
        full_road_number: "3150-1".to_owned(),
        road_number: RoadNumber {
            copy_number: Some("1".to_owned()),
            ..RoadNumber::with_base("3150")
        },
        ..boxcar()
    };
    assert_eq!(row(copy)[0], "ATSF 3150-1");
}

#[test]
fn a_locomotive_without_a_number_has_the_name_of_its_dcc_record() {
    let with_road_name = InventoryItem {
        full_road_number: String::new(),
        road_number: RoadNumber::with_base(""),
        ..locomotive(RecordKeys::Dcc("Big Boy".to_owned()))
    };
    let without = InventoryItem {
        road_name: String::new(),
        ..with_road_name.clone()
    };

    for locomotive in [with_road_name, without] {
        assert_eq!(row(locomotive)[0], "Big Boy");
    }
}

#[test]
fn a_label_that_several_items_share_shows_the_number_of_the_item() {
    let mut second = boxcar();
    second.road_number.item_number = Some("2".to_owned());
    assert_eq!(row(second)[2], "0042-2");
}

#[test]
fn a_missing_label_is_shown_only_if_the_item_needs_one() {
    let unlabeled = InventoryItem {
        label_code: None,
        ..boxcar()
    };
    assert_eq!(row(unlabeled.clone())[2], "");

    let still_to_label = InventoryItem {
        needs_label_code: true,
        ..unlabeled
    };
    assert_eq!(row(still_to_label)[2], "No label");
}

#[test]
fn a_row_shows_where_an_item_is_and_what_is_wrong_with_it() {
    let nowhere = InventoryItem {
        place: None,
        ..boxcar()
    };
    assert_eq!(row(nowhere.clone())[3..], ["No place recorded", ""]);

    let cases = [
        (
            ShopState::Fault(shop_track("Broken coupler")),
            "Broken coupler",
        ),
        (ShopState::Stage(shop_track("Needs paint")), "Needs paint"),
        (ShopState::Other(shop_track("Workbench")), "Workbench"),
    ];

    for (shop, name) in cases {
        let not_placed = InventoryItem {
            shop: Some(shop),
            // If a car in the shop is also out of service, the Remarks column
            // still shows only the shop track.
            out_of_service: true,
            ..nowhere.clone()
        };
        let placed = InventoryItem {
            place: Some(in_a_case()),
            ..not_placed.clone()
        };
        let remark = format!("In the shop: {name}");
        assert_eq!(row(not_placed)[3..], ["No place recorded", &remark]);
        assert_eq!(row(placed)[3..], [PLACE, &remark]);
    }
}

#[test]
fn a_lost_item_shows_the_last_place_that_was_recorded() {
    let lost = InventoryItem {
        location_unknown: true,
        ..boxcar()
    };
    let last_place = format!("Place unknown. Last recorded place: {PLACE}");
    assert_eq!(row(lost.clone())[3], last_place);

    let never_placed = InventoryItem {
        place: None,
        ..lost
    };
    assert_eq!(row(never_placed.clone())[3], "Place unknown");

    let last_in_the_shop = InventoryItem {
        shop: Some(ShopState::Stage(shop_track("Needs paint"))),
        ..never_placed
    };
    let last_place = "Last recorded in the shop: Needs paint";
    assert_eq!(row(last_in_the_shop)[3..], ["Place unknown", last_place]);
}

// See section 3 of docs/architecture/0005-inventory.md for how to show an item
// that is out of service.
#[test]
fn an_item_out_of_service_has_a_remark_unless_it_is_in_storage() {
    let on_a_track_with = |role| InventoryItem {
        out_of_service: true,
        role,
        ..boxcar()
    };
    assert_eq!(
        row(on_a_track_with(Some(Role::Layout)))[4],
        "Out of service"
    );
    assert_eq!(row(on_a_track_with(None))[4], "Out of service");
    assert_eq!(row(on_a_track_with(Some(Role::Storage)))[4], "");
}

// See section 5 of docs/architecture/0005-inventory.md for how an equipment
// record and a DCC record are paired.
#[test]
fn a_locomotive_shows_what_we_know_about_its_dcc_record() {
    let equipment = || "ATSF2650".to_owned();
    let dcc = || "Santa Fe 2650".to_owned();
    let unread = InventoryItem {
        dcc_unreadable: true,
        ..locomotive(RecordKeys::Equipment(equipment()))
    };
    let both = RecordKeys::EquipmentAndDcc {
        equipment: equipment(),
        dcc: dcc(),
    };
    let no_dcc_record = locomotive(RecordKeys::Equipment(equipment()));
    let only_dcc_record = locomotive(RecordKeys::Dcc(dcc()));
    assert_eq!(row(unread)[4], "DCC record cannot be read");
    assert_eq!(row(no_dcc_record)[4], "No matching DCC record");
    assert_eq!(row(only_dcc_record)[4], "Only a DCC record");
    assert_eq!(row(locomotive(both))[4], "");
}

// The made-up names in this test are in brackets. If the page has a word
// without brackets, someone wrote that word into the code.
#[test]
fn every_word_in_the_list_comes_from_a_text_file() {
    let klingon = TextFile {
        language: "tlh",
        ..TEXT_FILES[1]
    };
    let place = |name| ItemPlace {
        place: named(name),
        inside: vec![named("[Shop]")],
    };
    let on_the_bench = InventoryItem {
        road_name: "[ATSF]".to_owned(),
        type_name: "[Boxcar]".to_owned(),
        place: Some(place("[Case A1]")),
        label_code: None,
        needs_label_code: true,
        out_of_service: true,
        shop: Some(ShopState::Other(place("[Workbench]"))),
        ..boxcar()
    };
    let broken = InventoryItem {
        shop: Some(ShopState::Fault(place("[Broken coupler]"))),
        ..on_the_bench.clone()
    };
    let lost = InventoryItem {
        location_unknown: true,
        ..on_the_bench.clone()
    };
    let nowhere = InventoryItem {
        shop: None,
        place: None,
        ..on_the_bench.clone()
    };
    let never_placed = InventoryItem {
        location_unknown: true,
        ..nowhere.clone()
    };
    let only_dcc_record = InventoryItem {
        keys: ItemKeys::Locomotive(RecordKeys::Dcc("[Big Boy]".to_owned())),
        ..nowhere.clone()
    };
    let no_dcc_record = InventoryItem {
        keys: ItemKeys::Locomotive(RecordKeys::Equipment("[ATSF2650]".to_owned())),
        ..nowhere.clone()
    };
    let unread = InventoryItem {
        dcc_unreadable: true,
        ..no_dcc_record.clone()
    };
    let cars = [on_the_bench, broken, lost, nowhere, never_placed];
    let locomotives = [only_dcc_record, no_dcc_record, unread];
    let items = [&cars[..], &locomotives[..]].concat();
    let files = vec![klingon];
    let page = dioxus_ssr::render_element(rsx! { Page { items, files } });
    assert!(page.contains("[Broken coupler]"), "{page}");
    assert_eq!(untranslated_text(&page), [""; 0]);
}
