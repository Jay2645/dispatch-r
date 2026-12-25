//! Checks the Find screen. These tests run without a browser.

use std::any::Any;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use dioxus::core::{ElementId, Mutation, NoOpMutations, ScopeId};
use dioxus::prelude::*;
use dioxus_html::{
    PlatformEventData, SerializedFormData, SerializedHtmlEventConverter, SerializedMouseData,
    set_event_converter,
};
use dispatchrr_core::TextFile;
use dispatchrr_equipment::{InventoryItem, ItemPlace, ShopState};
use dispatchrr_inventory::{InventoryResults, InventorySearch};
use dispatchrr_inventory_screens::{Find, SearchRequest, TEXT_FILES};
use dispatchrr_web_shell::words::Words;
use futures_timer::Delay;
use gibberish::untranslated_text;
use made_up_items::{boxcar, in_a_case, named};

#[path = "../../dispatchrr-web-shell/tests/common/gibberish.rs"]
mod gibberish;
mod made_up_items;

type Searches = Rc<RefCell<Vec<(Instant, SearchRequest)>>>;

// The results that the server sent last, with the number of the request that
// they answer. To make the server answer, a test changes them.
type Answer = Rc<RefCell<(usize, InventoryResults)>>;

#[component]
fn Page(files: Vec<TextFile>, language: String) -> Element {
    let words = Words::new(&files, &[language])?;
    use_context_provider(|| words);
    let searches: Searches = use_context();
    let answer: Answer = use_context();

    let (number, results) = answer.borrow().clone();

    rsx! {
        Find {
            results,
            number,
            on_search: move |request| searches.borrow_mut().push((Instant::now(), request)),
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
    answer: Answer,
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
        let answer = Answer::new(RefCell::new((0, results)));
        let props = PageProps {
            files,
            language: language.to_owned(),
        };
        let page = VirtualDom::new_with_props(Page, props);
        let mut page = page
            .with_root_context(searches.clone())
            .with_root_context(answer.clone());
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
            answer,
        }
    }

    // Plays the server's answer to the request that has this number.
    fn receive(&mut self, number: usize, results: InventoryResults) {
        *self.answer.borrow_mut() = (number, results);
        self.page.mark_dirty(ScopeId::APP);
        self.page.render_immediate(&mut NoOpMutations);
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
        searches
            .iter()
            .map(|(_, request)| request.search.clone())
            .collect()
    }

    fn numbers(&self) -> Vec<usize> {
        let searches = self.searches.borrow();
        searches.iter().map(|(_, request)| request.number).collect()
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

// Draws the box around the list. If `is_old` is true, the rows are gray.
fn list_box(is_old: bool) -> String {
    format!(r#"<div class="results" data-stale={is_old} aria-busy={is_old}>"#)
}

// Makes search results that hold one item. The caller chooses the type of the
// item.
fn one_item(text: &str, type_name: &str) -> InventoryResults {
    let item = InventoryItem {
        type_name: type_name.to_owned(),
        ..boxcar()
    };

    InventoryResults {
        items: vec![item],
        ..results(search(text, false, 1), 1)
    }
}

#[test]
fn old_rows_are_gray_until_the_answer_to_the_new_request_arrives() {
    let mut screen = Screen::open(one_item("", "[Hopper]"));
    assert!(screen.html().contains(&list_box(false)));

    screen.type_text(screen.text_boxes[0], "box");
    let page = screen.html();
    assert!(page.contains(&list_box(true)), "{page}");
    assert!(page.contains("[Hopper]"), "{page}");

    screen.receive(1, one_item("box", "[Caboose]"));
    let page = screen.html();
    assert!(page.contains(&list_box(false)), "{page}");
    assert!(page.contains("[Caboose]"), "{page}");
}

// A person types "box". The server's answer for the earlier text "bo" comes
// late.
#[test]
fn the_answer_to_an_earlier_request_does_not_change_the_rows() {
    let mut screen = Screen::open(one_item("", "[Hopper]"));
    screen.type_text(screen.text_boxes[0], "bo");
    screen.type_text(screen.text_boxes[0], "box");

    screen.receive(1, one_item("bo", "[Caboose]"));
    let page = screen.html();
    assert!(page.contains("[Hopper]"), "{page}");
    assert!(!page.contains("[Caboose]"), "{page}");
    assert!(page.contains(&list_box(true)), "{page}");
}

// The text is the same as at the start, but the request for it is new.
#[test]
fn the_rows_stay_gray_if_a_person_erases_the_new_text() {
    let mut screen = Screen::open(one_item("", "[Hopper]"));
    screen.type_text(screen.text_boxes[0], "box");
    screen.type_text(screen.text_boxes[0], "");
    let page = screen.html();
    assert!(page.contains(&list_box(true)), "{page}");

    screen.receive(2, one_item("", "[Caboose]"));
    let page = screen.html();
    assert!(page.contains(&list_box(false)), "{page}");
    assert!(page.contains("[Caboose]"), "{page}");
}

#[test]
fn rows_stay_put_until_a_person_asks_for_something_new() {
    let mut screen = Screen::open(one_item("", "[Hopper]"));
    screen.receive(0, one_item("", "[Caboose]"));
    assert!(screen.html().contains("[Hopper]"));

    screen.type_text(screen.text_boxes[0], "box");
    screen.receive(1, one_item("box", "[Gondola]"));
    screen.receive(1, one_item("box", "[Tank car]"));
    let page = screen.html();
    assert!(page.contains("[Gondola]"), "{page}");
    assert!(!page.contains("[Tank car]"), "{page}");
}

#[tokio::test]
async fn each_request_has_the_next_number() {
    let mut screen = Screen::open(InventoryResults {
        still_to_label: 8,
        ..results(search("", false, 1), 1)
    });
    screen.click(screen.buttons[0]);
    screen.type_text(screen.text_boxes[0], "b");
    screen.type_text(screen.text_boxes[0], "bo");
    screen.wait(LONG_PAUSE).await;
    assert_eq!(screen.numbers(), [1, 3]);
}

#[test]
fn the_still_to_label_button_turns_the_rows_gray() {
    let mut screen = Screen::open(InventoryResults {
        still_to_label: 8,
        ..results(search("", false, 1), 1)
    });
    screen.click(screen.buttons[0]);
    let page = screen.html();
    assert!(page.contains(&list_box(true)), "{page}");
}

#[test]
fn a_list_that_fits_on_one_page_has_no_page_number() {
    let pages = |total| Screen::open(results(search("", false, 1), total)).html();
    assert!(!pages(20).contains("Page 1"));
    assert!(pages(21).contains("Page 1"));
}

#[test]
fn a_page_has_a_button_only_if_the_button_leads_somewhere() {
    let cases = [(1, false, true), (2, true, true), (3, true, false)];

    for (page, has_previous, has_next) in cases {
        let html = Screen::open(results(search("box", false, page), 45)).html();
        let number = format!(r#"<span role="status" data-announce="">Page {page}</span>"#);
        assert!(html.contains(&number), "{html}");
        let previous = r#"aria-label="Previous page""#;
        assert_eq!(html.contains(previous), has_previous, "{html}");
        assert_eq!(html.contains("‹ Previous"), has_previous, "{html}");
        let next = r#"aria-label="Next page""#;
        assert_eq!(html.contains(next), has_next, "{html}");
        assert_eq!(html.contains("Next ›"), has_next, "{html}");
    }
}

#[test]
fn a_page_button_keeps_the_search_and_opens_another_page() {
    // This list has three pages. The `Next` button on page 1 and the `Previous`
    // button on page 3 both open page 2.
    for page in [1, 3] {
        let mut screen = Screen::open(results(search("box", true, page), 45));
        // On this screen, the `Still to label` button comes before the page
        // buttons.
        screen.click(screen.buttons[1]);
        assert_eq!(screen.searches(), [search("box", true, 2)]);
    }
}

// The person clicks `Next` again while page 1 is still on the screen. The
// second click also asks for page 2.
#[test]
fn a_second_click_on_a_page_button_opens_the_same_page() {
    let mut screen = Screen::open(results(search("box", true, 1), 45));
    screen.click(screen.buttons[1]);
    screen.click(screen.buttons[1]);
    let second_page = search("box", true, 2);
    assert_eq!(screen.searches(), [second_page.clone(), second_page]);
}

// The request asks for page 3. The answer holds page 2. A server answers like
// that if the list got shorter.
#[test]
fn a_page_button_turns_the_rows_gray_until_the_answer_arrives() {
    let mut screen = Screen::open(results(search("box", true, 2), 90));
    screen.click(screen.buttons[2]);
    let page = screen.html();
    assert!(page.contains(&list_box(true)), "{page}");

    screen.receive(1, results(search("box", true, 2), 45));
    let page = screen.html();
    assert!(page.contains(&list_box(false)), "{page}");
}

// A person can start a new search and click `Next` before the answer comes. If
// the click kept the page number, the person would see page 2 of the new search
// and miss page 1.
#[tokio::test]
async fn a_page_button_opens_the_first_page_of_a_new_search() {
    let shown = InventoryResults {
        still_to_label: 8,
        ..results(search("", false, 1), 45)
    };
    let mut typed = Screen::open(shown.clone());
    typed.type_text(typed.text_boxes[0], "box");
    typed.click(typed.buttons[1]);
    typed.wait(LONG_PAUSE).await;
    assert_eq!(typed.searches(), [search("box", false, 1)]);

    let mut switched = Screen::open(shown);
    switched.click(switched.buttons[0]);
    switched.click(switched.buttons[1]);
    assert_eq!(
        switched.searches(),
        [search("", true, 1), search("", true, 1)]
    );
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
