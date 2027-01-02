//! Checks the Find screen. These tests run without a browser.

use std::time::{Duration, Instant};

use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use dispatchrr_equipment::{InventoryItem, ItemPlace, ShopState};
use dispatchrr_inventory::ItemSearch;
use dispatchrr_inventory_screens::{Find, TEXT_FILES};
use dispatchrr_web_shell::words::Words;
use futures_timer::Delay;
use gibberish::untranslated_text;
use made_up_items::{boxcar, in_a_case, named};
use screen::{FIND, STILL_TO_LABEL};

#[path = "../../dispatchrr-web-shell/tests/common/gibberish.rs"]
mod gibberish;
mod made_up_items;
mod screen;

const TYPING_PAUSE: Duration = Duration::from_millis(250);
const LONG_PAUSE: Duration = Duration::from_millis(600);

const PREVIOUS: &str = "previous-page";
const NEXT: &str = "next-page";

#[component]
fn Page(files: Vec<TextFile>, language: String) -> Element {
    let words = Words::new(&files, &[language])?;
    use_context_provider(|| words);
    let list: Signal<ItemSearch> = use_context();
    let typed = use_signal(String::new);

    rsx! { Find { list, typed, notice: Vec::new() } }
}

fn cars(count: usize, type_name: &str) -> Vec<InventoryItem> {
    let mut car = boxcar();
    car.details.type_name = String::from(type_name);
    vec![car; count]
}

fn cars_without_a_label(count: usize, type_name: &str) -> Vec<InventoryItem> {
    let mut cars = cars(count, type_name);

    for car in &mut cars {
        car.label_code = None;
        car.needs_label_code = true;
    }

    cars
}

type Screen = screen::Screen<ItemSearch>;

impl Screen {
    fn open(items: Vec<InventoryItem>) -> Self {
        Self::open_in("en-US", TEXT_FILES.to_vec(), items)
    }

    fn open_in(language: &str, files: Vec<TextFile>, items: Vec<InventoryItem>) -> Self {
        let props = PageProps {
            files,
            language: language.to_owned(),
        };
        let page = VirtualDom::new_with_props(Page, props);
        Self::draw(page, ItemSearch::new(items, &[]))
    }

    // Passes a newer list to the Find screen.
    fn receive(&mut self, items: Vec<InventoryItem>) {
        self.set_state(ItemSearch::new(items, &[]));
    }

    // Types the text and waits until the screen has searched for it.
    async fn search(&mut self, text: &str) {
        self.type_in(FIND, text);
        self.wait_for_search().await;
    }

    // Runs the screen until the search changes the page. Call this after the
    // screen draws the typed text and before the search.
    async fn wait_for_search(&mut self) {
        let typed = self.html();
        self.run_until("the search", |screen| screen.html() != typed)
            .await;
    }
}

// `LIST` is the HTML tag around the rows. While the rows are gray, the tag is
// `GRAY_LIST`.
const LIST: &str = r#"<div class="results" data-stale=false aria-busy=false>"#;
const GRAY_LIST: &str = r#"<div class="results" data-stale=true aria-busy=true>"#;

#[tokio::test]
async fn the_screen_searches_after_a_person_stops_typing() {
    let mut screen = Screen::open([cars(1, "Hopper"), cars(1, "Boxcar")].concat());

    for text in ["b", "bo"] {
        screen.type_in(FIND, text);

        // The screen does not run during this pause. The timer of the screen
        // cannot finish between two letters, even on a slow computer.
        Delay::new(Duration::from_millis(50)).await;
    }

    let last_letter = Instant::now();
    screen.type_in(FIND, "box");
    screen
        .run_until("the search", |screen| !screen.html().contains("Hopper"))
        .await;
    assert!(last_letter.elapsed() >= TYPING_PAUSE);
    screen.assert_shows(&["Boxcar", LIST], &[]);
}

// Draws the words and the number on the Still to label button.
fn still_to_label(count: &str) -> String {
    format!(r#"<span class="name">Still to label </span><bdi class="count">{count}</bdi>"#)
}

// See ARCH-8 in `docs/REQUIREMENTS.md` for the size of the largest layout.
#[tokio::test]
async fn a_person_can_search_the_largest_layout() {
    let items = [
        cars(17_000, "Boxcar"),
        cars_without_a_label(1_000, "Hopper"),
    ];
    let mut screen = Screen::open(items.concat());
    screen.search("hopper").await;
    screen.assert_shows(&["1,000 matches", "Page 1"], &["Boxcar"]);

    screen.click(NEXT);
    screen.assert_shows(&["Hopper", "Page 2"], &[]);
    screen.click(STILL_TO_LABEL);
    screen.assert_shows(&[&still_to_label("1,000"), "Page 1"], &[]);
}

#[tokio::test]
async fn old_rows_are_gray_until_the_new_search() {
    let mut screen = Screen::open(cars(1, "Hopper"));
    screen.assert_shows(&["Hopper", LIST], &[]);

    screen.type_in(FIND, "box");
    screen.assert_shows(&["Hopper", GRAY_LIST], &[]);

    // The text is the same as at the start, but the person may type more.
    screen.type_in(FIND, "");
    screen.assert_shows(&["Hopper", GRAY_LIST], &[]);

    screen.wait_for_search().await;
    screen.assert_shows(&["Hopper", LIST], &[]);
}

#[tokio::test]
async fn a_new_search_opens_the_first_page() {
    let mut screen = Screen::open(cars(45, "Boxcar"));
    screen.click(NEXT);
    screen.assert_shows(&["Page 2"], &[]);

    screen.search("box").await;
    screen.assert_shows(&["Page 1"], &[]);
}

#[tokio::test]
async fn the_still_to_label_button_works_at_once_and_uses_the_typed_text() {
    let cars = [
        cars_without_a_label(1, "Hopper"),
        cars_without_a_label(1, "Boxcar"),
        cars(1, "Box motor"),
    ];
    let mut screen = Screen::open(cars.concat());
    screen.type_in(FIND, "box");
    screen.click(STILL_TO_LABEL);
    let shown = ["Boxcar", "aria-pressed=true", LIST];
    let hidden = ["Hopper", "Box motor"];
    screen.assert_shows(&shown, &hidden);

    // The pause must not start a second search. That search would find the box
    // cab.
    screen.receive(cars_without_a_label(1, "Box cab"));
    screen.run_for(LONG_PAUSE).await;
    screen.assert_shows(&shown, &hidden);

    screen.click(STILL_TO_LABEL);
    screen.assert_shows(&["Box cab", "aria-pressed=false"], &[]);
}

#[tokio::test]
async fn a_search_keeps_the_still_to_label_button_on() {
    let cars = [cars_without_a_label(1, "Boxcar"), cars(1, "Box motor")];
    let mut screen = Screen::open(cars.concat());
    screen.click(STILL_TO_LABEL);
    screen.search("box").await;
    screen.assert_shows(&["Boxcar", "aria-pressed=true"], &["Box motor"]);
}

#[test]
fn the_still_to_label_button_opens_the_first_page() {
    let mut screen = Screen::open(cars_without_a_label(45, "Boxcar"));
    screen.click(NEXT);
    screen.click(STILL_TO_LABEL);
    screen.assert_shows(&["Page 1"], &[]);
}

#[test]
fn the_still_to_label_button_is_shown_if_an_item_needs_a_label() {
    let screen = Screen::open([cars(3, "Boxcar"), cars_without_a_label(8, "Hopper")].concat());
    screen.assert_shows(&[&still_to_label("8"), "aria-pressed=false"], &[]);

    let screen = Screen::open(cars(3, "Boxcar"));
    screen.assert_shows(&[], &["Still to label"]);
}

// If the button went away, a person with a keyboard would lose their place.
#[test]
fn the_still_to_label_button_stays_after_a_click() {
    let mut screen = Screen::open(cars_without_a_label(1, "Boxcar"));
    screen.click(STILL_TO_LABEL);
    screen.receive(cars(1, "Boxcar"));
    screen.click(STILL_TO_LABEL);
    screen.assert_shows(&[&still_to_label("0"), "aria-pressed=false"], &[]);
}

// In another language, the number can come first, and the words can depend on
// the number.
#[test]
fn a_translator_can_reorder_the_still_to_label_button() {
    let translation = TextFile {
        language: "en-CA",
        text: "inventory-still-to-label = { $count ->
            [one] { $count } car needs a label
           *[other] { $count } cars need labels
        }",
        ..TEXT_FILES[0]
    };
    let files = [&[translation], TEXT_FILES].concat();

    for (count, words) in [(1, "car needs a label"), (2, "cars need labels")] {
        let items = cars_without_a_label(count, "Hopper");
        let screen = Screen::open_in("en-CA", files.clone(), items);
        let button = format!(r#"<bdi class="count">{count}</bdi><span class="name"> {words}"#);
        screen.assert_shows(&[&button], &[]);
    }
}

// A look can draw one sheet of paper behind the element that holds the list and
// the page buttons.
#[test]
fn one_element_holds_the_list_and_the_page_buttons() {
    let page = Screen::open(cars(45, "Boxcar")).html();
    let (_, sheet) = page.split_once(r#"<div class="list-page">"#).unwrap();
    let (list, _) = sheet.split_once("<nav").unwrap();
    assert!(list.contains(LIST), "{page}");
    // If this fails, the element ends before the page buttons.
    assert_eq!(
        list.matches("<div").count(),
        list.matches("</div>").count(),
        "{page}"
    );
}

// Draws the line that a screen reader announces.
fn status(class: &str, text: &str) -> String {
    format!(r#"<p role="status" class="{class}" data-announce="">{text}</p>"#)
}

#[tokio::test]
async fn a_line_shows_how_many_items_a_search_found() {
    let cases = [
        (45, "box", "matches", "45 matches"),
        (21, "box", "matches", "21 matches"),
        (20, "box", "hidden-text", "20 matches"),
        (1, "box", "hidden-text", "1 match"),
        (45, " ", "hidden-text", "45 matches"),
    ];

    for (count, text, class, line) in cases {
        let mut screen = Screen::open(cars(count, "Boxcar"));
        screen.search(text).await;
        screen.assert_shows(&[&status(class, line), "<table"], &[]);
    }

    let mut screen = Screen::open(cars_without_a_label(21, "Boxcar"));
    screen.click(STILL_TO_LABEL);
    screen.assert_shows(&[&status("matches", "21 matches")], &[]);
}

#[track_caller]
fn assert_only_message(screen: &Screen, text: &str) {
    screen.assert_shows(&[&status("nothing-found", text)], &["<table"]);
}

#[tokio::test]
async fn a_message_takes_the_place_of_an_empty_list() {
    let screen = Screen::open(Vec::new());
    assert_only_message(&screen, "This layout has no cars or locomotives yet.");

    let mut screen = Screen::open(cars_without_a_label(1, "Hopper"));
    screen.search(" box ").await;
    assert_only_message(&screen, "Nothing matches “box”.");

    screen.click(STILL_TO_LABEL);
    assert_only_message(&screen, "Nothing that is still to label matches “box”.");

    screen.receive(cars(1, "Hopper"));
    screen.search(" ").await;
    assert_only_message(&screen, "Nothing is left to label.");
}

#[tokio::test]
async fn a_newer_list_waits_for_the_next_search() {
    let mut searched = Screen::open(cars_without_a_label(21, "Hopper"));
    let mut turned = Screen::open(cars_without_a_label(21, "Hopper"));
    let mut switched = Screen::open(cars_without_a_label(21, "Hopper"));

    for screen in [&mut searched, &mut turned, &mut switched] {
        screen.receive(cars_without_a_label(50, "Caboose"));
        screen.assert_shows(&["Hopper", &still_to_label("21"), LIST], &["Caboose"]);
    }

    searched.type_in(FIND, "caboose");
    searched.assert_shows(&["Hopper", GRAY_LIST], &["Caboose"]);
    searched.wait_for_search().await;
    turned.click(NEXT);
    switched.click(STILL_TO_LABEL);

    for screen in [searched, turned, switched] {
        screen.assert_shows(&["Caboose", &still_to_label("50"), LIST], &["Hopper"]);
    }
}

#[tokio::test]
async fn a_message_about_a_search_stays_until_the_next_search() {
    let mut screen = Screen::open(cars(1, "Hopper"));
    screen.search("box").await;
    screen.receive(cars(1, "Boxcar"));
    assert_only_message(&screen, "Nothing matches “box”.");
}

#[test]
fn the_rows_stay_if_the_newer_list_is_empty() {
    let mut screen = Screen::open(cars(1, "Hopper"));
    screen.receive(Vec::new());
    screen.assert_shows(&["Hopper", LIST], &[]);
}

#[tokio::test]
async fn the_first_items_of_an_empty_layout_show_at_once() {
    let mut screen = Screen::open(Vec::new());
    screen.receive(cars(1, "Hopper"));
    screen.assert_shows(&["Hopper", LIST], &[]);
    screen.receive(cars(1, "Caboose"));
    screen.assert_shows(&["Hopper"], &["Caboose"]);

    let mut searched = Screen::open(Vec::new());
    searched.search("box").await;
    searched.receive([cars(1, "Hopper"), cars(1, "Boxcar")].concat());
    searched.assert_shows(&["Boxcar"], &["Hopper"]);
}

#[test]
fn a_list_that_fits_on_one_page_has_no_page_number() {
    Screen::open(cars(20, "Boxcar")).assert_shows(&[], &["Page 1"]);
    Screen::open(cars(21, "Boxcar")).assert_shows(&["Page 1"], &[]);
}

#[test]
fn a_page_has_a_button_only_if_the_button_leads_somewhere() {
    let previous = [r#"aria-label="Previous page""#, "‹ Previous"];
    let next = [r#"aria-label="Next page""#, "Next ›"];
    let number = |page| format!(r#"<span role="status" data-announce="">Page {page}</span>"#);

    let mut screen = Screen::open(cars(45, "Boxcar"));
    screen.assert_shows(&[&number(1), next[0], next[1]], &previous);
    screen.click(NEXT);
    screen.assert_shows(&[&number(2)], &[]);
    screen.assert_shows(&[previous, next].concat(), &[]);
    screen.click(NEXT);
    screen.assert_shows(&[&number(3), previous[0], previous[1]], &next);
    screen.click(PREVIOUS);
    screen.assert_shows(&[&number(2)], &[]);
}

#[tokio::test]
async fn a_page_button_keeps_the_search() {
    let cars = [
        cars_without_a_label(45, "Hopper"),
        cars(45, "Box motor"),
        cars_without_a_label(45, "Boxcar"),
    ];
    let mut screen = Screen::open(cars.concat());
    screen.search("box").await;
    screen.click(STILL_TO_LABEL);
    screen.click(NEXT);
    let shown = ["Page 2", "Boxcar", "45 matches"];
    screen.assert_shows(&shown, &["Hopper", "Box motor"]);
}

#[test]
fn a_page_button_opens_the_last_page_if_the_newer_list_is_shorter() {
    let mut screen = Screen::open(cars(90, "Hopper"));
    screen.click(NEXT);
    screen.receive(cars(25, "Caboose"));
    screen.click(NEXT);
    screen.assert_shows(&["Page 2", "Caboose", PREVIOUS], &[NEXT]);
}

// If the click kept the page number, the person would see page 2 of the new
// search and miss page 1.
#[tokio::test]
async fn a_page_button_opens_the_first_page_of_a_new_search() {
    let mut screen = Screen::open([cars(45, "Hopper"), cars(45, "Boxcar")].concat());
    screen.type_in(FIND, "box");
    screen.click(NEXT);
    screen.assert_shows(&["Page 1", "Boxcar", LIST], &["Hopper"]);

    // The pause must not start a second search. That search would open page 1
    // again.
    screen.click(NEXT);
    screen.run_for(LONG_PAUSE).await;
    screen.assert_shows(&["Page 2"], &[]);
}

#[test]
fn a_british_reader_gets_british_words() {
    let in_the_shop = InventoryItem {
        shop: Some(ShopState::Other(in_a_case())),
        ..boxcar()
    };
    let screen = Screen::open_in("en-GB", TEXT_FILES.to_vec(), vec![in_the_shop]);
    screen.assert_shows(&["In the workshop"], &[]);
}

// This test draws the screen with every translation missing. The page then
// shows gibberish in square brackets. The made-up names here have square
// brackets too.
#[tokio::test]
async fn every_word_on_the_screen_comes_from_a_text_file() {
    let klingon = TextFile {
        language: "tlh",
        ..TEXT_FILES[1]
    };
    let mut item = boxcar();
    item.details.common.road_name = String::from("[ATSF]");
    item.details.type_name = String::from("[Boxcar]");
    item.label_code = None;
    item.needs_label_code = true;
    item.place = Some(ItemPlace {
        place: named("[Case A1]"),
        inside: Vec::new(),
    });
    let open = |items| Screen::open_in("en-US", vec![klingon], items);
    let assert_translated = |screen: &Screen| {
        assert_eq!(untranslated_text(&screen.html()), [""; 0]);
    };
    assert_translated(&open(Vec::new()));

    let mut screen = open(vec![item; 45]);
    screen.search("[box]").await;
    screen.click(NEXT);
    screen.assert_shows(&["[Boxcar]", PREVIOUS, NEXT], &[]);
    assert_translated(&screen);

    screen.search("[caboose]").await;
    assert_translated(&screen);
    screen.click(STILL_TO_LABEL);
    assert_translated(&screen);
    screen.receive(cars(1, "[Hopper]"));
    screen.search("").await;
    assert_translated(&screen);
}
