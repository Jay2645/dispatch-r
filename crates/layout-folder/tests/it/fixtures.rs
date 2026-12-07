//! Every made-up file the tests share is kept whole by a document.

use layout_folder::Document;

use crate::support::{CARS, ENGINES, LOCATIONS, ROSTER};

#[test]
fn the_made_up_operations_and_roster_files_come_back_byte_for_byte() {
    for text in [LOCATIONS, CARS, ENGINES, ROSTER] {
        let document = Document::parse("t.xml", text.as_bytes().to_vec()).expect("well-formed");
        assert_eq!(document.as_bytes(), text.as_bytes());
    }
}
