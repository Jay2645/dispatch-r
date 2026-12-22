//! The locations and tracks in JMRI's
//! `operations/OperationsLocationRoster.xml`.

use std::error::Error;
use std::fmt;
use std::str::Utf8Error;

use roxmltree::{Document, Node, ParsingOptions};

/// A JMRI location, such as a town on the layout or a room where cars are
/// stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Location {
    /// The location's `id` attribute, a number unique in the file.
    pub id: String,
    /// The name shown in JMRI.
    pub name: String,
    /// The comment typed in JMRI, which may contain simple HTML formatting.
    pub comment: String,
    /// The location's tracks, in the order the file lists them.
    pub tracks: Vec<Track>,
}

/// A track in a JMRI location, such as a spur, or a box where cars are stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Track {
    /// The track's `id` attribute, such as `12s3` for a track of location `12`.
    pub id: String,
    /// The name shown in JMRI.
    pub name: String,
    /// The track type, or `None` if it is missing or not one of the four.
    pub track_type: Option<TrackType>,
    /// The scale length, in the layout's length unit, or `None` if the file
    /// gives no whole number. Some layouts use a large round number, such as
    /// 10000, to mean "no limit".
    pub length: Option<u32>,
}

/// The four track types JMRI has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackType {
    /// Written `Spur`, or `Siding` in older files.
    Spur,
    /// Written `Yard`.
    Yard,
    /// Written `Interchange`.
    Interchange,
    /// Written `Staging`.
    Staging,
}

/// Why the contents of `operations/OperationsLocationRoster.xml` could not be
/// read.
#[derive(Debug)]
pub enum LocationsError {
    /// The file is not UTF-8 text.
    NotUtf8(Utf8Error),
    /// The file is not well-formed XML.
    NotXml(roxmltree::Error),
    /// The root element is not `operations-config`. The value is the name of
    /// the root element found.
    WrongRoot(String),
    /// The file has no `locations` element.
    NoLocations,
}

/// Reads the locations and their tracks from the contents of
/// `operations/OperationsLocationRoster.xml`. A missing ID, name, or comment is
/// read as empty text.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `operations-config`, or have no `locations`
/// element.
pub fn read_locations(contents: &[u8]) -> Result<Vec<Location>, LocationsError> {
    let text = std::str::from_utf8(contents).map_err(LocationsError::NotUtf8)?;
    // JMRI's Operations files have a document type line, which roxmltree
    // refuses by default.
    let options = ParsingOptions {
        allow_dtd: true,
        ..ParsingOptions::default()
    };
    let document = Document::parse_with_options(text, options).map_err(LocationsError::NotXml)?;
    let root = document.root_element();

    if root.tag_name().name() != "operations-config" {
        return Err(LocationsError::WrongRoot(root.tag_name().name().to_owned()));
    }

    let Some(locations) = children(root, "locations").next() else {
        return Err(LocationsError::NoLocations);
    };
    Ok(children(locations, "location").map(location).collect())
}

impl fmt::Display for LocationsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LocationsError::NotUtf8(error) => {
                write!(f, "OperationsLocationRoster.xml is not UTF-8 text: {error}")
            }
            LocationsError::NotXml(error) => {
                write!(
                    f,
                    "OperationsLocationRoster.xml is not well-formed XML: {error}"
                )
            }
            LocationsError::WrongRoot(root) => write!(
                f,
                "the file given as OperationsLocationRoster.xml is not a JMRI Operations file: \
                 its root element is {root}, not operations-config"
            ),
            LocationsError::NoLocations => write!(
                f,
                "the file given as OperationsLocationRoster.xml has no locations element, \
                 so it is some other Operations file"
            ),
        }
    }
}

impl Error for LocationsError {}

fn children<'a, 'input>(
    parent: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    parent
        .children()
        .filter(move |child| child.has_tag_name(name))
}

fn attribute_or_empty(node: Node<'_, '_>, attribute: &str) -> String {
    node.attribute(attribute).unwrap_or_default().to_owned()
}

fn location(node: Node<'_, '_>) -> Location {
    Location {
        id: attribute_or_empty(node, "id"),
        name: attribute_or_empty(node, "name"),
        comment: attribute_or_empty(node, "comment"),
        tracks: children(node, "track").map(track).collect(),
    }
}

fn track(node: Node<'_, '_>) -> Track {
    let track_type = node
        .attribute("trackType")
        .or_else(|| node.attribute("locType"))
        .and_then(track_type);
    Track {
        id: attribute_or_empty(node, "id"),
        name: attribute_or_empty(node, "name"),
        track_type,
        length: node
            .attribute("length")
            .and_then(|length| length.parse().ok()),
    }
}

fn track_type(written: &str) -> Option<TrackType> {
    match written {
        "Spur" | "Siding" => Some(TrackType::Spur),
        "Yard" => Some(TrackType::Yard),
        "Interchange" => Some(TrackType::Interchange),
        "Staging" => Some(TrackType::Staging),
        _ => None,
    }
}
