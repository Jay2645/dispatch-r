//! Checks the Find screen. These tests run without a browser.

use std::any::Any;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use dioxus::core::{AttributeValue, ElementId, Mutation, ScopeId};
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedMouseData,
    set_event_converter,
};
use dispatchrr_core::TextFile;
use dispatchrr_equipment::{InventoryItem, ItemPlace, ShopState};
use dispatchrr_inventory::ItemSearch;
use dispatchrr_inventory_screens::{Find, TEXT_FILES};
use dispatchrr_web_shell::words::Words;
use futures_timer::Delay;
use gibberish::untranslated_text;
use made_up_items::{boxcar, in_a_case, named};

#[path = "../../dispatchrr-web-shell/tests/common/gibberish.rs"]
mod gibberish;
mod made_up_items;

const TYPING_PAUSE: Duration = Duration::from_millis(250);
const LONG_PAUSE: Duration = Duration::from_millis(600);

const FIND: &str = "find";
const STILL_TO_LABEL: &str = "still-to-label";
const PREVIOUS: &str = "previous-page";
const NEXT: &str = "next-page";

#[component]
fn Page(files: Vec<TextFile>, language: String) -> Element {
    let words = Words::new(&files, &[language])?;
    use_context_provider(|| words);
    let list: Signal<ItemSearch> = use_context();

    rsx! { Find { list } }
}

fn cars(count: usize, type_name: &str) -> Vec<InventoryItem> {
    let car = InventoryItem {
        type_name: type_name.to_owned(),
        ..boxcar()
    };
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

struct Screen {
    page: VirtualDom,
    list: Signal<ItemSearch>,
    // Maps the name of each control to its number.
    controls: HashMap<String, ElementId>,
}

impl Screen {
    fn open(items: Vec<InventoryItem>) -> Self {
        Self::open_in("en-US", TEXT_FILES.to_vec(), items)
    }

    fn open_in(language: &str, files: Vec<TextFile>, items: Vec<InventoryItem>) -> Self {
        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let props = PageProps {
            files,
            language: language.to_owned(),
        };
        let page = VirtualDom::new_with_props(Page, props);
        let list = page.in_scope(ScopeId::ROOT, || Signal::new(ItemSearch::new(items, &[])));
        let mut page = page.with_root_context(list);
        let changes = page.rebuild_to_vec().edits;
        let mut screen = Self {
            page,
            list,
            controls: HashMap::new(),
        };
        screen.remember_controls(changes);
        screen.render();
        screen
    }

    // Dioxus (https://dioxuslabs.com/) gives each control a number when it
    // draws the control. The numbers are only in the list of changes to the
    // page.
    fn remember_controls(&mut self, changes: Vec<Mutation>) {
        for change in changes {
            let Mutation::SetAttribute {
                name, value, id, ..
            } = change
            else {
                continue;
            };

            let control = match (name, value) {
                ("placeholder", _) => FIND.to_owned(),
                ("aria-pressed", _) => STILL_TO_LABEL.to_owned(),
                ("data-control", AttributeValue::Text(control)) => control,
                _ => continue,
            };

            self.controls.insert(control, id);
        }
    }

    fn render(&mut self) {
        let changes = self.page.render_immediate_to_vec().edits;
        self.remember_controls(changes);
    }

    // Passes a newer list to the Find screen.
    fn receive(&mut self, items: Vec<InventoryItem>) {
        let mut list = self.list;
        self.page
            .in_runtime(|| list.set(ItemSearch::new(items, &[])));
        self.render();
    }

    fn html(&self) -> String {
        // Fluent puts these two marks around a value. People cannot see them.
        dioxus_ssr::render(&self.page).replace(['\u{2068}', '\u{2069}'], "")
    }

    fn send(&mut self, control: &str, event: &str, data: PlatformEventData) {
        let id = self.controls.get(control).copied();
        assert!(id.is_some(), "the page never had the control {control}");
        let data: Rc<dyn Any> = Rc::new(data);
        let event_data = Event::new(data, true);
        self.page
            .runtime()
            .handle_event(event, event_data, id.unwrap_or_default());
        self.render();
    }

    fn click(&mut self, button: &str) {
        let data = PlatformEventData::new(Box::new(SerializedMouseData::default()));
        self.send(button, "click", data);
    }

    fn type_text(&mut self, text: &str) {
        let data = SerializedFormData::new(text.to_owned(), Vec::new());
        let data = PlatformEventData::new(Box::new(data));
        self.send(FIND, "input", data);
    }

    // Types the text and waits until the screen has searched for it.
    async fn search(&mut self, text: &str) {
        self.type_text(text);
        self.page.wait_for_work().await;
        self.render();
    }

    async fn wait(&mut self, time: Duration) {
        let mut end = Delay::new(time);

        loop {
            tokio::select! {
                () = self.page.wait_for_work() => self.render(),
                () = &mut end => return,
            }
        }
    }

    #[track_caller]
    fn assert_shows(&self, wanted: &[&str], unwanted: &[&str]) {
        let page = self.html();

        for text in wanted {
            assert!(page.contains(text), "{text} is missing: {page}");
        }

        for text in unwanted {
            assert!(!page.contains(text), "{text} is on the page: {page}");
        }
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
        screen.type_text(text);

        // The screen does not run during this pause. The timer of the screen
        // cannot finish between two letters, even on a slow computer.
        Delay::new(Duration::from_millis(50)).await;
    }

    let last_letter = Instant::now();
    screen.search("box").await;
    assert!(last_letter.elapsed() >= TYPING_PAUSE);
    screen.assert_shows(&["Boxcar", LIST], &["Hopper"]);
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
    screen.assert_shows(&["Still to label 1,000", "Page 1"], &[]);
}

#[tokio::test]
async fn old_rows_are_gray_until_the_new_search() {
    let mut screen = Screen::open(cars(1, "Hopper"));
    screen.assert_shows(&["Hopper", LIST], &[]);

    screen.type_text("box");
    screen.assert_shows(&["Hopper", GRAY_LIST], &[]);

    // The text is the same as at the start, but the person may type more.
    screen.type_text("");
    screen.assert_shows(&["Hopper", GRAY_LIST], &[]);

    screen.wait(LONG_PAUSE).await;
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
    screen.type_text("box");
    screen.click(STILL_TO_LABEL);
    let shown = ["Boxcar", "aria-pressed=true", LIST];
    let hidden = ["Hopper", "Box motor"];
    screen.assert_shows(&shown, &hidden);

    // The pause must not start a second search. That search would find the box
    // cab.
    screen.receive(cars_without_a_label(1, "Box cab"));
    screen.wait(LONG_PAUSE).await;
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
    screen.assert_shows(&["Still to label 8", "aria-pressed=false"], &[]);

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
    screen.assert_shows(&["Still to label 0", "aria-pressed=false"], &[]);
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
        screen.assert_shows(&["Hopper", "Still to label 21", LIST], &["Caboose"]);
    }

    searched.type_text("caboose");
    searched.assert_shows(&["Hopper", GRAY_LIST], &["Caboose"]);
    searched.wait(LONG_PAUSE).await;
    turned.click(NEXT);
    switched.click(STILL_TO_LABEL);

    for screen in [searched, turned, switched] {
        screen.assert_shows(&["Caboose", "Still to label 50", LIST], &["Hopper"]);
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
    screen.type_text("box");
    screen.click(NEXT);
    screen.assert_shows(&["Page 1", "Boxcar", LIST], &["Hopper"]);

    // The pause must not start a second search. That search would open page 1
    // again.
    screen.click(NEXT);
    screen.wait(LONG_PAUSE).await;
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
    let item = InventoryItem {
        road_name: "[ATSF]".to_owned(),
        type_name: "[Boxcar]".to_owned(),
        label_code: None,
        needs_label_code: true,
        place: Some(ItemPlace {
            place: named("[Case A1]"),
            inside: Vec::new(),
        }),
        ..boxcar()
    };
    let open = |items| Screen::open_in("en-US", vec![klingon], items);
    let assert_translated = |screen: &Screen| {
        let page = dioxus_ssr::render(&screen.page);
        assert_eq!(untranslated_text(&page), [""; 0]);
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
