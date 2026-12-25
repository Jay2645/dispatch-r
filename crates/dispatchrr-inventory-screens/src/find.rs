//! Draws the Find screen. A person can search for a road name, a road number,
//! or the code on a label. The screen then lists the cars and locomotives that
//! match.

use std::time::Duration;

use dioxus::core::Task;
use dioxus::prelude::*;
use dispatchrr_core::{FluentArgs, MessageError};
use dispatchrr_inventory::{ITEMS_PER_PAGE, InventoryResults, InventorySearch};
use dispatchrr_web_shell::words::{message, message_with};
use futures_timer::Delay;

use crate::EquipmentList;
use crate::search_form::SearchForm;

// The list changes when a person stops typing for this long. If the list
// changed after every letter, the rows would flicker while the person types.
//
// TODO: If version 0.8 of the crate dioxus-sdk-time
// (https://crates.io/crates/dioxus-sdk-time) is out, use its function
// `use_debounce` for this pause. Version 0.7.0 turns on the default features of
// Dioxus (https://dioxuslabs.com/), and the web page leaves those features out.
const TYPING_PAUSE: Duration = Duration::from_millis(250);

/// Draws the Find screen. If the person types in the search box or clicks a
/// button, the screen calls `on_search`. The caller then does the search and
/// draws the screen again with the new `results`.
///
/// TODO: If the server could not read part of the layout, show which part. The
/// list can be out of date, and a person needs to know that.
///
/// TODO: If the answer takes a long time or never comes, tell the person. Until
/// the answer comes, the list has the matches for the earlier search.
///
/// TODO: If the search box is empty, start with a shorter list. The list of
/// every car and locomotive can have hundreds of pages. See UI-38 in
/// docs/requirements/screens.md for what comes first in a long list.
///
/// TODO: Add buttons that open the other pages of the list. Without them, a
/// person sees only the first page.
#[component]
pub fn Find(results: InventoryResults, on_search: EventHandler<InventorySearch>) -> Element {
    // If a person types or clicks a button, the screen saves the new search in
    // this signal. If the person types faster than the server answers,
    // `results` still has the matches for an earlier search.
    let mut wanted = use_signal(|| results.search.clone());
    let mut waiting = use_signal(|| None::<Task>);
    let title = message("inventory-find-title")?;

    let search_after_typing = move |text| {
        wanted.set(InventorySearch {
            text,
            page: 1,
            ..wanted()
        });
        let search = spawn(async move {
            Delay::new(TYPING_PAUSE).await;
            on_search.call(wanted());
        });

        if let Some(earlier) = waiting.replace(Some(search)) {
            earlier.cancel();
        }
    };
    let switch_still_to_label = move |still_to_label| {
        if let Some(earlier) = waiting.take() {
            earlier.cancel();
        }

        wanted.set(InventorySearch {
            still_to_label,
            page: 1,
            ..wanted()
        });
        on_search.call(wanted());
    };

    rsx! {
        document::Title { {title} }
        SearchForm {
            text: wanted.read().text.clone(),
            only_unlabeled: wanted.read().still_to_label,
            still_to_label: results.still_to_label,
            on_type: search_after_typing,
            on_switch: switch_still_to_label,
        }
        Results { results }
    }
}

#[component]
fn Results(results: InventoryResults) -> Element {
    let status = describe(&results)?;
    let InventoryResults {
        search,
        items,
        total,
        ..
    } = results;
    let has_filter = !search.text.trim().is_empty() || search.still_to_label;

    // If a search has more matches than fit on one page, the screen shows the
    // number of matches. If the number changes, a screen reader announces it.
    let status_class = match total {
        0 => "nothing-found",
        _ if has_filter && total > ITEMS_PER_PAGE => "matches",
        _ => "hidden-text",
    };

    rsx! {
        p { role: "status", class: status_class, "data-announce": "", {status} }

        if total > 0 {
            EquipmentList { items }
        }
    }
}

fn describe(results: &InventoryResults) -> Result<String, MessageError> {
    let text = results.search.text.trim();
    let mut args = FluentArgs::new();
    args.set("count", results.total);
    args.set("text", text);

    match (results.total, results.search.still_to_label) {
        (1.., _) => message_with("inventory-matches", &args),
        (0, true) if text.is_empty() => message("inventory-nothing-to-label"),
        (0, true) => message_with("inventory-nothing-to-label-matches", &args),
        (0, false) if text.is_empty() => message("inventory-no-items"),
        (0, false) => message_with("inventory-nothing-matches", &args),
    }
}
