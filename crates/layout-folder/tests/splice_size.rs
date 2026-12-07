//! Changing every element of a file of the largest size the project aims at (ARCH-8) takes one
//! pass and a stated time.
//!
//! The file is made up here, in memory: 13,000 `car` elements with about thirty attributes
//! each, and one attribute of every one changed in a single call.
//!
//! Budget: indexing the file and making all 13,000 changes takes under 5 seconds in an
//! unoptimized test build. It measured under 1 second (about 0.6) on a machine with 2 CPUs and 6 GB of
//! memory when the budget was set.

use std::fmt::Write as _;
use std::time::{Duration, Instant};

use layout_folder::{Change, Document};

const CARS: usize = 13_000;
const TIME_BUDGET: Duration = Duration::from_secs(5);

fn cars() -> String {
    let mut text = String::from("<?xml version=\"1.0\"?>\n<cars>\n");
    for car in 0..CARS {
        let _ = writeln!(
            text,
            "  <car id=\"R{car}\" roadName=\"R\" roadNumber=\"{car}\" type=\"Boxcar\" length=\"40\" color=\"Red\" \
weight=\"4.5\" weightTons=\"30\" built=\"1952\" owner=\"Me\" comment=\"made up car {car}\" \
locationId=\"1\" secLocationId=\"1s1\" load=\"E\" kernel=\"\" blocking=\"0\" passenger=\"false\" \
caboose=\"false\" fred=\"false\" moves=\"0\" date=\"2024-01-01\" selected=\"false\" value=\"\" \
rfid=\"\" lastLocationId=\"1\" lastTrackId=\"1s1\" pickupTime=\"\" setoutTime=\"\" />"
        );
    }
    text.push_str("</cars>\n");
    text
}

#[test]
fn every_element_of_a_large_file_is_changed_in_one_call_within_the_stated_time() {
    let text = cars();
    let started = Instant::now();
    let document = Document::parse("cars.xml", text.clone().into_bytes()).expect("parses");
    let ids = document.children(document.root());
    assert_eq!(ids.len(), CARS);
    let changes: Vec<Change<'_>> = ids.iter().map(|id| (*id, "color", "Blue")).collect();
    let new = document.set_attributes(&changes).expect("set");
    let took = started.elapsed();

    assert!(
        took < TIME_BUDGET,
        "indexing and changing took {took:?}, budget {TIME_BUDGET:?}"
    );
    // Only the 13,000 colors differ, each by the three letters of Red becoming Blue's four.
    assert_eq!(new.len(), text.len() + CARS);
    assert_eq!(
        new,
        text.replace("color=\"Red\"", "color=\"Blue\"").into_bytes()
    );
}
