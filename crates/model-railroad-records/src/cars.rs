//! The cars in JMRI's `operations/OperationsCarRoster.xml`.

use roxmltree::Node;

use crate::record_file::{RecordFile, RecordFileError, attribute_or_empty, children, read_list};
use crate::rolling_stock::{RollingStock, RollingStockList, rolling_stock};

/// A car in JMRI's Operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Car {
    /// The values a car shares with locomotives.
    pub common: RollingStock,
    /// The model's weight in ounces, as written in the file, such as `1.5`.
    pub weight: String,
    /// The name of the car's load.
    pub load: String,
    /// The name of the car's kernel, which is a group of cars kept together, or
    /// empty if the car is in none.
    pub kernel: String,
}

/// Reads the cars from the contents of `operations/OperationsCarRoster.xml`. A
/// missing text value is read as empty text. Not done yet: leaving out clones,
/// the stand-ins JMRI adds for a train that uses a quick-service track.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `operations-config`, or have no `cars`
/// element.
pub fn read_cars(contents: &[u8]) -> Result<RollingStockList<Car>, RecordFileError> {
    let file = RecordFile::operations("OperationsCarRoster.xml", "cars");
    read_list(contents, file, |cars| {
        RollingStockList::new(children(cars, "car").map(car), |car| &car.common)
    })
}

fn car(node: Node<'_, '_>) -> Car {
    Car {
        common: rolling_stock(node),
        weight: attribute_or_empty(node, "weight"),
        load: attribute_or_empty(node, "load"),
        kernel: attribute_or_empty(node, "kernel"),
    }
}
