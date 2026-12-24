//! Checks the words on each screen. These tests run without a browser.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::document::{Document, NoOpDocument};
use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::frame::{Job, JobGroup, show_frame};
use dispatchrr_web_shell::settings::Theme;
use dispatchrr_web_shell::views::View;
use dispatchrr_web_shell::words::{TEXT_FILES, Words, message};

#[component]
fn Page(language: String) -> Element {
    let words = Words::new(TEXT_FILES, &[language])?;
    use_context_provider(|| words);
    rsx! { Home {} }
}

#[test]
fn the_first_page_has_a_heading_and_one_line() {
    let page = dioxus_ssr::render_element(rsx! { Page { language: "en-GB" } });
    assert_eq!(page, "<h1>Home</h1><p>No screens are installed.</p>");
}

// People see or hear the words in these attributes.
const ATTRIBUTES_WITH_WORDS: [&str; 9] = [
    "alt",
    "aria-description",
    "aria-label",
    "aria-placeholder",
    "aria-roledescription",
    "aria-valuetext",
    "label",
    "placeholder",
    "title",
];

fn words_in(page: &str) -> Vec<&str> {
    let text = page.split(['<', '>']).step_by(2);
    let mut words: Vec<_> = text.filter(|text| !text.is_empty()).collect();

    for name in ATTRIBUTES_WITH_WORDS {
        let start = format!(" {name}=\"");
        let values = page.split(&start).skip(1);
        words.extend(values.filter_map(|value| value.split('"').next()));
    }

    words
}

fn is_gibberish(text: &str) -> bool {
    let mut outside_brackets = text.split(['[', ']']).step_by(2);
    !text.is_empty() && outside_brackets.all(str::is_empty)
}

#[derive(Default)]
struct Tab {
    title: RefCell<String>,
}

impl Document for Tab {
    fn eval(&self, script: String) -> document::Eval {
        NoOpDocument.eval(script)
    }

    fn set_title(&self, title: String) {
        *self.title.borrow_mut() = title;
    }
}

#[test]
fn labels_for_screen_readers_count_as_words() {
    let page = r#"<nav class="side" aria-label="Jobs"><a title="Go home">Home</a></nav>"#;
    assert_eq!(words_in(page), ["Home", "Jobs", "Go home"]);
}

#[test]
fn english_between_two_messages_is_not_gibberish() {
    assert!(is_gibberish("[Ħooḿee]"));

    for text in ["", "Home", "[Ƒ] of [Ƒ]", "[Ƒ] cars"] {
        assert!(!is_gibberish(text), "{text:?}");
    }
}

// The frame shows the name of a group only if the group has a job.
const JOBS: &[Job] = &[
    job_in(JobGroup::RunTrains),
    job_in(JobGroup::PlanAndBuild),
    job_in(JobGroup::BehindTheScenes),
];

const fn job_in(group: JobGroup) -> Job {
    let view = View {
        name: "job",
        draw: Home,
    };
    Job {
        view,
        group,
        label: || message("web-shell-home"),
        short_label: || message("web-shell-home"),
        icon: "M3 17h18",
    }
}

// These screens have been translated only into Klingon, but the reader asked
// for English. Dispatch-R turns the words into gibberish in brackets so that
// people notice the missing translation.
#[test]
fn every_word_on_the_screens_comes_from_a_text_file() {
    let klingon = TextFile {
        language: "tlh",
        ..TEXT_FILES[0]
    };
    let words = Words::new(&[klingon], &[]).unwrap();
    let first_page = || show_frame(Home, JOBS, "", use_signal(Theme::default));
    let page_not_found = || show_frame(Home, JOBS, "#shop-floor", use_signal(Theme::default));

    for screen in [first_page, page_not_found] {
        let tab = Rc::new(Tab::default());
        let mut page = VirtualDom::new(screen)
            .with_root_context(words.clone())
            .with_root_context::<Rc<dyn Document>>(tab.clone());
        page.rebuild_in_place();
        let page = dioxus_ssr::render(&page);
        let title = tab.title.borrow();

        for text in words_in(&page).into_iter().chain([title.as_str()]) {
            assert!(is_gibberish(text), "{text:?}");
        }
    }
}

#[test]
fn screen_readers_get_the_language_of_the_words() {
    for (preferred, shown) in [("en-GB", "en-GB"), ("pl", "en-US"), ("?", "en-US")] {
        let words = Words::new(TEXT_FILES, &[preferred.to_owned()]).unwrap();
        assert_eq!(words.language(), Some(&shown.parse().unwrap()));
    }
}
