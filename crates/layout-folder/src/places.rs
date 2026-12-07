//! Places, read from `operations/OperationsLocationRoster.xml`, and the layout's length unit
//! and scale, read from `operations/Operations.xml`.

use crate::document::{Document, ElementId};
use crate::error::Error;
use crate::problem::{Problem, Problems};
use crate::stock::Whereabouts;
use crate::values::{self, OPERATIONS_ROOT};

/// The unit that lengths are given in, as `lengthUnit` says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LengthUnit {
    /// Feet.
    Feet,
    /// Meters.
    Meter,
    /// A word JMRI saved in another language, as written.
    Other(String),
}

/// The layout's scale, from the number `scale` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scale {
    /// Z, 1.
    Z,
    /// N, 2.
    N,
    /// TT, 3.
    Tt,
    /// `HOn3`, 4.
    HOn3,
    /// OO, 5.
    Oo,
    /// HO, 6.
    Ho,
    /// Sn3, 7.
    Sn3,
    /// S, 8.
    S,
    /// On3, 9.
    On3,
    /// O, 10.
    O,
    /// Gauge 1, 11.
    Gauge1,
    /// G (1:24), 12.
    G,
    /// A number the reference does not list.
    Other(u32),
}

impl Scale {
    fn from_code(code: u32) -> Self {
        match code {
            1 => Self::Z,
            2 => Self::N,
            3 => Self::Tt,
            4 => Self::HOn3,
            5 => Self::Oo,
            6 => Self::Ho,
            7 => Self::Sn3,
            8 => Self::S,
            9 => Self::On3,
            10 => Self::O,
            11 => Self::Gauge1,
            12 => Self::G,
            other => Self::Other(other),
        }
    }
}

/// The two settings inventory reads. A setting the file does not hold is none.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Settings {
    /// The unit of every length.
    pub length_unit: Option<LengthUnit>,
    /// The scale.
    pub scale: Option<Scale>,
    /// The values that could not be read, which are none above.
    pub problems: Vec<Problem>,
}

impl Settings {
    /// Reads the settings of an `Operations.xml` document.
    ///
    /// # Errors
    /// Returns an error if the document is not an Operations file. A `scale` that is not a
    /// number is listed in `problems` and the scale is none.
    pub fn from_document(doc: &Document) -> Result<Self, Error> {
        let root = values::expect_root(doc, OPERATIONS_ROOT)?;
        let settings = doc
            .child_named(root, "operations")
            .and_then(|operations| doc.child_named(operations, "settings"));
        let Some(settings) = settings else {
            return Ok(Self::default());
        };
        let mut problems = Problems::default();
        let length_unit = problems
            .keep(settings, values::text(doc, settings, "lengthUnit"))
            .map(|word| match word.as_str() {
                "Feet" => LengthUnit::Feet,
                "Meter" => LengthUnit::Meter,
                _ => LengthUnit::Other(word),
            });
        let scale = problems
            .keep(settings, values::number(doc, settings, "scale"))
            .map(Scale::from_code);
        Ok(Self {
            length_unit,
            scale,
            problems: problems.into_vec(),
        })
    }
}

/// What kind of place within a location a track is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TrackKind {
    /// A spur; the older `Siding` is read as this.
    Spur,
    /// A yard.
    Yard,
    /// An interchange.
    Interchange,
    /// Staging.
    Staging,
    /// A type the reference does not list, as written.
    Other(String),
}

impl TrackKind {
    fn from_name(name: String) -> Self {
        match name.as_str() {
            "Spur" => Self::Spur,
            "Yard" => Self::Yard,
            "Interchange" => Self::Interchange,
            "Staging" => Self::Staging,
            _ => Self::Other(name),
        }
    }
}

/// A place within a location: a box, a drawer or a shelf.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// The element in the document.
    pub element: ElementId,
    /// The id, the location's id, the letter `s` and a number.
    pub id: String,
    /// The name.
    pub name: Option<String>,
    /// The kind, from `trackType` or else the older `locType`.
    pub kind: Option<TrackKind>,
    /// The length of track, in scale units. A large round number may mean no limit.
    pub length: Option<u32>,
}

/// A place: a room, a shelf unit or a heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    /// The element in the document.
    pub element: ElementId,
    /// The id, unique in the file.
    pub id: String,
    /// The name.
    pub name: Option<String>,
    /// The comment, which may hold simple HTML.
    pub comment: Option<String>,
    /// The tracks, in file order.
    pub tracks: Vec<Track>,
}

/// The places of a layout and the settings its lengths are given in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Places {
    /// The length unit and scale, with the problems found reading them.
    pub settings: Settings,
    /// The locations, in file order.
    pub locations: Vec<Location>,
    /// The values of the places file that could not be read, each in an entry that is still
    /// listed, and the locations and tracks left out for having no id.
    pub problems: Vec<Problem>,
}

impl Places {
    /// Reads the places document and the settings document.
    ///
    /// # Errors
    /// Returns an error if either is not the kind of file it should be. A value that is not
    /// what its attribute should hold is listed in `problems` and the entry is read without
    /// it; a location or track with no id cannot be told apart, so it is left out and listed.
    pub fn from_documents(places: &Document, settings: &Document) -> Result<Self, Error> {
        let settings = Settings::from_document(settings)?;
        let root = values::expect_root(places, OPERATIONS_ROOT)?;
        let container = values::required_child(places, root, "locations")?;
        let mut problems = Problems::default();
        let locations = places
            .children_named(container, "location")
            .filter_map(|element| read_location(places, element, &mut problems))
            .collect();
        Ok(Self {
            settings,
            locations,
            problems: problems.into_vec(),
        })
    }

    /// The location with this id.
    pub fn location(&self, id: &str) -> Option<&Location> {
        self.locations.iter().find(|location| location.id == id)
    }

    /// Reads where a car is as the places say it can be: a track id that is not one of its
    /// location's tracks means the location with no track, and a location the places file does
    /// not have is [`Whereabouts::MissingLocation`], not a place.
    pub fn resolve(&self, whereabouts: &Whereabouts) -> Whereabouts {
        let (Whereabouts::Track { location, .. } | Whereabouts::Location { location }) =
            whereabouts
        else {
            return whereabouts.clone();
        };
        let Some(found) = self.location(location) else {
            return Whereabouts::MissingLocation {
                location: location.clone(),
            };
        };
        let Whereabouts::Track { track, .. } = whereabouts else {
            return whereabouts.clone();
        };
        if found.tracks.iter().any(|t| t.id == *track) {
            return whereabouts.clone();
        }
        Whereabouts::Location {
            location: location.clone(),
        }
    }
}

fn read_location(doc: &Document, element: ElementId, problems: &mut Problems) -> Option<Location> {
    let id = required_id(doc, element, problems)?;
    let tracks = doc
        .children_named(element, "track")
        .filter_map(|track| read_track(doc, track, problems))
        .collect();
    Some(Location {
        element,
        id,
        name: problems.keep(element, values::text(doc, element, "name")),
        comment: problems.keep(element, values::text(doc, element, "comment")),
        tracks,
    })
}

/// The id of a location or track, listing the problem and giving none when it has none.
fn required_id(doc: &Document, element: ElementId, problems: &mut Problems) -> Option<String> {
    match values::required(doc, element, "id") {
        Ok(id) => Some(id),
        Err(error) => {
            problems.report(element, error);
            None
        }
    }
}

fn read_track(doc: &Document, element: ElementId, problems: &mut Problems) -> Option<Track> {
    let id = required_id(doc, element, problems)?;
    Some(Track {
        element,
        id,
        name: problems.keep(element, values::text(doc, element, "name")),
        kind: read_kind(doc, element, problems),
        length: problems.keep(element, values::number(doc, element, "length")),
    })
}

/// The kind from `trackType`, or from the older `locType`, where `Siding` is a spur.
fn read_kind(doc: &Document, element: ElementId, problems: &mut Problems) -> Option<TrackKind> {
    if let Some(name) = problems.keep(element, values::text(doc, element, "trackType")) {
        return Some(TrackKind::from_name(name));
    }
    let older = problems.keep(element, values::text(doc, element, "locType"));
    older.map(|name| match name.as_str() {
        "Siding" => TrackKind::Spur,
        _ => TrackKind::from_name(name),
    })
}
