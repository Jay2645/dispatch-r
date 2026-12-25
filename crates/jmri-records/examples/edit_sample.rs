//! This program edits a car file so that you can open the result in
//! [JMRI](https://www.jmri.org/). The edit adds, changes, and deletes cars. The
//! program reads a car file and prints the edited text. Usage:
//!
//! ```sh
//! cargo run -p jmri-records --example edit_sample -- <car file>
//! ```

use std::error::Error;
use std::io::Write as _;

use jmri_records::{CarChange, CarPlace, CarValue, NewCar, add_cars, change_cars, delete_cars};

/// The sample layout is in HO scale.
const SCALE: u32 = 6;

/// A car with little in it, a car with most things, and a caboose.
fn new_cars() -> [NewCar<'static>; 3] {
    let plain = NewCar {
        road_name: "ZZX",
        road_number: "1",
        type_name: "Boxcar",
        length: 40,
        color: "",
        weight: "",
        built: "",
        owner: "",
        comment: "",
        place: None,
        out_of_service: false,
        caboose: false,
        passenger: false,
    };
    let full = NewCar {
        road_name: "ZZX9",
        road_number: "0081",
        length: 50,
        color: "Tidewater Green",
        weight: "4.5",
        built: "1954",
        owner: "Sample Owner",
        comment: "Added by a test.",
        place: Some(CarPlace {
            location_id: "1",
            track_id: Some("1s1"),
        }),
        out_of_service: true,
        ..plain
    };
    let caboose = NewCar {
        road_number: "2",
        type_name: "Caboose",
        length: 30,
        caboose: true,
        ..plain
    };

    [plain, full, caboose]
}

fn main() -> Result<(), Box<dyn Error>> {
    let file = std::env::args_os().nth(1).ok_or("name the car file")?;
    let added = add_cars(&std::fs::read(&file)?, SCALE, &new_cars())?;
    let changed = change_cars(
        added.as_bytes(),
        &[CarChange {
            key: "ZZX1",
            values: &[
                CarValue::RoadNumber("100"),
                CarValue::Length(62),
                CarValue::Comment("Changed by a test."),
                CarValue::Owner("Another Owner"),
            ],
        }],
    )?;
    // The entry for PHW12345-7 comes from a file that JMRI saved. The edit
    // takes its comment off.
    let cleared = change_cars(
        changed.as_bytes(),
        &[CarChange {
            key: "PHW12345-7",
            values: &[CarValue::Comment("")],
        }],
    )?;

    // C&E101 also comes from that file. It leads a kernel, so the kernel gets a
    // new lead. ZZX2 is the caboose that was added above.
    let deleted = delete_cars(cleared.as_bytes(), &["ZZX2", "C&E101"])?;

    std::io::stdout().write_all(deleted.as_bytes())?;
    Ok(())
}
