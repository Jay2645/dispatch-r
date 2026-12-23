//! Makes places for the tests in this folder.

use dispatchrr_equipment::Place;

pub fn place(key: &str, inside: Option<&str>) -> Place {
    Place {
        key: key.to_owned(),
        name: format!("The {key}"),
        inside: inside.map(str::to_owned),
        track_type: None,
    }
}
