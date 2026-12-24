//! Checks that each web address shows the right view.

use dioxus::prelude::*;
use dispatchrr_web_shell::views::{HOME, View, show_view};
use dispatchrr_web_shell::words::{TEXT_FILES, Words};

const VIEWS: &[View] = &[
    View {
        name: HOME,
        draw: || rsx! { "What do you want to do?" },
    },
    View {
        name: "shop",
        draw: || rsx! { "Repairs" },
    },
];

#[component]
fn Page(fragment: String) -> Element {
    let words = Words::new(TEXT_FILES, &["en-GB".to_owned()])?;
    use_context_provider(|| words);
    show_view(VIEWS, &fragment)
}

fn page_at(fragment: &str) -> String {
    dioxus_ssr::render_element(rsx! { Page { fragment } })
}

#[test]
fn each_view_has_an_address() {
    assert!(page_at("#home").contains("What do you want to do?"));
    assert!(page_at("#shop").contains("Repairs"));
}

#[test]
fn keyboards_and_screen_readers_can_move_to_every_view() {
    for page in [page_at("#shop"), page_at("#shop-floor")] {
        assert!(
            page.starts_with(r#"<main id="view" tabindex="-1">"#),
            "{page}"
        );
    }
}

#[test]
fn an_address_without_a_view_opens_the_home_view() {
    assert_eq!(page_at(""), page_at("#home"));
    assert_eq!(page_at("#"), page_at("#home"));
}

#[test]
fn an_unknown_address_offers_a_link_to_the_home_view() {
    let page = page_at("#shop-floor");
    assert!(page.contains("There is no page at this address."), "{page}");
    let link = r##"<a href="#home" data-control="go-home" data-home="">Go to Home</a>"##;
    assert!(page.contains(link), "{page}");
}
