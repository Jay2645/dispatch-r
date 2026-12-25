//! Reads the cars from [JMRI](https://www.jmri.org/)'s
//! `operations/OperationsCarRoster.xml`.

use roxmltree::Node;

use crate::record_file::{OPERATIONS_ROOT, RecordFile, RecordFileError, text_or_empty};
use crate::rolling_stock::{RollingStock, RollingStockList, TrainStatus};

pub(crate) const CAR_FILE: RecordFile = RecordFile {
    name: "OperationsCarRoster.xml",
    root: OPERATIONS_ROOT,
    list: "cars",
};

/// A car in JMRI's Operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Car {
    /// The values that both cars and locomotives have, such as the road number.
    pub common: RollingStock,
    /// The train and destination that JMRI has for this car.
    pub train: TrainStatus,
    /// The weight of the model car in ounces, as written in the file, such as
    /// `1.5`.
    pub weight: String,
    /// The name of the car's load.
    pub load: String,
    /// The name of the car's kernel, which is a group of cars kept together, or
    /// empty if the car is in none.
    pub kernel: String,
}

/// Reads the cars from the contents of `operations/OperationsCarRoster.xml`. If
/// the file leaves out a text value, that value is empty text.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `operations-config`, or have no `cars`
/// element.
pub fn read_cars(contents: &[u8]) -> Result<RollingStockList<Car>, RecordFileError> {
    let document = CAR_FILE.parse(contents)?;
    let cars = CAR_FILE.find_list(&document)?;
    Ok(RollingStockList::read(cars, "car", car))
}

fn car(element: Node<'_, '_>, current: Node<'_, '_>) -> Car {
    Car {
        common: RollingStock::from_elements(element, current),
        train: TrainStatus::from_element(current),
        weight: text_or_empty(element, "weight"),
        load: text_or_empty(current, "load"),
        kernel: text_or_empty(element, "kernel"),
    }
}
