//! The request that looks up a model, and the matches that the server finds.
//! Some models are based on a real car, and others are made up.

use serde::{Deserialize, Serialize};

/// The model that a person wants to look up. The road name or the road number
/// is empty if the person left it out.
// TODO: Add the type, the maker, and the scale of the model. Many models have a
// road number that is not in the table.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModelToLookUp {
    /// The road name, such as `ATSF`.
    pub road_name: String,
    /// The road number, such as `3150`.
    pub road_number: String,
}

/// A match for a [`ModelToLookUp`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelMatch {
    /// What the source describes.
    pub facts: CarFacts,
    /// The road name, such as `ATSF`.
    pub road_name: Option<String>,
    /// The lowest and the highest road number of these cars.
    pub road_numbers: Option<(u32, u32)>,
    /// The length in whole scale feet. If the page includes the couplers, they
    /// are taken off.
    // TODO: Convert the length for a layout kept in meters.
    pub body_feet: u32,
    /// The page that gives the length.
    pub page: SourcePage,
}

/// The facts that a source has about a model, a real car, or a type. If the
/// source does not give a fact, the field is `None`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CarFacts {
    /// The type of car, such as "Boxcar, 50 ft, Plate F".
    #[serde(rename = "type")]
    pub car_type: String,
    /// The subject of the facts.
    pub describes: Describes,
    /// The company that makes the model.
    pub maker: Option<String>,
    /// The maker's number for the model.
    pub catalog_number: Option<String>,
    /// The scale of the model, such as `N`.
    pub scale: Option<String>,
    /// How many units share trucks. Most cars have one unit.
    pub units: u32,
    /// The year in which the first car was built.
    pub built: Option<u32>,
}

/// A page that gives a length.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourcePage {
    /// The name of the page or of its owner.
    pub name: String,
    /// The address on the web.
    pub address: String,
    /// Whether the length on the page includes the couplers.
    pub couplers: Couplers,
}

/// The subject of some facts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Describes {
    /// A model that a maker sells.
    Model,
    /// The real car that a model can be based on.
    #[serde(rename = "real")]
    RealCar,
    /// A type of car or locomotive.
    Type,
}

/// Whether the length on a page includes the couplers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Couplers {
    /// The page includes the couplers.
    Included,
    /// The page gives the length without the couplers.
    NotIncluded,
    /// The page does not mention the couplers.
    NotStated,
}
