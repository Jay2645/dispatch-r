//! Checks that a message can hold a value, such as the name of a car. These
//! tests also check the function that finds untranslated words.

use dioxus::prelude::*;
use dispatchrr_core::{FluentArgs, TextFile};
use dispatchrr_web_shell::words::{Words, date_and_time, message, message_with};
use gibberish::untranslated_text;

#[path = "common/gibberish.rs"]
mod gibberish;

#[component]
fn Train(file: TextFile) -> Element {
    let words = Words::new(&[file], &[])?;
    use_context_provider(|| words);
    let cars = message("train-cars")?;
    let mut args = FluentArgs::new();
    args.set("count", 1995);
    args.set("car", "[ATSF 2650]");
    let last_car = message_with("train-last-car", &args)?;

    rsx! {
        h1 { {cars} }
        p { {last_car} }
    }
}

const TRAIN: TextFile = TextFile {
    language: "en-US",
    path: "train.ftl",
    text: "
train-cars = Cars
train-last-car = Car { $count } is { $car }.
",
};

#[test]
fn a_value_fills_the_gap_in_a_message() {
    let page = dioxus_ssr::render_element(rsx! { Train { file: TRAIN } });
    let last_car = "Car \u{2068}1,995\u{2069} is \u{2068}[ATSF 2650]\u{2069}.";
    assert_eq!(page, format!("<h1>Cars</h1><p>{last_car}</p>"));
}

#[component]
fn DateWithoutWords() -> Element {
    let problem = date_and_time(0.0).err();
    rsx! { {problem.map(|problem| problem.to_string())} }
}

#[test]
fn a_page_without_words_cannot_write_a_date() {
    let page = dioxus_ssr::render_element(rsx! { DateWithoutWords {} });
    assert_eq!(page, "the page has no language");
}

#[test]
fn a_translated_screen_with_values_has_no_untranslated_text() {
    let klingon = TextFile {
        language: "tlh",
        ..TRAIN
    };
    let page = dioxus_ssr::render_element(rsx! { Train { file: klingon } });
    assert!(page.contains("[ATSF 2650]"), "{page}");
    assert_eq!(untranslated_text(&page), [""; 0]);
}

#[test]
fn labels_for_screen_readers_count_as_text() {
    let page = r#"<nav class="side" aria-label="Jobs"><a title="Go home">Home</a></nav>"#;
    assert_eq!(untranslated_text(page), ["Home", "Jobs", "Go home"]);
}

#[test]
fn a_letter_outside_brackets_is_untranslated() {
    let english = [
        "Home",
        "ATSF 2650",
        "[Ƒ] of [Ƒ]",
        "[Ƒ] cars",
        "[Ƥŀaaƈee ]\u{2068}boxcar\u{2069}",
    ];

    for text in english {
        assert_eq!(untranslated_text(text), [text]);
    }
}

#[test]
fn text_without_a_letter_outside_brackets_is_translated() {
    let translated = [
        "",
        " ",
        "×",
        "3",
        "[Ħooḿee]",
        "[ATSF] [2650]",
        "[Shelf 2] › [Box 7]",
        "[Ƈooḓee ]0042",
        "\u{2068}50\u{2069}[%]",
        "[Ŧřaaƈķ]\u{a0}\u{2068}[5]\u{2069}",
    ];

    for text in translated {
        assert_eq!(untranslated_text(text), [""; 0]);
    }
}
