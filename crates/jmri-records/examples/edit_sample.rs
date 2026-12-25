//! Changes and deletes some cars, and adds cars and locomotives, to make a test
//! layout for [JMRI](https://www.jmri.org/) to open. The program reads a layout
//! folder and writes the edited files into a copy of the folder. Usage:
//!
//! ```sh
//! cargo run -p jmri-records --example edit_sample -- <layout folder> <copy>
//! ```

use std::error::Error;
use std::path::PathBuf;

use jmri_records::{
    CarChange, CarDetails, CarEditError, NewCar, NewLocomotive, Place, RollingStock, add_cars,
    add_locomotives, change_cars, delete_cars, read_cars,
};

/// The sample layout is in HO scale.
const SCALE: u32 = 6;

/// A car with little in it, a car with most things, and a caboose.
fn new_cars() -> [NewCar<'static>; 3] {
    let plain = NewCar {
        common: RollingStock {
            road_name: "ZZX".to_owned(),
            road_number: "1".to_owned(),
            type_name: "Boxcar".to_owned(),
            length: Some(40),
            ..RollingStock::default()
        },
        ..NewCar::default()
    };
    let full = NewCar {
        common: RollingStock {
            road_name: "ZZX9".to_owned(),
            road_number: "0081".to_owned(),
            length: Some(50),
            color: "Tidewater Green".to_owned(),
            built: "1954".to_owned(),
            owner: "Sample Owner".to_owned(),
            comment: "Added by a test.".to_owned(),
            place: Some(Place {
                location_id: "1".to_owned(),
                track_id: Some("1s1".to_owned()),
            }),
            out_of_service: true,
            ..plain.common.clone()
        },
        weight: "4.5",
        ..plain.clone()
    };
    let caboose = NewCar {
        common: RollingStock {
            road_number: "2".to_owned(),
            type_name: "Caboose".to_owned(),
            length: Some(30),
            ..plain.common.clone()
        },
        caboose: true,
        ..plain.clone()
    };

    [plain, full, caboose]
}

/// Returns four locomotives. The first has a model that the layout already has.
/// The second gives the weight that its model already has. The third has a new
/// model. The fourth has no model.
fn new_locomotives() -> [NewLocomotive<'static>; 4] {
    let known = NewLocomotive {
        common: RollingStock {
            road_name: "ZZX".to_owned(),
            road_number: "500".to_owned(),
            ..RollingStock::default()
        },
        model: "RS-1",
        ..NewLocomotive::default()
    };
    let same_weight = NewLocomotive {
        common: RollingStock {
            road_number: "501".to_owned(),
            ..known.common.clone()
        },
        model: "SD45",
        weight_tons: Some(195),
        ..known.clone()
    };
    let new_model = NewLocomotive {
        common: RollingStock {
            road_number: "502".to_owned(),
            type_name: "Electric".to_owned(),
            length: Some(71),
            color: "Tidewater Green".to_owned(),
            built: "1954".to_owned(),
            owner: "Sample Owner".to_owned(),
            comment: "Added by a test.".to_owned(),
            place: Some(Place {
                location_id: "1".to_owned(),
                track_id: Some("1s1".to_owned()),
            }),
            out_of_service: true,
            ..known.common.clone()
        },
        model: "Test Model",
        horsepower: Some(4620),
        weight_tons: Some(238),
        b_unit: Some(false),
    };
    let no_model = NewLocomotive {
        common: RollingStock {
            road_number: "503".to_owned(),
            ..known.common.clone()
        },
        model: "",
        ..known.clone()
    };

    [known, same_weight, new_model, no_model]
}

fn change_car(
    contents: &[u8],
    key: &str,
    edit: impl FnOnce(&mut CarDetails),
) -> Result<String, Box<dyn Error>> {
    let list = read_cars(contents)?;
    let car = list.entries.iter().find(|car| car.common.key() == key);
    let missing = || CarEditError::NoSuchCar(key.to_owned());
    let before = CarDetails::from(car.ok_or_else(missing)?);
    let mut after = before.clone();
    edit(&mut after);
    let change = CarChange {
        before: &before,
        after: &after,
    };
    Ok(change_cars(contents, &[change])?)
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut folders = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(layout), Some(copy)) = (folders.next(), folders.next()) else {
        return Err("type the path of the layout folder, then the path of a copy of it".into());
    };

    let car_file = "operations/OperationsCarRoster.xml";
    let engine_file = "operations/OperationsEngineRoster.xml";
    let added = add_cars(&std::fs::read(layout.join(car_file))?, SCALE, &new_cars())?;
    let changed = change_car(added.as_bytes(), "ZZX1", |car| {
        car.common.road_number = String::from("100");
        car.common.length = Some(62);
        car.common.comment = String::from("Changed by a test.");
        car.common.owner = String::from("Another Owner");
    })?;
    // The entry for PHW12345-7 comes from a file that JMRI saved. The edit
    // takes its comment off.
    let cleared = change_car(changed.as_bytes(), "PHW12345-7", |car| {
        car.common.comment.clear();
    })?;

    // C&E101 also comes from that file. It leads a kernel, so the kernel gets a
    // new lead. ZZX2 is the caboose that was added above.
    let deleted = delete_cars(cleared.as_bytes(), &["ZZX2", "C&E101"])?;

    let locomotives = add_locomotives(
        &std::fs::read(layout.join(engine_file))?,
        deleted.as_bytes(),
        &new_locomotives(),
    )?;

    std::fs::write(copy.join(engine_file), locomotives.engine_file)?;
    std::fs::write(copy.join(car_file), locomotives.car_file)?;
    Ok(())
}
