//! Cars, read from `operations/OperationsCarRoster.xml`.

use crate::document::{Document, ElementId};
use crate::error::Error;
use crate::problem::Problems;
use crate::stock::{Stock, StockList};
use crate::values;

/// A car. Values are free text as written; empty ones are none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Car {
    /// What cars and locomotives have in common.
    pub stock: Stock,
    /// The type, such as Boxcar.
    pub car_type: Option<String>,
    /// The length, in scale units of the layout's length unit.
    pub length: Option<String>,
    /// The color.
    pub color: Option<String>,
    /// The weight in ounces as a model.
    pub weight: Option<String>,
    /// The weight in tons.
    pub weight_tons: Option<String>,
    /// When it was built, usually a year.
    pub built: Option<String>,
    /// The load it carries.
    pub load: Option<String>,
    /// The kernel, the group of cars kept together, it belongs to.
    pub kernel: Option<String>,
    /// The lead car of its kernel.
    pub lead_kernel: Option<String>,
}

impl AsRef<Stock> for Car {
    fn as_ref(&self) -> &Stock {
        &self.stock
    }
}

impl AsMut<Stock> for Car {
    fn as_mut(&mut self) -> &mut Stock {
        &mut self.stock
    }
}

/// The cars of a layout, with the clones that stand in for some of them.
pub type Cars = StockList<Car>;

impl StockList<Car> {
    /// Reads the cars of an `OperationsCarRoster.xml` document.
    ///
    /// # Errors
    /// Returns an error if the document is not a cars file. A value that is not what its
    /// attribute should hold is listed in `problems` and the car is read without it.
    pub fn from_document(doc: &Document) -> Result<Self, Error> {
        Self::read(doc, "cars", "car", Problems::default(), read_car)
    }
}

fn read_car(doc: &Document, element: ElementId, stock: Stock, problems: &mut Problems) -> Car {
    let mut text = |name: &str| problems.keep(element, values::text(doc, element, name));
    Car {
        stock,
        car_type: text("type"),
        length: text("length"),
        color: text("color"),
        weight: text("weight"),
        weight_tons: text("weightTons"),
        built: text("built"),
        load: text("load"),
        kernel: text("kernel"),
        lead_kernel: text("leadKernel"),
    }
}
