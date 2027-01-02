//! Checks the form for a new car. These tests run without a browser. A made-up
//! server in this file answers the form.

use std::cell::RefCell;

use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use dispatchrr_equipment::{CarChange, CarValues, ChangeProblem, InventoryItem};
use dispatchrr_inventory_screens::{CarForm, ChangeTask, TEXT_FILES};
use dispatchrr_web_shell::words::{self, Words};
use gibberish::untranslated_text;
use made_up_items::{ID, boxcar};
use screen::{CANCEL, form_data};
use serde_json::{Value, json};

#[path = "../../dispatchrr-web-shell/tests/common/gibberish.rs"]
mod gibberish;
mod made_up_items;
mod screen;

const NEW_ID: &str = "2222222222224";

type Answer = Result<(), Option<ChangeProblem>>;
type Screen = screen::Screen<Vec<InventoryItem>>;

#[derive(Default)]
struct Server {
    answers: Vec<Answer>,
    changes: Vec<Value>,
    saved: Vec<CarValues>,
    cancels: usize,
}

thread_local! {
    static SERVER: RefCell<Server> = RefCell::default();
}

fn page() -> Element {
    let files: Vec<TextFile> = use_context();
    let words = Words::new(&files, &["en-US".to_owned()])?;
    use_context_provider(|| words);
    let items: Signal<Vec<InventoryItem>> = use_context();
    let save = move |change: CarChange| -> ChangeTask {
        Box::pin(async move {
            SERVER.with_borrow_mut(|server| {
                server.changes.push(json!(change));
                server.answers.remove(0)
            })
        })
    };

    rsx! {
        CarForm {
            record: NEW_ID.parse()?,
            items,
            save,
            on_saved: |values| SERVER.with_borrow_mut(|server| server.saved.push(values)),
            on_cancel: |()| SERVER.with_borrow_mut(|server| server.cancels += 1),
        }
    }
}

fn text_files() -> Vec<TextFile> {
    [words::TEXT_FILES, TEXT_FILES].concat()
}

fn open(files: Vec<TextFile>, answers: Vec<Answer>) -> Screen {
    SERVER.set(Server {
        answers,
        ..Server::default()
    });
    let page = VirtualDom::new(page).with_root_context(files);
    Screen::draw(page, vec![boxcar()])
}

fn new_car(answers: Vec<Answer>) -> Screen {
    open(text_files(), answers)
}

/// Clicks Save and waits for the answer. Returns the newest change that the
/// form sent.
async fn save(screen: &mut Screen) -> Value {
    screen.send("form", "submit", form_data(""));
    screen
        .run_until("the save", |screen| !screen.html().contains("Saving…"))
        .await;
    let newest = SERVER.with_borrow(|server| server.changes.last().cloned());
    newest.unwrap_or_default()
}

fn count_saved() -> usize {
    SERVER.with_borrow(|server| server.saved.len())
}

/// Returns the text in a field.
fn text_in(screen: &Screen, field: &str) -> String {
    let html = screen.html();
    let tag = html
        .split('<')
        .find(|tag| tag.contains(&format!(r#" id="{field}""#)));
    let value = tag.and_then(|tag| tag.split_once(r#" value=""#));
    let value = value.and_then(|(_, rest)| rest.split('"').next());
    value.unwrap_or_default().to_owned()
}

/// Returns the reasons that the form shows below a field.
fn reasons(screen: &Screen, field: &str) -> String {
    let html = screen.html();
    let start = format!(r#"id="{field}-problems""#);
    let reasons = html.split_once(&start).and_then(|(_, rest)| {
        let (reasons, _) = rest.split_once("</div>")?;
        reasons.split_once('>')
    });
    let reasons = reasons.map_or("", |(_, reasons)| reasons);
    reasons
        .replace("<p>", "")
        .replace("</p>", " ")
        .trim()
        .to_owned()
}

fn fill_in(screen: &mut Screen) {
    screen.type_in("car-road", "ATSF");
    screen.type_in("car-number", " 10B ");
    screen.type_in("car-type", "Boxcar");
}

#[tokio::test]
async fn a_person_adds_a_car() {
    let mut screen = new_car(vec![Ok(())]);
    fill_in(&mut screen);
    screen.type_in("car-name", "“C.K. Holliday”");
    screen.type_in("car-description", "Heritage unit");
    screen.type_in("car-color", "Red");
    screen.type_in("car-weight", "2.5");
    screen.type_in("car-built", "1957");
    screen.type_in("car-owner", "Sam");

    let wanted = json!({
        "type": "equipment/add_car",
        "record": NEW_ID,
        "now": {
            "road_name": "ATSF",
            "road_number": "10B",
            "label_code": "",
            "type_name": "Boxcar",
            "length": 0,
            "color": "Red",
            "weight": "2.5",
            "built": "1957",
            "owner": "Sam",
            "comment": "\"C.K. Holliday\" Heritage unit",
            "place": null,
            "shop_track": null,
        },
    });
    assert_eq!(save(&mut screen).await, wanted);
    assert_eq!(count_saved(), 1);
}

#[tokio::test]
async fn an_empty_form_names_each_missing_value_and_sends_nothing() {
    let mut screen = new_car(vec![]);
    screen.type_in("car-road", " ");
    assert_eq!(save(&mut screen).await, Value::Null);
    assert_eq!(reasons(&screen, "car-road"), "Fill in the road.");
    assert_eq!(reasons(&screen, "car-number"), "Fill in the number.");
    assert_eq!(reasons(&screen, "car-type"), "Fill in the type.");
    assert_eq!(count_saved(), 0);
}

#[test]
fn cancel_sends_nothing() {
    let mut screen = new_car(vec![]);
    fill_in(&mut screen);
    screen.click(CANCEL);
    let (cancels, changes) = SERVER.with_borrow(|server| (server.cancels, server.changes.len()));
    assert_eq!((cancels, changes), (1, 0));
}

async fn refused_car(problem: Option<ChangeProblem>) -> Screen {
    let mut screen = new_car(vec![Err(problem)]);
    fill_in(&mut screen);
    save(&mut screen).await;
    assert_eq!(count_saved(), 0);
    assert_eq!(text_in(&screen, "car-road"), "ATSF");
    screen
}

#[tokio::test]
async fn each_refused_value_shows_its_own_reason() {
    let text = "This text has a character that can't be saved. Type it again.";
    let fields = [
        (
            "road_number",
            "car-number",
            "This number can't be saved. Use at most 10 letters and digits.",
        ),
        (
            "weight",
            "car-weight",
            "Type the weight as a number of ounces, such as 2.5.",
        ),
        ("road_name", "car-road", text),
        ("comment", "car-description", text),
        ("type_name", "car-type", text),
        ("color", "car-color", text),
        ("built", "car-built", text),
        ("owner", "car-owner", text),
    ];
    let names = fields.map(|(name, ..)| name.to_owned()).to_vec();
    let screen = refused_car(Some(ChangeProblem::RefusedValues { fields: names })).await;

    for (_, field, wanted) in fields {
        assert_eq!(reasons(&screen, field), wanted);
    }

    // If `CarValues` gets a new field, or a field gets a new name, this test
    // fails.
    let mut all_names = json!(CarValues::default());
    let not_in_form = ["label_code", "length", "place", "shop_track"];
    let all_names = all_names.as_object_mut().unwrap();
    all_names.retain(|name, _| !not_in_form.contains(&name.as_str()));
    let mut names = fields.map(|(name, ..)| name);
    names.sort_unstable();
    assert_eq!(all_names.keys().collect::<Vec<_>>(), names);
}

#[tokio::test]
async fn a_road_and_number_in_use_name_the_other_car() {
    let cases = [
        (
            ID,
            "ATSF 12345 already uses the same letters and digits. Change the road or the number.",
        ),
        // The page can have an older list without the other car.
        (
            "2222222222225",
            "Another car or locomotive already uses the same letters and digits. Change the road or the number.",
        ),
    ];

    for (item, wanted) in cases {
        let item = item.parse().unwrap();
        let screen = refused_car(Some(ChangeProblem::RoadNumberInUse { item })).await;
        assert_eq!(reasons(&screen, "car-number"), wanted);
    }
}

#[tokio::test]
async fn a_car_refused_for_another_reason_says_why() {
    let message = String::new();
    let cases = [
        (
            ChangeProblem::ReadsAsLabelCode,
            "The number or the description has digits that look like a label.",
        ),
        (ChangeProblem::IdInUse, "This car is already in your list."),
        (
            ChangeProblem::BadValues { message },
            "The car was not saved because of a mistake in Dispatch-R.",
        ),
    ];

    for (problem, wanted) in cases {
        let screen = refused_car(Some(problem)).await;
        let list = r#"class="form-problems""#;
        screen.assert_shows(&[list, wanted], &["aria-invalid"]);
    }
}

#[tokio::test]
async fn a_broken_connection_keeps_the_text() {
    let screen = refused_car(None).await;
    screen.assert_shows(
        &["Your car may be saved already. Press Save again to make sure."],
        &[],
    );
}

#[tokio::test]
async fn the_form_uses_the_newest_list_of_cars() {
    let item = ID.parse().unwrap();
    let mut screen = new_car(vec![Err(Some(ChangeProblem::RoadNumberInUse { item }))]);
    fill_in(&mut screen);
    let mut car = boxcar();
    "SP".clone_into(&mut car.details.common.road_name);
    screen.set_state(vec![car]);
    save(&mut screen).await;
    let wanted =
        "SP 12345 already uses the same letters and digits. Change the road or the number.";
    assert_eq!(reasons(&screen, "car-number"), wanted);
}

// The test asks for English but loads only Klingon text files. Dispatch-R then
// shows each message as gibberish in brackets.
#[test]
fn every_word_of_the_form_comes_from_the_translation_files() {
    let mut files = text_files();
    files.retain(|file| file.language == "en-US");

    for file in &mut files {
        file.language = "tlh";
    }

    let html = open(files, vec![]).html();
    assert_eq!(untranslated_text(&html), [""; 0]);
}
