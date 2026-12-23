//! Reads a track plan and holds its contents.

use std::error::Error;
use std::fmt;

use serde::Deserialize;

use crate::part::Part;

/// A track plan.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// The unit of every length and coordinate in the plan.
    pub unit: Unit,
    /// The size of the work area from left to right.
    pub length: f64,
    /// The size of the work area from top to bottom.
    pub width: f64,
    /// The ends of every piece of track.
    pub endpoints: Vec<Endpoint>,
    /// Which end of one piece of track connects to which end of another.
    pub connections: Vec<[EndpointId; 2]>,
    /// The pieces of track.
    pub parts: Vec<Part>,
    /// The electrical sections of the track.
    pub sections: Vec<Section>,
}

/// A unit of length.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Unit {
    /// Millimeters.
    #[serde(rename = "mm")]
    Millimeter,
    /// Centimeters.
    #[serde(rename = "cm")]
    Centimeter,
    /// Meters.
    #[serde(rename = "m")]
    Meter,
    /// Inches.
    #[serde(rename = "inch")]
    Inch,
    /// Feet.
    #[serde(rename = "foot")]
    Foot,
}

/// The number that a file gives to an [`Endpoint`]. Another file can give the
/// same number to a different endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub struct EndpointId(pub u64);

/// One end of a piece of track.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Endpoint {
    /// The number that connections use for this end.
    pub id: EndpointId,
    /// Where the end is.
    #[serde(rename = "coord")]
    pub position: Point,
    /// The direction a train is heading when it runs off this end of the track.
    /// The angle is in degrees. Up is 0, left is 90, and down is 180.
    pub direction: f64,
}

/// A place on the layout.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(try_from = "Vec<f64>")]
pub struct Point {
    /// How far the point is from the left edge of the work area.
    pub x: f64,
    /// How far the point is from the top edge of the work area.
    pub y: f64,
    /// How high the point is. A point with no height in the file is at 0.
    pub z: f64,
}

impl TryFrom<Vec<f64>> for Point {
    type Error = &'static str;

    fn try_from(numbers: Vec<f64>) -> Result<Self, Self::Error> {
        match *numbers.as_slice() {
            [x, y] => Ok(Point { x, y, z: 0.0 }),
            [x, y, z] => Ok(Point { x, y, z }),
            _ => Err("a point needs two or three numbers"),
        }
    }
}

/// The number that a file gives to a [`Section`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
pub struct SectionId(pub u64);

/// A stretch of track that is electrically separate from the rest.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Section {
    /// The number of this section in the file.
    pub id: SectionId,
    /// The name of the section. A section can have an empty name.
    pub name: String,
    /// The length of the section.
    pub length: f64,
}

/// Why a track plan could not be read.
#[derive(Debug)]
pub enum PlanError {
    /// The file is not JSON, or something in the plan is missing or wrong.
    NotOmrif(serde_json::Error),
    /// The crate tried to read a file from another version of OMRIF and failed.
    /// The crate is written for OMRIF 1.0.
    UnknownVersion {
        /// The OMRIF version written in the file.
        version: String,
        /// What went wrong.
        error: serde_json::Error,
    },
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PlanError::NotOmrif(error) => write!(f, "the file is not an OMRIF plan: {error}"),
            PlanError::UnknownVersion { version, error } => {
                write!(
                    f,
                    "cannot read a plan from OMRIF version {version}: {error}"
                )
            }
        }
    }
}

impl Error for PlanError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            PlanError::NotOmrif(error) | PlanError::UnknownVersion { error, .. } => Some(error),
        }
    }
}

#[derive(Deserialize)]
struct VersionOnly {
    version: String,
}

#[derive(Deserialize)]
struct Document {
    layout: Layout,
}

#[derive(Deserialize)]
struct Layout {
    attributes: WorkArea,
    endpoints: Vec<Endpoint>,
    connections: Vec<[EndpointId; 2]>,
    parts: Vec<Part>,
    sections: Vec<Section>,
}

#[derive(Deserialize)]
struct WorkArea {
    #[serde(rename = "units")]
    unit: Unit,
    length: f64,
    width: f64,
}

/// Reads a track plan from the contents of an OMRIF file.
///
/// # Errors
///
/// Returns a [`PlanError`] if the contents are not an OMRIF plan or if part of
/// the plan is missing or wrong. The crate is written for OMRIF 1.0, but it
/// also tries to read files from other versions.
pub fn read_plan(contents: &[u8]) -> Result<Plan, PlanError> {
    let Document { layout } =
        serde_json::from_slice(contents).map_err(|error| explain(error, contents))?;
    Ok(Plan {
        unit: layout.attributes.unit,
        length: layout.attributes.length,
        width: layout.attributes.width,
        endpoints: layout.endpoints,
        connections: layout.connections,
        parts: layout.parts,
        sections: layout.sections,
    })
}

fn explain(error: serde_json::Error, contents: &[u8]) -> PlanError {
    match serde_json::from_slice(contents) {
        Ok(VersionOnly { version }) if version != "1.0" => {
            PlanError::UnknownVersion { version, error }
        }
        _ => PlanError::NotOmrif(error),
    }
}
