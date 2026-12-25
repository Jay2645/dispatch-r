//! Changes some cars, and adds cars and locomotives, to make a test layout for
//! [JMRI](https://www.jmri.org/) to open. The program reads a layout folder and
//! writes the edited files into a copy of the folder. Usage:
//!
//! ```sh
//! cargo run -p jmri-records --example edit_sample -- <layout folder> <copy>
//! ```

use std::error::Error;
use std::path::PathBuf;

use jmri_records::{
    CarChange, CarPlace, CarValue, NewCar, NewLocomotive, NewRollingStock, add_cars,
    add_locomotives, change_cars,
};

/// The sample layout is in HO scale.
const SCALE: u32 = 6;

/// A car with little in it, a car with most things, and a caboose.
fn new_cars() -> [NewCar<'static>; 3] {
    let plain = NewCar {
        common: NewRollingStock {
            road_name: "ZZX",
            road_number: "1",
            type_name: "Boxcar",
            color: "",
            built: "",
            owner: "",
            comment: "",
            place: None,
            out_of_service: false,
        },
        length: 40,
        weight: "",
        caboose: false,
        passenger: false,
    };
    let full = NewCar {
        common: NewRollingStock {
            road_name: "ZZX9",
            road_number: "0081",
            color: "Tidewater Green",
            built: "1954",
            owner: "Sample Owner",
            comment: "Added by a test.",
            place: Some(CarPlace {
                location_id: "1",
                track_id: Some("1s1"),
            }),
            out_of_service: true,
            ..plain.common
        },
        length: 50,
        weight: "4.5",
        ..plain
    };
    let caboose = NewCar {
        common: NewRollingStock {
            road_number: "2",
            type_name: "Caboose",
            ..plain.common
        },
        length: 30,
        caboose: true,
        ..plain
    };

    [plain, full, caboose]
}

/// Returns four locomotives. The first has a model that the layout already has.
/// The second gives the weight that its model already has. The third has a new
/// model. The fourth has no model.
fn new_locomotives() -> [NewLocomotive<'static>; 4] {
    let known = NewLocomotive {
        common: NewRollingStock {
            road_name: "ZZX",
            road_number: "500",
            type_name: "",
            color: "",
            built: "",
            owner: "",
            comment: "",
            place: None,
            out_of_service: false,
        },
        model: "RS-1",
        length: None,
        horsepower: None,
        weight_tons: None,
        b_unit: None,
    };
    let same_weight = NewLocomotive {
        common: NewRollingStock {
            road_number: "501",
            ..known.common
        },
        model: "SD45",
        weight_tons: Some(195),
        ..known
    };
    let new_model = NewLocomotive {
        common: NewRollingStock {
            road_number: "502",
            type_name: "Electric",
            color: "Tidewater Green",
            built: "1954",
            owner: "Sample Owner",
            comment: "Added by a test.",
            place: Some(CarPlace {
                location_id: "1",
                track_id: Some("1s1"),
            }),
            out_of_service: true,
            ..known.common
        },
        model: "Test Model",
        length: Some(71),
        horsepower: Some(4620),
        weight_tons: Some(238),
        b_unit: Some(false),
    };
    let no_model = NewLocomotive {
        common: NewRollingStock {
            road_number: "503",
            ..known.common
        },
        model: "",
        ..known
    };

    [known, same_weight, new_model, no_model]
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut folders = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(layout), Some(copy)) = (folders.next(), folders.next()) else {
        return Err("type the path of the layout folder, then the path of a copy of it".into());
    };

    let car_file = "operations/OperationsCarRoster.xml";
    let engine_file = "operations/OperationsEngineRoster.xml";
    let added = add_cars(&std::fs::read(layout.join(car_file))?, SCALE, &new_cars())?;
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
    // JMRI saved this car. The edit takes its comment off.
    let cleared = change_cars(
        changed.as_bytes(),
        &[CarChange {
            key: "PHW12345-7",
            values: &[CarValue::Comment("")],
        }],
    )?;

    let locomotives = add_locomotives(
        &std::fs::read(layout.join(engine_file))?,
        cleared.as_bytes(),
        &new_locomotives(),
    )?;

    std::fs::write(copy.join(engine_file), locomotives.engine_file)?;
    std::fs::write(copy.join(car_file), locomotives.car_file)?;
    Ok(())
}
