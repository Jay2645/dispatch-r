//! What the views read from the made-up files, written down so that a change in what they
//! read shows up as a change to a snapshot file. Each snapshot was checked by hand against
//! the reference before it was accepted.

use std::path::Path;

use layout_folder::{Cars, Engines, Places, Roster};

use crate::support::{CARS, ENGINES, LOCATIONS, ROSTER, doc, settings_doc};

#[test]
fn places() {
    let places = Places::from_documents(
        &doc(LOCATIONS),
        &settings_doc("lengthUnit=\"Feet\" scale=\"6\""),
    )
    .expect("read");
    insta::assert_debug_snapshot!(places);
}

#[test]
fn cars() {
    let cars = Cars::from_document(&doc(CARS)).expect("read");
    insta::assert_debug_snapshot!(cars);
}

#[test]
fn engines() {
    let engines = Engines::from_document(&doc(ENGINES)).expect("read");
    insta::assert_debug_snapshot!(engines);
}

#[test]
fn roster() {
    let roster = Roster::from_document(&doc(ROSTER), Path::new("roster")).expect("read");
    insta::assert_debug_snapshot!(roster);
}
