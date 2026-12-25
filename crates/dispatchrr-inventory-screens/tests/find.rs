//! Checks the Find screen. These tests run without a browser.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use dioxus::core::{ElementId, Mutation, NoOpMutations};
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedMouseData,
    set_event_converter,
};
use dispatchrr_core::TextFile;
use dispatchrr_equipment::{InventoryItem, ItemPlace, ShopState};
use dispatchrr_inventory::{InventoryResults, InventorySearch};
use dispatchrr_inventory_screens::{Find, TEXT_FILES};
use dispatchrr_web_shell::words::Words;
use futures_timer::Delay;
use gibberish::untranslated_text;
use made_up_items::{boxcar, in_a_case, named};

#[path = "../../dispatchrr-web-shell/tests/common/gibberish.rs"]
mod gibberish;
mod made_up_items;

type Searches = Rc<RefCell<Vec<(Instant, InventorySearch)>>>;

#[component]
fn Page(results: InventoryResults, files: Vec<TextFile>, language: String) -> Element {
    let words = Words::new(&files, &[language])?;
    use_context_provider(|| words);
    let searches: Searches = use_context();

    rsx! {
        Find {
            results,
            on_search: move |search| searches.borrow_mut().push((Instant::now(), search)),
        }
    }
}

fn search(text: &str, still_to_label: bool, page: usize) -> InventorySearch {
    InventorySearch {
        text: text.to_owned(),
        still_to_label,
        page,
    }
}

fn results(search: InventorySearch, total: usize) -> InventoryResults {
    let items = if total == 0 { vec![] } else { vec![boxcar()] };

    InventoryResults {
        search,
        items,
        total,
        still_to_label: 0,
        unreadable: Vec::new(),
    }
}

struct Screen {
    page: VirtualDom,
    searches: Searches,
    text_boxes: Vec<ElementId>,
    buttons: Vec<ElementId>,
}

impl Screen {
    fn open(results: InventoryResults) -> Self {
        Self::open_in("en-US", TEXT_FILES.to_vec(), results)
    }

    fn open_in(language: &str, files: Vec<TextFile>, results: InventoryResults) -> Self {
        set_event_converter(Box::new(SerializedHtmlEventConverter));
        let searches = Searches::default();
        let props = PageProps {
            results,
            files,
            language: language.to_owned(),
        };
        let page = VirtualDom::new_with_props(Page, props);
        let mut page = page.with_root_context(searches.clone());
        let changes = page.rebuild_to_vec();
        let listeners = |wanted: &str| {
            let ids = changes.edits.iter().filter_map(|change| match change {
                Mutation::NewEventListener { name, id } if name == wanted => Some(*id),
                _ => None,
            });
            ids.collect::<Vec<_>>()
        };

        Self {
            text_boxes: listeners("input"),
            buttons: listeners("click"),
            page,
            searches,
        }
    }

    fn html(&self) -> String {
        // Fluent puts these two marks around a value. People cannot see them.
        dioxus_ssr::render(&self.page).replace(['\u{2068}', '\u{2069}'], "")
    }

    fn send(&mut self, id: ElementId, event: &str, data: PlatformEventData) {
        let data: Rc<dyn Any> = Rc::new(data);
        let event_data = Event::new(data, true);
        self.page.runtime().handle_event(event, event_data, id);
        self.page.render_immediate(&mut NoOpMutations);
    }

    fn click(&mut self, button: ElementId) {
        let data = PlatformEventData::new(Box::new(SerializedMouseData::default()));
        self.send(button, "click", data);
    }

    fn type_text(&mut self, text_box: ElementId, text: &str) {
        let data = SerializedFormData::new(text.to_owned(), Vec::new());
        let data = PlatformEventData::new(Box::new(data));
        self.send(text_box, "input", data);
    }

    // On a busy computer, the screen's timer and the test's timer can finish at
    // the same moment. If they do, the `biased` line lets the screen run before
    // the test.
    async fn wait(&mut self, time: Duration) {
        tokio::select! {
            biased;
            () = self.page.wait_for_work() => {}
            () = Delay::new(time) => {}
        }
    }

    fn searches(&self) -> Vec<InventorySearch> {
        let searches = self.searches.borrow();
        searches.iter().map(|(_, search)| search.clone()).collect()
    }
}

const TYPING_PAUSE: Duration = Duration::from_millis(250);
const LONG_PAUSE: Duration = Duration::from_millis(600);

#[tokio::test]
async fn the_screen_searches_once_after_a_person_stops_typing() {
    let mut screen = Screen::open(results(search("", false, 3), 45));

    for text in ["b", "bo"] {
        screen.type_text(screen.text_boxes[0], text);

        // The screen does not run during this pause. On a slow computer, its
        // timer could otherwise finish between two letters.
        Delay::new(Duration::from_millis(50)).await;
    }

    let last_letter = Instant::now();
    screen.type_text(screen.text_boxes[0], "box");
    assert_eq!(screen.searches(), []);

    screen.wait(LONG_PAUSE).await;
    assert_eq!(screen.searches(), [search("box", false, 1)]);
    let time_of_search = screen.searches.borrow()[0].0;
    assert!(time_of_search - last_letter >= TYPING_PAUSE);
}

#[tokio::test]
async fn the_still_to_label_button_works_at_once_and_uses_the_typed_text() {
    let mut screen = Screen::open(InventoryResults {
        still_to_label: 8,
        ..results(search("", false, 3), 45)
    });
    screen.type_text(screen.text_boxes[0], "box");
    screen.click(screen.buttons[0]);
    screen.click(screen.buttons[0]);
    let expected = [search("box", true, 1), search("box", false, 1)];
    assert_eq!(screen.searches(), expected);

    screen.wait(LONG_PAUSE).await;
    assert_eq!(screen.searches(), expected);
}

#[test]
fn the_still_to_label_button_opens_the_first_page() {
    let mut screen = Screen::open(InventoryResults {
        still_to_label: 8,
        ..results(search("", false, 3), 45)
    });
    screen.click(screen.buttons[0]);
    assert_eq!(screen.searches(), [search("", true, 1)]);
}

#[test]
fn the_still_to_label_button_is_shown_when_it_is_useful() {
    let cases = [
        (8, false, true),
        (8, true, true),
        (0, true, true),
        (0, false, false),
    ];

    for (count, is_on, is_shown) in cases {
        let screen = Screen::open(InventoryResults {
            still_to_label: count,
            ..results(search("", is_on, 1), 1)
        });
        let page = screen.html();
        let label = format!("Still to label {count}");
        assert_eq!(page.contains(&label), is_shown, "{page}");
        let pressed = format!("aria-pressed={is_on}");
        assert_eq!(page.contains(&pressed), is_shown, "{page}");
    }
}

// If the button went away, a person with a keyboard would lose their place.
#[test]
fn the_still_to_label_button_stays_after_a_click() {
    let mut screen = Screen::open(results(search("", true, 1), 0));
    screen.click(screen.buttons[0]);
    assert_eq!(screen.searches(), [search("", false, 1)]);
    let page = screen.html();
    assert!(page.contains("Still to label 0"), "{page}");
    assert!(page.contains("aria-pressed=false"), "{page}");
}

// Draws the line that a screen reader announces.
fn status(class: &str, text: &str) -> String {
    format!(r#"<p role="status" class="{class}" data-announce="">{text}</p>"#)
}

#[test]
fn a_line_shows_how_many_items_a_search_found() {
    let cases = [
        (45, search("box", false, 1), "matches", "45 matches"),
        (21, search("", true, 1), "matches", "21 matches"),
        (20, search("box", false, 1), "hidden-text", "20 matches"),
        (1, search("box", false, 1), "hidden-text", "1 match"),
        (45, search(" ", false, 1), "hidden-text", "45 matches"),
    ];

    for (total, search, class, text) in cases {
        let page = Screen::open(results(search, total)).html();
        assert!(page.contains(&status(class, text)), "{page}");
        assert!(page.contains("<table"), "{page}");
    }
}

#[test]
fn a_message_takes_the_place_of_an_empty_list() {
    let cases = [
        (search(" box ", false, 1), "Nothing matches “box”."),
        (
            search("box", true, 1),
            "Nothing that is still to label matches “box”.",
        ),
        (search(" ", true, 1), "Nothing is left to label."),
        (
            search("", false, 1),
            "This layout has no cars or locomotives yet.",
        ),
    ];

    for (search, text) in cases {
        let page = Screen::open(results(search, 0)).html();
        assert!(page.contains(&status("nothing-found", text)), "{page}");
        assert!(!page.contains("<table"), "{page}");
    }
}

#[test]
fn a_british_reader_gets_british_words() {
    let in_the_shop = InventoryItem {
        shop: Some(ShopState::Other(in_a_case())),
        ..boxcar()
    };
    let results = InventoryResults {
        items: vec![in_the_shop],
        ..results(search("", false, 1), 1)
    };
    let page = Screen::open_in("en-GB", TEXT_FILES.to_vec(), results).html();
    assert!(page.contains("In the workshop"), "{page}");
}

// The made-up names in this test are in brackets. If the page has a word
// without brackets, someone wrote that word into the code.
#[test]
fn every_word_on_the_screen_comes_from_a_text_file() {
    let klingon = TextFile {
        language: "tlh",
        ..TEXT_FILES[1]
    };
    let item = InventoryItem {
        road_name: "[ATSF]".to_owned(),
        type_name: "[Boxcar]".to_owned(),
        place: Some(ItemPlace {
            place: named("[Case A1]"),
            inside: Vec::new(),
        }),
        ..boxcar()
    };
    let found = InventoryResults {
        items: vec![item],
        still_to_label: 8,
        ..results(search("[box]", false, 2), 45)
    };
    let nothing = |text, still_to_label| results(search(text, still_to_label, 1), 0);
    let screens = [
        found,
        nothing("[box]", false),
        nothing("[box]", true),
        nothing("", true),
        nothing("", false),
    ];

    for results in screens {
        let page = dioxus_ssr::render(&Screen::open_in("en-US", vec![klingon], results).page);
        assert_eq!(untranslated_text(&page), [""; 0]);
    }
}
