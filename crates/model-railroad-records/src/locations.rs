//! The locations and tracks in JMRI's
//! `operations/OperationsLocationRoster.xml`.

use roxmltree::Node;

use crate::operations_file::{OperationsFileError, attribute_or_empty, children, read_list};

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

/// Reads the locations and their tracks from the contents of
/// `operations/OperationsLocationRoster.xml`. A missing ID, name, or comment is
/// read as empty text.
///
/// # Errors
///
/// Returns an error if the contents are not UTF-8, are not well-formed XML,
/// have a root element other than `operations-config`, or have no `locations`
/// element.
pub fn read_locations(contents: &[u8]) -> Result<Vec<Location>, OperationsFileError> {
    read_list(
        contents,
        "OperationsLocationRoster.xml",
        "locations",
        |locations| children(locations, "location").map(location).collect(),
    )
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
