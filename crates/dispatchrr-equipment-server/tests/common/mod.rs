//! Opens the sample layouts for the tests in this folder.

use std::{fs, io};

pub const LAYOUTS: &str = "../model-railroad-records/tests/layouts";

pub fn sample_file(layout: &str, list: &str) -> io::Result<Vec<u8>> {
    fs::read(format!(
        "{LAYOUTS}/{layout}.jmri/operations/Operations{list}Roster.xml"
    ))
}
