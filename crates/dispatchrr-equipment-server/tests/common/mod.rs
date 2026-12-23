//! Opens the sample layouts for the tests in this folder.

use std::{fs, io};

pub fn sample_file(layout: &str, list: &str) -> io::Result<Vec<u8>> {
    let layouts = "../model-railroad-records/tests/layouts";
    fs::read(format!(
        "{layouts}/{layout}.jmri/operations/Operations{list}Roster.xml"
    ))
}
