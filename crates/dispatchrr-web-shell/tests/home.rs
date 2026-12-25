//! Checks the words on each screen. These tests run without a browser.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::document::{Document, NoOpDocument};
use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use dispatchrr_web_shell::frame::{Job, JobGroup, show_frame};
use dispatchrr_web_shell::show_home;
use dispatchrr_web_shell::views::View;
use dispatchrr_web_shell::words::{TEXT_FILES, Words, message};
use gibberish::untranslated_text;

#[path = "common/gibberish.rs"]
mod gibberish;

use common::use_settings;

fn first_page(jobs: &'static [Job]) -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    show_home(jobs)
}

#[test]
fn without_jobs_the_first_page_has_a_heading_and_one_line() {
    let page = draw(|| first_page(&[]));
    assert_eq!(page, "<h1>Home</h1><p>No screens are installed.</p>");
}

#[test]
fn the_first_page_links_to_every_job() {
    let page = draw(|| first_page(JOBS));
    assert!(page.starts_with("<h1>Home</h1><ul"), "{page}");
    assert!(!page.contains("No screens"), "{page}");

    let links: Vec<_> = page.split("href=").skip(1).collect();
    let wanted = [r##""#drive""##, r##""#schedules""##, r##""#shop""##];
    assert_eq!(links.len(), wanted.len(), "{page}");

    for (link, address) in links.iter().zip(wanted) {
        assert!(link.starts_with(address), "{page}");
        assert!(link.contains("M3 17h18"), "{page}");
    }
}

fn draw(page: fn() -> Element) -> String {
    let mut page = VirtualDom::new(page);
    page.rebuild_in_place();
    dioxus_ssr::render(&page)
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

// The frame shows the name of a group only if the group has a job.
const JOBS: &[Job] = &[
    job_in(JobGroup::RunTrains, "drive"),
    job_in(JobGroup::PlanAndBuild, "schedules"),
    job_in(JobGroup::BehindTheScenes, "shop"),
];

const fn job_in(group: JobGroup, name: &'static str) -> Job {
    let view = View {
        name,
        draw: || show_home(&[]),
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
    let first_page = || show_frame(|| show_home(JOBS), JOBS, "", use_settings());
    let page_not_found = || show_frame(|| show_home(JOBS), JOBS, "#shop-floor", use_settings());

    for screen in [first_page, page_not_found] {
        let tab = Rc::new(Tab::default());
        let mut page = VirtualDom::new(screen)
            .with_root_context(words.clone())
            .with_root_context::<Rc<dyn Document>>(tab.clone());
        page.rebuild_in_place();
        let page = dioxus_ssr::render(&page);
        let title = tab.title.borrow();

        for text in [&page, &*title] {
            // If the page is blank, the search for untranslated text finds
            // nothing and the test passes. Check first that the page shows
            // something.
            assert!(text.contains('['), "{text:?}");
            assert_eq!(untranslated_text(text), [""; 0]);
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
